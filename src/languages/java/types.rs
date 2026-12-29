//! What a Java library offers, in Lidra's words, read from its class files.
//! `library/python/typer.py` has the same lines, and says what each means. Two are only here:
//!
//!     from   Name  library   a type that another library has
//!     named  Name  whole     Java's whole name for a type whose own would not do

use super::classes::{self, Class, Kind, Member, Modules, Zip, ENUM, INTERFACE, MADE_UP, OPEN, PUBLIC, SPREADS, STILL};
use super::kotlin::{self, Noted};
use super::{found, is_file, is_standard, jars, named, own_classes, source};
use crate::languages::c::clang;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const OBJECT: &str = "java/lang/Object";
const PLACES: [&str; 12] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];

/// Where a class file is.
#[derive(Clone)]
enum Place {
    Jar(usize),
    File(PathBuf),
    Java,
}

struct Jar {
    /// The package that it is, and its version if the registry has it.
    package: String,
    version: String,
    zip: Zip,
}

/// All the classes that a program can reach.
pub struct World {
    jars: Vec<Jar>,
    java: Arc<Modules>,
    places: HashMap<String, Place>,
    read: Mutex<HashMap<String, Option<Arc<Class>>>>,
    noted: Mutex<HashMap<String, Option<Arc<Vec<Noted>>>>>,
}

/// The classes in the folder of a program's Java packages.
pub fn world(home: &Path) -> Result<Arc<World>, String> {
    static KNOWN: Mutex<Option<HashMap<PathBuf, Arc<World>>>> = Mutex::new(None);
    static JAVA: Mutex<Option<Arc<Modules>>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(|broken| broken.into_inner());
    let known = known.get_or_insert_with(HashMap::new);
    if let Some(world) = known.get(home) {
        return Ok(world.clone());
    }
    let java = {
        let mut java = JAVA.lock().unwrap_or_else(|broken| broken.into_inner());
        match &*java {
            Some(java) => java.clone(),
            None => java.insert(Arc::new(Modules::open(&found()?.home)?)).clone(),
        }
    };
    let mut places = HashMap::new();
    let mut all = Vec::new();
    for file in jars(home) {
        let zip = Zip::open(&file)?;
        for name in zip.names().filter_map(|name| name.strip_suffix(".class")).filter(|name| !name.starts_with("META-INF/")) {
            places.entry(name.to_string()).or_insert(Place::Jar(all.len()));
        }
        let (package, version) = named(&file).unwrap_or_default();
        all.push(Jar { package, version, zip });
    }
    places.extend(classes::in_folder(&own_classes(home)).into_iter().map(|(name, path)| (name, Place::File(path))));
    places.extend(java.names().map(|name| (name.to_string(), Place::Java)));
    let world = Arc::new(World { jars: all, java, places, read: Mutex::default(), noted: Mutex::default() });
    known.insert(home.into(), world.clone());
    Ok(world)
}

/// A class's own name, without its package and the class around it.
fn own(name: &str) -> &str {
    name.rsplit(['/', '$']).next().unwrap_or_default()
}

/// Whether a name could be in a Java program. Kotlin gives others to what is not for all.
fn is_word(name: &str) -> bool {
    name.chars().all(|letter| letter.is_alphanumeric() || letter == '_')
}

impl World {
    fn class(&self, name: &str) -> Option<Arc<Class>> {
        if let Some(known) = self.read.lock().unwrap_or_else(|broken| broken.into_inner()).get(name) {
            return known.clone();
        }
        let bytes = match self.places.get(name)? {
            Place::Jar(at) => self.jars[*at].zip.read(&format!("{name}.class")).ok(),
            Place::File(path) => fs::read(path).ok(),
            Place::Java => self.java.read(name),
        };
        let made = bytes.and_then(|bytes| classes::class(&bytes)).map(Arc::new);
        self.read.lock().unwrap_or_else(|broken| broken.into_inner()).insert(name.into(), made.clone());
        made
    }

    /// Whether everybody may use a class, and each that it stands in.
    fn is_public(&self, name: &str) -> bool {
        let Some(class) = self.class(name).filter(|_| is_word(own(name))) else { return false };
        match name.rsplit_once('$') {
            Some((outer, last)) => !last.starts_with(|letter: char| letter.is_ascii_digit()) && class.inside.iter().any(|(known, flags)| known == name && flags & PUBLIC != 0) && self.is_public(outer),
            None => class.flags & PUBLIC != 0,
        }
    }

    /// The names of the classes that an import of this library can mean.
    fn of(&self, library: &str) -> Vec<&str> {
        let is_mine: Box<dyn Fn(&str, &Place) -> bool> = if is_file(library) {
            Box::new(|_, place| matches!(place, Place::File(_)))
        } else if is_standard(library) {
            let start = library.replace('.', "/") + "/";
            Box::new(move |name, place| matches!(place, Place::Java) && name.strip_prefix(&start).is_some_and(|rest| !rest.contains('/')))
        } else {
            // One that only brings others along is all of them.
            let mine: Vec<usize> = (0..self.jars.len()).filter(|at| self.jars[*at].package == library).filter(|at| self.jars[*at].zip.names().any(|name| name.ends_with(".class") && !name.ends_with("-info.class"))).collect();
            Box::new(move |_, place| matches!(place, Place::Jar(at) if mine.is_empty() || mine.contains(at)))
        };
        let mut all: Vec<&str> = self.places.iter().filter(|(name, place)| is_mine(name, place)).map(|(name, _)| name.as_str()).collect();
        all.sort();
        all
    }

    /// The library that has a class, as an import names it.
    fn library_of(&self, name: &str) -> Option<String> {
        match self.places.get(name)? {
            Place::Java => name.rsplit_once('/').map(|(package, _)| package.replace('/', ".")),
            Place::File(_) => None,
            Place::Jar(at) => Some(self.jars[*at].package.clone()),
        }
    }

    /// The classes of a library with this name, those that are most likely meant alone.
    fn named(&self, library: &str, name: &str) -> Vec<String> {
        let mut all: Vec<&str> = self.of(library).into_iter().filter(|known| own(known) == name && self.is_public(known)).collect();
        // One inside another can have the name of both.
        if all.is_empty() {
            let both = |known: &str| known.rsplit_once('$').is_some_and(|(outer, inner)| name.strip_suffix(inner).is_some_and(|start| start == own(outer)));
            all = self.of(library).into_iter().filter(|known| both(known) && self.is_public(known)).collect();
        }
        let odd = |name: &str| ["internal", "shaded", "impl"].iter().any(|word| name.split('/').any(|part| part == *word || part.starts_with(&format!("{word}_"))));
        for better in [&(|name: &str| !odd(name)) as &dyn Fn(&str) -> bool, &|name| !name.contains('$')] {
            if all.iter().any(|name| better(name)) {
                all.retain(|name| better(name));
            }
        }
        all.into_iter().map(str::to_string).collect()
    }

    fn is_a(&self, name: &str, wanted: &str) -> bool {
        name == wanted || self.class(name).is_some_and(|class| class.above.iter().any(|above| matches!(above, Kind::Class(above, _) if self.is_a(above, wanted))))
    }

    /// A class with all that it comes from, each with what its letters are there.
    fn lineage(&self, name: &str) -> Vec<(Arc<Class>, HashMap<String, Kind>)> {
        let mut all: Vec<(Arc<Class>, HashMap<String, Kind>)> = Vec::new();
        let mut left = vec![(name.to_string(), Vec::new())];
        while !left.is_empty() {
            let (name, given) = left.remove(0);
            let Some(class) = self.class(&name).filter(|class| class.name != OBJECT && !all.iter().any(|(known, _)| known.name == class.name)) else { continue };
            let letters: HashMap<String, Kind> = class.letters.iter().map(|(letter, _)| letter.clone()).zip(given).collect();
            for above in &class.above {
                if let Kind::Class(name, inside) = above {
                    left.push((name.clone(), inside.iter().map(|kind| filled(kind, &letters)).collect()));
                }
            }
            all.push((class, letters));
        }
        all
    }

    /// What Kotlin says of the functions of a class, or nothing if that cannot be read. It
    /// says nothing of a class that it did not make.
    fn noted(&self, class: &Class) -> Option<Arc<Vec<Noted>>> {
        let Some(notes) = &class.notes else { return Some(Arc::default()) };
        if let Some(known) = self.noted.lock().unwrap_or_else(|broken| broken.into_inner()).get(&class.name) {
            return known.clone();
        }
        let mut all = kotlin::read(notes);
        for part in kotlin::split(notes) {
            let more = self.class(&part).and_then(|part| kotlin::read(part.notes.as_ref()?));
            all = all.zip(more).map(|(all, more)| [all, more].concat());
        }
        let all = all.map(Arc::new);
        self.noted.lock().unwrap_or_else(|broken| broken.into_inner()).insert(class.name.clone(), all.clone());
        all
    }

    /// What Kotlin says of one function.
    fn note(&self, class: &Class, it: &Member) -> Option<Noted> {
        let (all, count) = (self.noted(class)?, count_of(&it.form));
        let name = if it.name == "<init>" { "" } else { &it.name };
        let mut fit: Vec<&Noted> = all.iter().filter(|one| one.name == name && one.takes.len() + usize::from(one.on) == count && one.form.as_ref().is_none_or(|form| *form == it.form)).collect();
        // One that says its form is that one, and else the names tell them apart.
        if fit.len() > 1 {
            let has_names = |one: &Noted| one.takes.iter().map(|(name, _)| name).eq(it.names.iter().skip(usize::from(one.on)));
            for better in [&(|one: &Noted| one.form.is_some()) as &dyn Fn(&Noted) -> bool, &has_names] {
                if fit.iter().any(|one| better(one)) {
                    fit.retain(|one| better(one));
                }
            }
        }
        fit.first().filter(|one| fit.iter().all(|other| other.takes == one.takes)).map(|one| (*one).clone())
    }

    /// Which inputs of a function Kotlin has a default for, by their places. A function
    /// that stands in for another has the defaults of that one.
    // @spec JAVA-021
    fn defaults(&self, class: &Class, it: &Member) -> Vec<bool> {
        let above = if it.name == "<init>" || it.flags & STILL != 0 { vec![] } else { self.lineage(&class.name).into_iter().skip(1).map(|(class, _)| class).collect() };
        let same = |of: &Class| {
            let of_it: Vec<&Member> = of.functions.iter().filter(|one| one.name == it.name && one.flags & MADE_UP == 0 && one.takes.len() == it.takes.len()).collect();
            of_it.iter().find(|one| one.form == it.form).or(of_it.first().filter(|_| of_it.len() == 1)).map(|one| (*one).clone())
        };
        let own = self.of_kotlin(class, it);
        own.or_else(|| above.iter().find_map(|of| self.of_kotlin(of, &same(of)?))).unwrap_or_else(|| vec![false; it.takes.len()])
    }

    /// The defaults that this class itself has for a function, where Kotlin compiled the
    /// function that uses them.
    fn of_kotlin(&self, class: &Class, it: &Member) -> Option<Vec<bool>> {
        let note = self.note(class, it).filter(|note| note.takes.iter().any(|(_, has)| *has))?;
        let start = &it.form[..it.form.find(')')?];
        let uses = |one: &Member| {
            if it.name == "<init>" {
                return one.name == it.name && one.form.starts_with(&format!("{start}I")) && one.form.contains("DefaultConstructorMarker;)");
            }
            let on = if it.flags & STILL == 0 { format!("L{};", class.name) } else { String::new() };
            one.name.strip_suffix("$default") == Some(&it.name) && one.form.starts_with(&format!("({on}{}I", &start[1..]))
        };
        let is_there = class.functions.iter().any(uses) || self.class(&format!("{}$DefaultImpls", class.name)).is_some_and(|more| more.functions.iter().any(uses));
        is_there.then(|| std::iter::repeat_n(false, usize::from(note.on)).chain(note.takes.iter().map(|(_, has)| *has)).collect())
    }

    /// Whether another form of a function can be called in every way that this one can, as
    /// where Kotlin wrote a form for Java without what has a default.
    fn is_covered(&self, class: &Class, it: &Member) -> bool {
        let covers = |other: &Member| {
            let mut left = it.takes.iter().peekable();
            let fits = other.takes.iter().zip(self.defaults(class, other)).all(|(kind, has)| left.next_if_eq(&kind).is_some() || has);
            fits && left.peek().is_none()
        };
        class.notes.is_some() && self.note(class, it).is_none() && class.functions.iter().any(|other| other.name == it.name && other.flags & PUBLIC != 0 && other.flags & MADE_UP == 0 && other.takes.len() > it.takes.len() && covers(other))
    }

    /// The one function that an interface leaves open, with what its letters are.
    fn open(&self, name: &str) -> Option<(Arc<Class>, Member, HashMap<String, Kind>)> {
        const OF_ALL: [&str; 3] = ["equals", "hashCode", "toString"];
        if self.class(name)?.flags & INTERFACE == 0 {
            return None;
        }
        let lineage = self.lineage(name);
        let mut open: Vec<(Arc<Class>, Member, HashMap<String, Kind>)> = Vec::new();
        for (class, letters) in &lineage {
            for one in class.functions.iter().filter(|one| one.flags & OPEN != 0 && !OF_ALL.contains(&one.name.as_str())) {
                let is_there = lineage.iter().any(|(other, _)| other.functions.iter().any(|known| known.name == one.name && known.takes.len() == one.takes.len() && known.flags & (OPEN | STILL | MADE_UP) == 0));
                if !is_there && !open.iter().any(|(_, known, _)| known.name == one.name && known.takes.len() == one.takes.len()) {
                    open.push((class.clone(), one.clone(), letters.clone()));
                }
            }
        }
        if open.len() == 1 { open.pop() } else { None }
    }
}

/// How many inputs a function has for the machine, by its form.
fn count_of(form: &str) -> usize {
    let (mut count, mut rest) = (0, form.trim_start_matches('('));
    while !rest.is_empty() && !rest.starts_with(')') {
        rest = rest.trim_start_matches('[');
        rest = if rest.starts_with('L') { rest.split_once(';').map_or("", |(_, rest)| rest) } else { rest.get(1..).unwrap_or_default() };
        count += 1;
    }
    count
}

/// A type with these letters filled in.
fn filled(kind: &Kind, letters: &HashMap<String, Kind>) -> Kind {
    match kind {
        Kind::Letter(name) => letters.get(name).cloned().unwrap_or_else(|| kind.clone()),
        Kind::Many(kind) => Kind::Many(filled(kind, letters).into()),
        Kind::Class(name, inside) => Kind::Class(name.clone(), inside.iter().map(|kind| filled(kind, letters)).collect()),
        Kind::Plain(_) => kind.clone(),
    }
}

/// Finds the names of what a function takes in the source of its class.
// @spec JAVA-003
fn names_in_source(text: &str, name: &str, takes: &[Kind]) -> Option<Vec<String>> {
    let is_word = |letter: char| letter.is_alphanumeric() || letter == '_' || letter == '$';
    for (at, _) in text.match_indices(name) {
        let rest = &text[at + name.len()..];
        if text[..at].ends_with(is_word) || !rest.trim_start().starts_with('(') {
            continue;
        }
        let from = rest.find('(')? + 1;
        let (mut deep, mut parts, mut end) = (0, vec![String::new()], None);
        for (place, letter) in rest[from..].char_indices() {
            match letter {
                '(' | '<' | '[' | '{' => deep += 1,
                ')' if deep == 0 => {
                    end = Some(from + place + 1);
                    break;
                }
                ')' | '>' | ']' | '}' => deep -= 1,
                ',' if deep == 0 => {
                    parts.push(String::new());
                    continue;
                }
                _ => {}
            }
            // What stands in brackets is no part of a name.
            if deep == 0 && !matches!(letter, ')' | '>' | ']' | '}') {
                parts.last_mut()?.push(letter);
            } else {
                parts.last_mut()?.push(' ');
            }
        }
        let after = rest[end?..].trim_start();
        if parts.len() != takes.len() || !(after.starts_with(['{', ';']) || after.starts_with("throws") || after.starts_with("default")) {
            continue;
        }
        let read = |(part, kind): (&String, &Kind)| {
            let words: Vec<&str> = part.split_whitespace().filter(|word| !word.starts_with('@') && *word != "final").collect();
            let [of, .., name] = words[..] else { return None };
            let of = of.trim_end_matches("...").rsplit('.').next().unwrap_or_default();
            let fits = match kind {
                Kind::Class(whole, _) => own(whole) == of || of.len() < 3,
                Kind::Plain(letter) => PLAIN.iter().any(|(known, java, _)| known == letter && *java == of),
                Kind::Many(_) | Kind::Letter(_) => true,
            };
            (fits && name.chars().all(is_word)).then(|| name.to_string())
        };
        if let Some(names) = parts.iter().zip(takes).map(read).collect() {
            return Some(names);
        }
    }
    None
}

/// The source without what is only for readers, and without texts.
fn without_notes(text: &str) -> String {
    let (mut made, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = rest.find(['/', '"', '\'']) {
        made += &rest[..at];
        rest = &rest[at..];
        let end = if rest.starts_with("/*") {
            rest.find("*/").map(|at| at + 2)
        } else if rest.starts_with("//") {
            rest.find('\n')
        } else if rest.starts_with("\"\"\"") {
            rest[3..].find("\"\"\"").map(|at| at + 6)
        } else if rest.starts_with('/') {
            made.push('/');
            Some(1)
        } else {
            let (sign, mut skip) = (rest.chars().next(), false);
            rest.char_indices().skip(1).find(|(_, letter)| {
                let ends = !skip && (Some(*letter) == sign || *letter == '\n');
                skip = !skip && *letter == '\\';
                ends
            }).map(|(at, _)| at + 1)
        };
        made.push(' ');
        rest = &rest[end.unwrap_or(rest.len())..];
    }
    made + rest
}

/// Java's plain types: their letter in a class file, their name, and Lidra's.
const PLAIN: [(char, &str, &str); 9] = [('Z', "boolean", "Bool"), ('B', "byte", "Int8"), ('S', "short", "Int16"), ('I', "int", "Int32"), ('J', "long", "Int"), ('F', "float", "Float32"), ('D', "double", "Float"), ('C', "char", "Text"), ('V', "void", "")];

/// Java's own classes that Lidra has a type for, both ways.
const KNOWN: [(&str, &str); 38] = [
    ("java/lang/String", "Text"),
    ("java/lang/CharSequence", "Text"),
    ("java/lang/Character", "Text"),
    ("java/lang/Class", "Text"),
    ("java/io/File", "Text"),
    ("java/nio/file/Path", "Text"),
    ("java/net/URI", "Text"),
    ("java/net/URL", "Text"),
    ("java/util/UUID", "Text"),
    ("java/util/Locale", "Text"),
    ("java/nio/charset/Charset", "Text"),
    ("java/time/ZoneId", "Text"),
    ("java/lang/Boolean", "Bool"),
    ("java/lang/Byte", "Int8"),
    ("java/lang/Short", "Int16"),
    ("java/lang/Integer", "Int32"),
    ("java/lang/Long", "Int"),
    ("java/lang/Float", "Float32"),
    ("java/lang/Double", "Float"),
    ("java/math/BigDecimal", "Decimal"),
    ("java/math/BigInteger", "Int"),
    ("java/nio/ByteBuffer", "Bytes"),
    ("java/io/InputStream", "Bytes"),
    ("java/time/Instant", "Time"),
    ("java/time/OffsetDateTime", "Time"),
    ("java/time/ZonedDateTime", "Time"),
    ("java/util/Date", "Time"),
    ("java/util/Calendar", "Time"),
    ("java/time/LocalDateTime", "LocalTime"),
    ("java/time/LocalTime", "TimeOfDay"),
    ("java/time/LocalDate", "Date"),
    ("java/time/Duration", "Duration"),
    ("java/util/OptionalInt", "Option<Int32>"),
    ("java/util/OptionalLong", "Option<Int>"),
    ("java/util/OptionalDouble", "Option<Float>"),
    ("java/util/stream/IntStream", "List<Int32>"),
    ("java/util/stream/LongStream", "List<Int>"),
    ("java/util/stream/DoubleStream", "List<Float>"),
];
const ANYTHING: [&str; 5] = [OBJECT, "java/lang/Comparable", "java/io/Serializable", "java/lang/Cloneable", "java/lang/Record"];
const LISTS: [&str; 13] = ["java/util/List", "java/util/Collection", "java/lang/Iterable", "java/util/ArrayList", "java/util/LinkedList", "java/util/Vector", "java/util/Queue", "java/util/Deque", "java/util/ArrayDeque", "java/util/Iterator", "java/util/Enumeration", "java/util/stream/Stream", "java/util/SequencedCollection"];
const SETS: [&str; 7] = ["java/util/Set", "java/util/HashSet", "java/util/LinkedHashSet", "java/util/SortedSet", "java/util/NavigableSet", "java/util/TreeSet", "java/util/SequencedSet"];
const MAPS: [&str; 9] = ["java/util/Map", "java/util/HashMap", "java/util/LinkedHashMap", "java/util/SortedMap", "java/util/NavigableMap", "java/util/TreeMap", "java/util/concurrent/ConcurrentMap", "java/util/concurrent/ConcurrentHashMap", "java/util/SequencedMap"];
const LATER: [&str; 3] = ["java/util/concurrent/CompletableFuture", "java/util/concurrent/CompletionStage", "java/util/concurrent/Future"];

/// What stands before a name that the program has from elsewhere.
pub const OTHER: char = '+';

/// Writes down what a library offers.
struct Telling<'w> {
    world: &'w World,
    library: String,
    taken: BTreeSet<String>,
    /// Whether a reader wants to see all that some classes have.
    is_for_reading: bool,
    /// The functions that something of the program calls, without their underscores.
    called: BTreeSet<String>,
    lines: Vec<String>,
    /// Each class that has a name here, and its name.
    names: BTreeMap<String, String>,
    waiting: Vec<String>,
    /// The classes that were asked for by name, which the program can make.
    asked: Vec<String>,
    /// The letters of the function at hand that each call says anew.
    generics: Vec<String>,
    sources: HashMap<String, Option<Zip>>,
    texts: HashMap<String, Option<String>>,
}

/// `DARK_RED` as Lidra writes a case: `DarkRed`.
fn cased(name: &str) -> String {
    let part = |part: &str| {
        let is_loud = part.to_uppercase() == part;
        let mut letters = part.chars();
        letters.next().map_or(String::new(), |first| first.to_uppercase().collect::<String>() + &if is_loud { letters.as_str().to_lowercase() } else { letters.as_str().to_string() })
    };
    name.split('_').map(part).collect()
}

/// A name as Lidra writes it. One that is a word of Lidra gets a start.
fn snake(name: &str, at: usize) -> String {
    let made = clang::snake(name, at);
    match made.strip_prefix("c_") {
        Some(word) if word == name.to_lowercase() => format!("java_{word}"),
        _ => made,
    }
}

fn plain(name: &str) -> String {
    name.replace('_', "").to_lowercase()
}

impl Telling<'_> {
    fn say(&mut self, parts: &[&str]) {
        self.lines.push(parts.join("\t"));
    }

    /// The name that a class has in the program, which is its own where that will do.
    fn name(&mut self, class: &str) -> String {
        if let Some(name) = self.names.get(class).cloned() {
            if !self.waiting.iter().any(|known| known == class) {
                self.waiting.push(class.into());
            }
            return name;
        }
        let base = own(class).to_string();
        let mut name = base.clone();
        let outer = class.rsplit_once('$').map(|(outer, _)| own(outer).to_string());
        let mut others = outer.iter().map(|outer| format!("{outer}{base}")).chain([format!("Java{base}")]).chain((2..).map(|number| format!("{base}{number}")));
        while self.taken.contains(&name) || self.names.values().any(|known| *known == name) || !name.starts_with(char::is_uppercase) {
            name = others.next().unwrap_or_default();
        }
        self.names.insert(class.into(), name.clone());
        self.waiting.push(class.into());
        name
    }

    /// The kinds of Lidra that a type can be. With `into`, the program gives it.
    // @spec JAVA-002
    fn kinds(&mut self, kind: &Kind, into: bool) -> Vec<String> {
        let one = |kind: &str| vec![kind.to_string()];
        let (name, inside) = match kind {
            Kind::Plain(letter) => return one(PLAIN.iter().find(|(known, ..)| known == letter).map_or("", |(_, _, kind)| kind)),
            Kind::Letter(letter) if self.generics.contains(letter) => return one(letter),
            Kind::Letter(_) => return one("Any"),
            Kind::Many(part) => match &**part {
                Kind::Plain('B') => return one("Bytes"),
                Kind::Plain('C') => return one("Text"),
                part => return vec![format!("List<{}>", self.kinds(part, into)[0])],
            },
            Kind::Class(name, inside) => (name.as_str(), inside),
        };
        if let Some((_, kind)) = KNOWN.iter().find(|(known, _)| *known == name) {
            return one(kind);
        }
        let mut part = |at: usize| inside.get(at).map_or("Any".to_string(), |kind| self.kinds(kind, into)[0].clone());
        // Only what can be compared can be looked for.
        let is_key = |kind: &str| ["Text", "Bool", "Int8", "Int16", "Int32", "Int", "Date", "Time", "Decimal"].contains(&kind);
        if LISTS.contains(&name) {
            return vec![format!("List<{}>", part(0))];
        }
        if SETS.contains(&name) {
            let of = part(0);
            return vec![if is_key(&of) { format!("Set<{of}>") } else { format!("List<{of}>") }];
        }
        if MAPS.contains(&name) {
            let (key, value) = (part(0), part(1));
            return if is_key(&key) { vec![format!("Map<{key}, {value}>")] } else { one("Any") };
        }
        if name == "java/util/Optional" {
            return vec![format!("Option<{}>", part(0))];
        }
        if LATER.contains(&name) && !into {
            return vec![part(0)];
        }
        match name {
            "java/util/Properties" => return one("Map<Text, Text>"),
            "java/lang/Void" => return one(""),
            "java/lang/Number" => return one(if into { "Float" } else { "Any" }),
            "java/io/Reader" if into => return one("Text"),
            _ if ANYTHING.contains(&name) => return one("Any"),
            _ => {}
        }
        let run = if into { self.function(name, inside) } else { None };
        if name.starts_with("java/") && run.is_some() {
            return run.into_iter().collect();
        }
        if !self.world.is_public(name) {
            return run.map_or_else(|| one("Any"), |run| vec![run]);
        }
        let is_function = self.world.class(name).is_some_and(|class| class.flags & INTERFACE != 0 && self.is_marked(&class));
        let own = self.name(name);
        match run {
            Some(run) if is_function => vec![run, own],
            Some(run) => vec![own, run],
            None => vec![own],
        }
    }

    /// Whether nothing in the library is of this interface, so that a function is meant.
    fn is_marked(&self, class: &Class) -> bool {
        let is_one = |name: &str| self.world.class(name).is_some_and(|other| other.above.iter().any(|above| matches!(above, Kind::Class(above, _) if *above == class.name)) && self.world.is_public(name));
        !self.world.of(&self.library).into_iter().any(is_one)
    }

    /// An interface with one open function, as the function that can stand for it.
    // @spec IMP-030, JAVA-002
    fn function(&mut self, name: &str, inside: &[Kind]) -> Option<String> {
        let (of, open, letters) = self.world.open(name)?;
        let own: HashMap<String, Kind> = self.world.class(name)?.letters.iter().map(|(letter, _)| letter.clone()).zip(inside.iter().cloned()).collect();
        let real = |kind: &Kind| filled(&filled(kind, &letters), &own);
        let takes: Vec<String> = open.takes.iter().map(|kind| self.kinds(&real(kind), false)[0].clone()).collect();
        let gives = self.kinds(&real(&open.gives), true)[0].clone();
        // Where there are several, each has a name.
        let names = if takes.len() > 1 { self.inputs(&*of, &open) } else { vec![] };
        let given: Vec<String> = takes.iter().enumerate().map(|(at, kind)| names.get(at).map_or(kind.clone(), |name| format!("{}: {kind}", snake(name, at)))).collect();
        // A function that takes or gives a function is more than Lidra can lend.
        if takes.iter().chain([&gives]).any(|kind| kind.contains("fn(")) {
            return None;
        }
        Some(format!("fn({}){}", given.join(", "), if gives.is_empty() { String::new() } else { format!(" -> {gives}") }))
    }

    /// The names of what a function takes: those that Kotlin noted, those in the class file,
    /// or in its source, or else their places.
    // @spec JAVA-003, JAVA-023
    fn inputs(&mut self, class: &Class, it: &Member) -> Vec<String> {
        let noted = self.world.note(class, it).map(|note| note.on.then(|| "$this".to_string()).into_iter().chain(note.takes.into_iter().map(|(name, _)| name)).collect());
        let mut names: Vec<String> = noted.unwrap_or_else(|| it.names.clone());
        if names.len() != it.takes.len() {
            names = self.source(class).and_then(|text| names_in_source(&text, if it.name == "<init>" { own(&class.name) } else { &it.name }, &it.takes)).unwrap_or_default();
        }
        let place = |at: usize| PLACES.get(at).map_or_else(|| format!("input_{}", at + 1), |name| name.to_string());
        if names.len() != it.takes.len() {
            return (0..it.takes.len()).map(place).collect();
        }
        // What a Kotlin function is called on has a name that nobody wrote.
        let one = |(at, name): (usize, String)| if name.starts_with("$this") { "it".into() } else if is_word(&name) { name } else { place(at) };
        names.into_iter().enumerate().map(one).collect()
    }

    fn source(&mut self, class: &Class) -> Option<String> {
        let file = format!("{}.java", class.name.split('$').next()?);
        if let Some(known) = self.texts.get(&file) {
            return known.clone();
        }
        let found = match self.world.places.get(&class.name)? {
            Place::File(_) => None,
            Place::Java => {
                let module = self.world.java.packages.get(&class.name.rsplit_once('/')?.0.replace('/', ".")).cloned()?;
                let zip = self.sources.entry(String::new()).or_insert_with(|| Zip::open(&found().ok()?.home.join("lib").join("src.zip")).ok());
                zip.as_ref().and_then(|zip| zip.read(&format!("{module}/{file}")).ok())
            }
            Place::Jar(at) => {
                let Jar { package, version, .. } = &self.world.jars[*at];
                let zip = self.sources.entry(package.clone()).or_insert_with(|| Zip::open(&source(package, version)?).ok());
                zip.as_ref().and_then(|zip| zip.read(&file).ok())
            }
        };
        let text = found.map(|bytes| without_notes(&String::from_utf8_lossy(&bytes)));
        self.texts.insert(file, text.clone());
        text
    }

    /// One function: what it takes, and what it gives.
    // @spec JAVA-005, JAVA-021
    fn shape(&mut self, on: &str, said: &str, theirs: &str, class: &Class, it: &Member, letters: &HashMap<String, Kind>, makes: Option<&str>) {
        let takes: Vec<Kind> = it.takes.iter().map(|kind| filled(kind, letters)).collect();
        let gives = filled(&it.gives, letters);
        // A letter that only goes in can be anything at all.
        let loose = |bound: &Kind| matches!(bound, Kind::Class(name, _) if ANYTHING.contains(&name.as_str()));
        self.generics = it.letters.iter().filter(|(letter, bound)| loose(bound) && has_letter(&gives, letter)).map(|(letter, _)| letter.clone()).collect();
        let bounds: HashMap<String, Kind> = it.letters.iter().filter(|(_, bound)| !loose(bound) && !matches!(bound, Kind::Letter(_))).cloned().collect();
        let (takes, gives): (Vec<Kind>, Kind) = (takes.iter().map(|kind| filled(kind, &bounds)).collect(), filled(&gives, &bounds));
        self.say(&["shape", on, said, theirs]);
        if !self.generics.is_empty() {
            let line = [&["generics".to_string()][..], &self.generics].concat().join("\t");
            self.lines.push(line);
        }
        let (names, defaults) = (self.inputs(class, it), self.world.defaults(class, it));
        let mut used: Vec<String> = Vec::new();
        for (at, (kind, name)) in takes.iter().zip(&names).enumerate() {
            let each = it.flags & SPREADS != 0 && at + 1 == takes.len();
            let kinds: Vec<String> = match kind {
                Kind::Many(part) if each => self.kinds(part, true).iter().map(|kind| format!("List<{kind}>")).collect(),
                kind => self.kinds(kind, true),
            };
            let mut ours = snake(name, at);
            if used.contains(&ours) {
                ours = format!("{ours}_{}", at + 1);
            }
            // One after those that can be left out has no place to be told by.
            let how = match defaults.iter().position(|has| *has) {
                _ if each => "each",
                _ if defaults.get(at) == Some(&true) => "either",
                Some(first) if first < at => "named",
                _ => "needed",
            };
            let line = [&["input", &ours, if how == "needed" || how == "each" { "" } else { name }, how][..], &kinds.iter().map(String::as_str).collect::<Vec<_>>()].concat().join("\t");
            self.lines.push(line);
            used.push(ours);
        }
        let mut gives = makes.map_or_else(|| self.kinds(&gives, false)[0].clone(), str::to_string);
        if it.marks.iter().any(|mark| ["Nullable", "CheckForNull"].contains(&mark.as_str())) && !gives.is_empty() && !gives.starts_with("Option<") {
            gives = format!("Option<{gives}>");
        }
        self.say(&["gives", &gives]);
        self.generics.clear();
    }

    /// An input takes a value of any class that comes from its own, and Lidra's types have
    /// no such order. So each that the program has is another kind for it.
    // @spec JAVA-019
    fn add_narrower(&mut self) {
        let known: Vec<(String, String)> = self.names.iter().map(|(class, name)| (class.clone(), name.clone())).collect();
        for at in 0..self.lines.len() {
            let parts: Vec<&str> = self.lines[at].split('\t').collect();
            let Some(own) = parts.get(4).filter(|_| parts[0] == "input") else { continue };
            let Some((class, _)) = known.iter().find(|(_, name)| name == own) else { continue };
            let more: Vec<String> = known.iter().filter(|(other, name)| other != class && !parts[4..].contains(&name.as_str()) && self.world.is_a(other, class)).map(|(other, _)| other.clone()).collect();
            for other in more {
                let name = self.name(&other);
                self.lines[at] += &format!("\t{name}");
            }
        }
    }

    /// Whether something of this name is to be said.
    fn is_called(&self, name: &str) -> bool {
        self.is_for_reading || self.called.contains(&plain(name))
    }

    /// The functions that make a value of a class.
    fn makers(&mut self, name: &str, class: &Class) {
        if class.flags & (OPEN | INTERFACE | ENUM) != 0 {
            return;
        }
        for it in sorted(class.functions.iter().filter(|it| it.name == "<init>" && it.flags & PUBLIC != 0 && it.flags & MADE_UP == 0 && !self.world.is_covered(class, it))) {
            self.shape("", name, "", class, &it, &HashMap::new(), Some(name));
        }
    }

    fn describe(&mut self, whole: &str) {
        let Some(class) = self.world.class(whole) else { return };
        let name = self.name(whole);
        let is_mine = self.world.of(&self.library).contains(&whole);
        let library = self.world.library_of(whole).filter(|_| !is_mine);
        if let Some(from) = &library {
            self.say(&["from", &name, from]);
        }
        let home = library.unwrap_or_else(|| self.library.clone());
        let is_plain = own(whole) == name && self.world.named(&home, &name) == [whole.to_string()];
        if !is_plain {
            self.say(&["named", &name, &whole.replace(['/', '$'], ".")]);
        }
        // Only a type that stays in the library can have another name here.
        if class.flags & ENUM != 0 && is_plain {
            let cases: Vec<String> = class.fields.iter().filter(|field| field.flags & ENUM != 0).map(|field| cased(&field.name)).collect();
            self.lines.push([&["cases".to_string(), name.clone()][..], &cases].concat().join("\t"));
        } else if let Some(parts) = class.parts.as_ref().filter(|_| is_plain) {
            self.say(&["record", &name]);
            for (part, kind) in parts {
                let kind = self.kinds(kind, false)[0].clone();
                self.say(&["field", &snake(part, 0), &kind]);
            }
        } else {
            self.say(&["held", &name]);
            // @spec IMP-025
            if self.world.is_a(whole, "java/lang/AutoCloseable") {
                self.say(&["freed", &name, "close"]);
            }
        }
        let is_held = !is_plain || class.flags & ENUM == 0 && class.parts.is_none();
        if is_held && self.asked.iter().any(|asked| asked == whole) {
            self.makers(&name, &class);
        }
        let mut done: BTreeSet<(String, String)> = BTreeSet::new();
        let mut functions: Vec<(Arc<Class>, HashMap<String, Kind>, Member)> = Vec::new();
        let lineage = self.world.lineage(whole);
        for (of, letters) in &lineage {
            for it in of.functions.iter().filter(|it| it.flags & PUBLIC != 0 && it.flags & MADE_UP == 0 && is_word(&it.name) && !self.world.is_covered(of, it)) {
                let still = it.flags & STILL != 0;
                let skip = still && of.flags & INTERFACE != 0 && of.name != whole || !still && !is_held;
                // One that an interface has with a letter is the same as the class's own.
                let takes = format!("{:?}", it.takes.iter().map(|kind| filled(kind, letters)).collect::<Vec<_>>());
                if !skip && it.name != "toString" && self.is_called(&it.name) && done.insert((it.name.clone(), takes)) {
                    functions.push((of.clone(), letters.clone(), it.clone()));
                }
            }
            for it in of.fields.iter().filter(|it| it.flags & PUBLIC != 0 && it.flags & (MADE_UP | ENUM) == 0) {
                let still = it.flags & STILL != 0;
                if (still || is_held) && self.is_called(&it.name) && done.insert((it.name.clone(), String::new())) {
                    functions.push((of.clone(), letters.clone(), it.clone()));
                }
            }
        }
        functions.sort_by_key(|(_, _, it)| (it.name.clone(), order(it)));
        for (of, letters, it) in &functions {
            let on = if it.flags & STILL != 0 { format!("{name}.") } else { name.clone() };
            self.shape(&on, &snake(&it.name, 0), &it.name, of, it, letters, None);
        }
        // One that can be gone through gives all that it has as a list.
        if is_held && self.is_called("items") && !functions.iter().any(|(.., it)| it.name == "items") {
            if let Some((of, letters, it)) = lineage.iter().find_map(|(of, letters)| of.functions.iter().find(|it| it.name == "iterator" && it.takes.is_empty()).map(|it| (of, letters, it))) {
                self.shape(&name, "items", "iterator", of, it, letters, None);
            }
        }
        if is_held && self.is_called("to_text") {
            self.say(&["shape", &name, "to_text", "toString"]);
            self.say(&["gives", "Text"]);
        }
    }
}

fn has_letter(kind: &Kind, wanted: &str) -> bool {
    match kind {
        Kind::Letter(letter) => letter == wanted,
        Kind::Many(kind) => has_letter(kind, wanted),
        Kind::Class(_, inside) => inside.iter().any(|kind| has_letter(kind, wanted)),
        Kind::Plain(_) => false,
    }
}

/// Which of several functions of one name comes first: one that takes less, and what Lidra
/// has a type for.
fn order(it: &Member) -> (usize, usize, String) {
    let cost = |kind: &Kind| match kind {
        Kind::Plain('I' | 'Z') => 0,
        Kind::Plain('J') => 1,
        Kind::Plain('D') => 2,
        Kind::Plain(_) => 4,
        Kind::Class(name, _) => match name.as_str() {
            "java/lang/String" => 0,
            "java/lang/CharSequence" => 1,
            name if ANYTHING.contains(&name) => 6,
            _ => 3,
        },
        Kind::Letter(_) => 6,
        Kind::Many(_) => 5,
    };
    (it.takes.len(), it.takes.iter().map(cost).sum(), it.form.clone())
}

fn sorted<'c>(all: impl Iterator<Item = &'c Member>) -> Vec<Member> {
    let mut all: Vec<Member> = all.cloned().collect();
    all.sort_by_key(order);
    all
}

/// Says what a library offers. A name can have the class that it stands for after a `=`,
/// or its library after an `@`.
// @spec JAVA-001, JAVA-006
pub fn types(home: &Path, library: &str, words: &[String]) -> Result<String, String> {
    let world = world(home)?;
    let of = |at: usize| words[at].split(',').filter(|word| !word.is_empty());
    let mut it = Telling { world: &world, library: library.into(), taken: of(2).map(str::to_string).collect(), is_for_reading: words[4] == "all", called: of(1).flat_map(|name| [Some(name), name.strip_prefix("java_")]).flatten().map(plain).collect(), lines: vec![], names: BTreeMap::new(), waiting: vec![], asked: vec![], generics: vec![], sources: HashMap::new(), texts: HashMap::new() };
    let public = || {
        let mut all: Vec<&str> = world.of(library).into_iter().filter(|name| world.is_public(name)).map(own).collect();
        all.sort();
        all.dedup();
        all
    };
    if words[0].is_empty() {
        return Ok(format!("modules\t{}\n", public().join("\t")));
    }
    if world.of(library).is_empty() {
        return Ok("none\n".into());
    }
    let find = |word: &str| -> (String, Vec<String>) {
        let (name, found) = match (word.split_once('='), word.split_once('@')) {
            (Some((name, whole)), _) => (name, whole_name(&world, whole).into_iter().collect()),
            (_, Some((name, from))) => (name, world.named(from, name)),
            _ if word.contains('.') => (word.rsplit('.').next().unwrap_or_default(), whole_name(&world, word).into_iter().collect()),
            _ => (word, world.named(library, word)),
        };
        (name.into(), found)
    };
    let mut asked = Vec::new();
    for (name, found) in of(0).filter(|word| !word.starts_with(OTHER)).map(find) {
        let name = name.as_str();
        match &found[..] {
            [] => it.lines.push([&["lacks", name][..], &public()].concat().join("\t")),
            [one] => {
                it.names.insert(one.clone(), name.into());
                asked.push(one.clone());
            }
            several => {
                let line = several.iter().map(|one| one.replace(['/', '$'], ".")).collect::<Vec<_>>().join("\t");
                it.say(&["several", name, &line]);
            }
        }
    }
    for (name, found) in of(0).filter_map(|word| word.strip_prefix(OTHER)).map(find) {
        if let ([one], false) = (&found[..], it.names.values().any(|known| *known == name)) {
            it.names.entry(one.clone()).or_insert(name);
        }
    }
    it.asked = asked.clone();
    let most = if it.is_for_reading { asked.len() } else { usize::MAX };
    it.waiting.splice(0..0, asked);
    let mut at = 0;
    while at < it.waiting.len().min(most) {
        let next = it.waiting[at].clone();
        it.describe(&next);
        at += 1;
        if at == it.waiting.len() && !it.is_for_reading {
            it.add_narrower();
        }
    }
    Ok(it.lines.join("\n") + "\n")
}

/// A class by its whole name. Java itself writes one inside another after a dollar sign.
fn whole_name(world: &World, whole: &str) -> Option<String> {
    let mut path = whole.replace('.', "/");
    while !world.places.contains_key(&path) {
        let at = path.rfind('/')?;
        path.replace_range(at..=at, "$");
    }
    Some(path)
}

/// The whole name of the class behind each name of a typings file: its own name, and what
/// the file says of it.
pub fn whole_names(home: &Path, library: &str, names: &[(String, Option<String>, Option<String>)]) -> Result<Vec<(String, String)>, String> {
    let world = world(home)?;
    // @spec JAVA-006
    let find = |(name, whole, from): &(String, Option<String>, Option<String>)| {
        let whole = whole.clone().or_else(|| world.named(from.as_deref().unwrap_or(library), name).into_iter().next().map(|whole| whole.replace('/', ".")))?;
        Some((name.clone(), whole_name(&world, &whole)?.replace('/', ".")))
    };
    Ok(names.iter().filter_map(find).collect())
}

/// Which of these classes, each with its whole name, have notes of Kotlin's that Lidra
/// cannot read.
// @spec JAVA-024
pub fn unread(home: &Path, names: &[(String, String)]) -> Result<Vec<String>, String> {
    let world = world(home)?;
    let is_unread = |whole: &str| whole_name(&world, whole).is_some_and(|whole| world.lineage(&whole).iter().any(|(class, _)| world.noted(class).is_none()));
    Ok(names.iter().filter(|(_, whole)| is_unread(whole)).map(|(name, _)| name.clone()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec JAVA-003
    #[test]
    fn names_are_found_in_the_source() {
        let text = without_notes("/** parse(String x) */ class A { void go() { parse(\"a(\", 1); }\n public static <T> A parse(final String html, @Nullable(\"b\") Map<String, T> more) throws E {} A parse(int at, T... rest); }");
        let class = |name: &str| Kind::Class(name.into(), vec![]);
        assert_eq!(names_in_source(&text, "parse", &[class("java/lang/String"), class("java/util/Map")]), Some(vec!["html".to_string(), "more".into()]));
        assert_eq!(names_in_source(&text, "parse", &[Kind::Plain('I'), Kind::Many(class("X").into())]), Some(vec!["at".to_string(), "rest".into()]));
        assert_eq!(names_in_source(&text, "parse", &[class("java/lang/String")]), None);
    }
}
