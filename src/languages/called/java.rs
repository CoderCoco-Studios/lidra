//! The package for Java: a class with the functions, and a class for each type and error,
//! which call the native library through JNI.

use crate::compiler::check::held::Held;
use super::names::{camel, input, pascal, snake, Taken};
use super::surface::{rules_in, Offered, Surface};
use super::trial;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::collections::HashMap;
use std::fmt::Write;

/// The words that Java keeps for itself, those that only mean something in places too.
const KEPT: &str = "abstract assert boolean break byte case catch char class const continue default do double else enum extends final finally float for goto if implements import instanceof int interface long native new package private protected public return short static strictfp super switch synchronized this throw throws transient try void volatile while true false null record sealed permits var yield";

/// What every object has already, and every exception.
const OF_OBJECTS: [&str; 8] = ["clone", "finalize", "getClass", "hashCode", "notify", "notifyAll", "toString", "wait"];
const OF_ERRORS: [&str; 11] = ["said", "in", "getMessage", "getLocalizedMessage", "getCause", "initCause", "printStackTrace", "fillInStackTrace", "getStackTrace", "setStackTrace", "getSuppressed"];

/// The classes that the package's own code uses, so that nothing of the library hides one.
const USED: [&str; 22] = ["Lidra", "LidraBug", "LidraError", "Kinds", "Trial", "String", "Long", "Integer", "Short", "Byte", "Double", "Float", "Boolean", "Object", "Override", "Enum", "Record", "Exception", "RuntimeException", "Throwable", "IllegalStateException", "FunctionalInterface"];

/// The classes that a file has to import, where it uses them.
const IMPORTS: [(&str, &str); 11] = [
    ("BigDecimal", "java.math.BigDecimal"),
    ("Duration", "java.time.Duration"),
    ("Instant", "java.time.Instant"),
    ("LocalDate", "java.time.LocalDate"),
    ("LocalDateTime", "java.time.LocalDateTime"),
    ("LocalTime", "java.time.LocalTime"),
    ("MonthDay", "java.time.MonthDay"),
    ("YearMonth", "java.time.YearMonth"),
    ("List", "java.util.List"),
    ("Map", "java.util.Map"),
    ("Set", "java.util.Set"),
];

fn is_kept(name: &str) -> bool {
    KEPT.split(' ').any(|kept| kept == name)
}

fn kept(name: String) -> String {
    if is_kept(&name) { name + "_" } else { name }
}

/// Whether Maven takes this name, and Java the package that is named after it.
// @spec CALLED-007
pub fn is_name(name: &str) -> bool {
    let part = |part: &str| part.starts_with(|first: char| first.is_ascii_lowercase()) && part.ends_with(|last: char| last != '-') && part.bytes().all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == b'-');
    name.split_once(':').is_some_and(|(group, own)| group.split('.').all(part) && part(own))
}

/// The package that holds the classes: `com.example:shop-prices` is `com.example.shop_prices`.
pub fn package(name: &str) -> String {
    name.replace('-', "_").split(['.', ':']).map(|part| kept(part.into())).collect::<Vec<_>>().join(".")
}

/// What Maven reads about the package, also when a jar is put in by hand.
pub fn pom(group: &str, name: &str, version: &str, goal: &str) -> String {
    let goal = goal.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<project xmlns=\"http://maven.apache.org/POM/4.0.0\">\n  <modelVersion>4.0.0</modelVersion>\n  <groupId>{group}</groupId>\n  <artifactId>{name}</artifactId>\n  <version>{version}</version>\n  <description>{goal}</description>\n</project>\n")
}

pub fn read_me(surface: &Surface, package: &str, jar: &str, name: Option<&str>, version: &str) -> String {
    let mut text = format!("# {}\n\n{}\n\n", surface.name, surface.goal);
    surface.reaches.iter().for_each(|line| text += &format!("{line}\n\n"));
    text += &format!("```java\nimport {package}.*;\n```\n\nPut `{jar}.jar` on the class path.");
    if let Some(name) = name {
        text += &format!(" For Maven and Gradle, `mvn install:install-file -Dfile={jar}.jar -Dsources={jar}-sources.jar` makes it known on this machine as `{name}:{version}`.");
    }
    text + "\n\nThe class with the functions says what each does, what it is given and the errors that it throws. A fault in the package itself is thrown as a `LidraBug`.\n\nIt runs in Java from version 17 on, on the systems that this folder has a library for. From version 24 on, Java warns about native libraries unless it is started with `--enable-native-access=ALL-UNNAMED`.\n"
}

fn quoted(text: &str) -> String {
    let mut made = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' | '\\' => made.extend(['\\', letter]),
            '\n' => made += "\\n",
            '\0'..='\u{1f}' | '\u{7f}' => made += &format!("\\{:03o}", letter as u32),
            _ => made.push(letter),
        }
    }
    made + "\""
}

/// Words within a comment that becomes HTML.
fn plain(text: &str) -> String {
    let mut made = String::new();
    for letter in text.chars() {
        match letter {
            '&' => made += "&amp;",
            '<' => made += "&lt;",
            '>' => made += "&gt;",
            '@' => made += "&#64;",
            '\\' => made += "&#92;",
            '/' if made.ends_with('*') => made += "&#47;",
            _ => made.push(letter),
        }
    }
    made
}

/// A comment of paragraphs, and what follows them, such as `@param`.
fn described(about: &[String], tags: &[String], indent: &str) -> String {
    let mut lines: Vec<String> = about.iter().filter(|line| !line.is_empty()).enumerate().map(|(at, line)| if at == 0 { line.clone() } else { format!("<p>{line}") }).collect();
    lines.extend(tags.iter().cloned());
    match lines.as_slice() {
        [] => String::new(),
        [one] if !one.contains('\n') => format!("{indent}/** {one} */\n"),
        lines => format!("{indent}/**\n{}{indent} */\n", lines.iter().flat_map(|line| line.split('\n')).map(|line| format!("{indent} * {line}\n")).collect::<String>()),
    }
}

/// Whether a word stands in Java code by itself.
fn has_word(code: &str, word: &str) -> bool {
    let is_part = |letter: char| letter.is_alphanumeric() || letter == '_' || letter == '.';
    code.match_indices(word).any(|(at, _)| !code[..at].ends_with(is_part) && !code[at + word.len()..].starts_with(|letter: char| letter.is_alphanumeric() || letter == '_'))
}

fn field_names(fields: &[Field], more: &[&str]) -> Vec<String> {
    let mut taken = Taken::with(OF_OBJECTS.iter().chain(more).copied());
    fields.iter().map(|field| taken.free(kept(camel(&field.name)))).collect()
}

struct Writer<'w> {
    world: &'w World<'w>,
    surface: &'w Surface,
    types: HashMap<Type, String>,
    errors: Vec<String>,
    /// The names of all kinds, and the lines of those that are made from others, each once.
    named: Taken,
    kinds: Vec<(String, String)>,
    known: HashMap<Type, String>,
}

/// What a package for Java holds.
pub struct Package {
    /// Each file of Java, by its name in the package.
    pub files: Vec<(String, String)>,
    pub trial: String,
}

// @spec CALLED-020, CALLED-022, CALLED-023
pub fn write(world: &World, surface: &Surface, consts: &[Held], package: &str, version: &str) -> Package {
    let mut taken = Taken::with(USED.into_iter().chain(IMPORTS.map(|(name, _)| name)).chain(surface.access.iter().map(|access| access.name)));
    let own = taken.free(pascal(&surface.name));
    let errors: Vec<String> = surface.errors.iter().map(|id| taken.free(pascal(&world.errors[*id].name))).collect();
    let types: HashMap<Type, String> = surface.types.iter().map(|of| (of.clone(), taken.free(pascal(&world.name_apart(of))))).collect();
    let mut writer = Writer { world, surface, types, errors, named: Taken::with(["FIRST", "ERRORS"]), kinds: vec![], known: HashMap::new() };
    for of in &surface.types {
        let name = writer.named.free(snake(&writer.types[of]).to_uppercase());
        writer.known.insert(of.clone(), name);
    }
    let error_kinds: Vec<String> = writer.errors.clone().iter().map(|name| writer.named.free(snake(name).to_uppercase())).collect();

    let mut files: Vec<(String, String)> = Vec::new();
    let mut kinds = String::new();
    for access in &surface.access {
        files.push((access.name.into(), access_class(access)));
        let name = writer.named.free(access.name.to_uppercase());
        let _ = writeln!(kinds, "    static final Lidra.Kind<{0}> {name} = Lidra.handed(it -> it.steps);\n", access.name);
    }
    for (at, of) in surface.types.iter().enumerate() {
        let class = writer.class(of, surface.functions.len() + at, &taken, &mut kinds);
        files.push((writer.types[of].clone(), class));
    }
    for (at, id) in surface.errors.iter().enumerate() {
        let error = &world.errors[*id];
        let name = writer.errors[at].clone();
        let names = field_names(&error.fields, &OF_ERRORS);
        let each = || error.fields.iter().zip(&names);
        let given: Vec<String> = each().map(|(field, name)| format!("{} {name}", writer.of(&field.of, false))).collect();
        let mut class = format!("{}public final class {name} extends LidraError {{\n", described(&[plain(&world.meaning(*id))], &[], ""));
        given.iter().for_each(|field| class += &format!("    private final {field};\n"));
        let sets: String = names.iter().map(|name| format!("        this.{name} = {name};\n")).collect();
        let _ = writeln!(class, "{}    public {name}({}) {{\n        this({}{}{});\n    }}", if given.is_empty() { "" } else { "\n" }, given.join(", "), words(&world.why(error.words), &error.fields, &names), if names.is_empty() { ", null" } else { ", null, " }, names.join(", "));
        // The second input only tells the two apart.
        let _ = writeln!(class, "\n    {name}(String said, Lidra.In in{}{}) {{\n        super(said);\n{sets}    }}", if given.is_empty() { "" } else { ", " }, given.join(", "));
        for (field, name) in each() {
            let _ = writeln!(class, "\n{}    public {} {name}() {{\n        return {name};\n    }}", described(&writer.said(&field.of).into_iter().map(|said| capital(&said) + ".").collect::<Vec<_>>(), &[], "    "), writer.of(&field.of, false));
        }
        let puts: String = each().map(|(field, name)| writer.put("it", field, name)).collect();
        let takes: Vec<String> = error.fields.iter().map(|field| format!("{}.take(in)", writer.kind(&field.of).trim_start_matches("Kinds."))).collect();
        kinds += &kind(&name, &error_kinds[at], &puts, &format!("return new {name}({});", ["in.text()".to_string(), "in".into()].into_iter().chain(takes).collect::<Vec<_>>().join(", ")));
        files.push((name, class + "}\n"));
    }

    let mut inside = Taken::default();
    let functions: Vec<String> = {
        let mut names = Taken::with(OF_OBJECTS);
        surface.functions.iter().map(|function| names.free(kept(camel(&function.name)))).collect()
    };
    let mut top = vec![plain(&format!("{} {version}. {}", surface.name, surface.goal))];
    top.extend(surface.reaches.iter().map(|line| plain(line)));
    let mut class = format!("{}public final class {own} {{\n", described(&top, &[], ""));
    for (id, held) in surface.consts.iter().zip(consts) {
        let of = &world.consts[*id].of;
        let name = inside.free(snake(&world.consts[*id].name).to_uppercase());
        let written = match held {
            Held::Bool(it) => it.to_string(),
            Held::Whole(it) if *of == Type::Num(Num::Int) => format!("{it}L"),
            Held::Text(it) if *of == Type::Text => quoted(&String::from_utf8_lossy(it)),
            _ => format!("{}.take(new Lidra.In(java.util.HexFormat.of().parseHex({})))", writer.kind(of), quoted(&trial::bytes(world, of, held).iter().map(|byte| format!("{byte:02x}")).collect::<String>())),
        };
        let _ = writeln!(class, "    public static final {} {name} = {written};\n", writer.of(of, false));
    }
    let _ = writeln!(class, "    private {own}() {{}}");
    let mut inside = taken;
    for (at, (function, name)) in surface.functions.iter().zip(&functions).enumerate() {
        class += &writer.function(at, function, name, &own, &error_kinds, &mut inside);
    }
    files.push((own.clone(), class + "}\n"));

    files.push(("LidraError".into(), "/** What every error that the library lists has in common. */\npublic abstract class LidraError extends Exception {\n    LidraError(String said) {\n        super(said);\n    }\n}\n".into()));
    files.push(("LidraBug".into(), "/** A fault in the library. The program that called it can go on. */\npublic final class LidraBug extends RuntimeException {\n    LidraBug(String said) {\n        super(said);\n    }\n}\n".into()));
    let tried: Vec<String> = surface.crossing().map(|of| writer.kind(of)).collect();
    for (_, line) in &writer.kinds {
        let _ = writeln!(kinds, "    static final Lidra.Kind<{line};\n");
    }
    let _ = writeln!(kinds, "    static final List<Lidra.Kind<? extends LidraError>> ERRORS = List.of({});", error_kinds.join(", "));
    files.push(("Kinds".into(), format!("/** How each type is written and read. */\nfinal class Kinds {{\n    private Kinds() {{}}\n\n{kinds}}}\n")));
    let headed = |code: &str| {
        let imports: String = IMPORTS.iter().filter(|(name, _)| has_word(code, name)).map(|(_, import)| format!("import {import};\n")).collect();
        format!("package {package};\n\n{imports}{}{code}", if imports.is_empty() { "" } else { "\n" })
    };
    let mut files: Vec<(String, String)> = files.into_iter().map(|(name, code)| (format!("{name}.java"), headed(&code))).collect();
    files.push(("Lidra.java".into(), format!("package {package};\n{}", include_str!("java/Lidra.java"))));
    let trial = include_str!("java/Trial.java").replace("Kinds.FIRST", &surface.functions.len().to_string()).replace("Kinds.TRIED", &format!("java.util.List.<Lidra.Kind<?>>of({})", tried.join(", ")));
    Package { files, trial: format!("package {package};\n{trial}") }
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

fn access_class(access: &super::surface::Access) -> String {
    let name = access.name;
    let mut class = format!("/** {name} for a call to use{}. */\npublic final class {name} {{\n    public static final {name} ALL = new {name}(Lidra.Steps.NONE);\n\n    final Lidra.Steps steps;\n\n    private {name}(Lidra.Steps steps) {{\n        this.steps = steps;\n    }}\n", if access.limits.is_empty() { "" } else { ", all or a part" });
    for (at, (limit, what)) in access.limits.iter().enumerate() {
        let _ = writeln!(class, "\n    public {name} {}(String {what}) {{\n        return new {name}(steps.and({}, {what}));\n    }}", camel(limit), at + 2);
    }
    class + "}\n"
}

/// The code of a kind that writes and reads one class.
fn kind(class: &str, name: &str, puts: &str, takes: &str) -> String {
    format!("    static final Lidra.Kind<{class}> {name} = new Lidra.Kind<>() {{\n        void put(Lidra.Out out, {class} it) {{\n{puts}        }}\n\n        {class} take(Lidra.In in) {{\n            {takes}\n        }}\n    }};\n\n")
}

/// The words of an error that Java makes, with the values of its fields.
fn words(words: &str, fields: &[Field], names: &[String]) -> String {
    let mut parts = Vec::new();
    let mut left = words;
    let next = |left: &str| fields.iter().zip(names).filter_map(|(field, name)| Some((left.find(&format!("{{{}}}", field.name))?, field.name.len() + 2, name.clone()))).min();
    while let Some((at, size, name)) = next(left) {
        if at > 0 || parts.is_empty() {
            parts.push(quoted(&left[..at]));
        }
        parts.push(name);
        left = &left[at + size..];
    }
    if !left.is_empty() || parts.is_empty() {
        parts.push(quoted(left));
    }
    parts.join(" + ")
}

impl Writer<'_> {
    /// Java's own class for what crosses as text, with its kind.
    fn time(&self, of: &Type) -> Option<(&'static str, &'static str)> {
        let known = &self.world.known;
        let Type::Made(id, _) = of else { return None };
        [
            (known.date, "LocalDate", "DATE"),
            (known.time_of_day, "LocalTime", "TIME_OF_DAY"),
            (known.local_time, "LocalDateTime", "LOCAL_TIME"),
            (known.time, "Instant", "TIME"),
            (known.year_month, "YearMonth", "YEAR_MONTH"),
            (known.month_day, "MonthDay", "MONTH_DAY"),
            (known.duration, "Duration", "DURATION"),
        ]
        .into_iter()
        .find(|(known, _, _)| known == id)
        .map(|(_, class, kind)| (class, kind))
    }

    /// A type as Java writes it, `boxed` where it stands within another.
    fn of(&self, of: &Type, boxed: bool) -> String {
        let known = &self.world.known;
        if let Some(access) = self.world.access(of) {
            return access.name.into();
        }
        if let Some(name) = self.types.get(of) {
            return name.clone();
        }
        if let Some((class, _)) = self.time(of) {
            return class.into();
        }
        let either = |plain: &str, class: &str| if boxed { class.to_string() } else { plain.to_string() };
        match of {
            Type::Bool => either("boolean", "Boolean"),
            Type::Nothing => either("void", "Void"),
            Type::Num(num) => match num {
                Num::Decimal => "BigDecimal".into(),
                Num::Float => either("double", "Double"),
                Num::Float32 => either("float", "Float"),
                Num::Int8 => either("byte", "Byte"),
                Num::Int16 => either("short", "Short"),
                Num::Int32 | Num::UInt8 | Num::UInt16 => either("int", "Integer"),
                _ => either("long", "Long"),
            },
            Type::Made(id, _) if *id == known.bytes => "byte[]".into(),
            Type::Made(id, inside) if *id == known.option => self.of(&inside[0], true),
            Type::Made(id, inside) if [known.list, known.set, known.map].contains(id) => {
                let word = if *id == known.list {
                    "List"
                } else if *id == known.set {
                    "Set"
                } else {
                    "Map"
                };
                format!("{word}<{}>", inside.iter().map(|of| self.of(of, true)).collect::<Vec<_>>().join(", "))
            }
            _ => "String".into(),
        }
    }

    /// What Java's type does not say about a value.
    fn said(&self, of: &Type) -> Option<String> {
        let known = &self.world.known;
        match of {
            Type::Num(num @ (Num::UInt8 | Num::UInt16 | Num::UInt32 | Num::UInt64)) => num.limits().map(|(least, most)| format!("a whole number from {least} to {most}")),
            Type::Made(id, inside) if *id == known.option => Some(self.said(&inside[0]).map_or("null where there is none".into(), |said| format!("{said}, or null"))),
            Type::Made(id, inside) if [known.list, known.set].contains(id) => self.said(&inside[0]).map(|said| format!("each {said}")),
            of if self.time(of).is_some() => None,
            of => self.world.said(of).map(|said| said.what.to_string()),
        }
    }

    /// What reads and writes a value of this type.
    fn kind(&mut self, of: &Type) -> String {
        format!("Kinds.{}", match self.kind_of(of) {
            Ok(own) => own,
            Err(shared) => return format!("Lidra.{shared}"),
        })
    }

    /// The name of a kind in `Kinds`, or of one that every package has.
    fn kind_of(&mut self, of: &Type) -> Result<String, &'static str> {
        let world = self.world;
        let known = &world.known;
        if let Some(access) = world.access(of) {
            return Ok(access.name.to_uppercase());
        }
        if let Some(name) = self.known.get(of) {
            return Ok(name.clone());
        }
        if let Some((_, kind)) = self.time(of) {
            return Err(kind);
        }
        let made = match of {
            Type::Bool => return Err("BOOL"),
            Type::Num(num) => {
                return Err(match num {
                    Num::Decimal => "DECIMAL",
                    Num::Float => "FLOAT",
                    Num::Float32 => "FLOAT32",
                    Num::Int8 => "INT8",
                    Num::Int16 => "INT16",
                    Num::Int32 => "INT32",
                    Num::UInt8 => "UINT8",
                    Num::UInt16 => "UINT16",
                    Num::UInt32 => "UINT32",
                    Num::UInt64 => "UINT64",
                    _ => "INT",
                })
            }
            Type::Made(id, _) if *id == known.bytes => return Err("BYTES"),
            Type::Made(id, inside) if [known.option, known.list, known.set, known.map].contains(id) => {
                let word = if *id == known.option {
                    "new Lidra.Maybe<>"
                } else if *id == known.list {
                    "Lidra.list"
                } else if *id == known.set {
                    "Lidra.set"
                } else {
                    "Lidra.map"
                };
                let inside: Vec<String> = inside.iter().map(|of| self.kind(of).trim_start_matches("Kinds.").to_string()).collect();
                format!("{word}({})", inside.join(", "))
            }
            _ => return Err("TEXT"),
        };
        let name = self.named.free(self.name_of(of));
        self.kinds.push((name.clone(), format!("{}> {name} = {made}", self.of(of, true))));
        self.known.insert(of.clone(), name.clone());
        Ok(name)
    }

    /// A name for a kind that is made from others, such as `LIST_OF_LINE`.
    fn name_of(&self, of: &Type) -> String {
        let known = &self.world.known;
        match of {
            Type::Made(id, inside) if [known.option, known.list, known.set, known.map].contains(id) => {
                let word = if *id == known.option {
                    "MAYBE"
                } else if *id == known.list {
                    "LIST_OF"
                } else if *id == known.set {
                    "SET_OF"
                } else {
                    "MAP_OF"
                };
                inside.iter().fold(word.to_string(), |name, of| name + "_" + &self.name_of(of))
            }
            of => self.known.get(of).cloned().unwrap_or_else(|| snake(&self.world.name_apart(of)).to_uppercase()),
        }
    }

    /// The line that writes a field.
    fn put(&mut self, from: &str, field: &Field, name: &str) -> String {
        format!("            out.put({}, {}, {from}.{name}());\n", quoted(&format!(".{name}")), self.kind(&field.of).trim_start_matches("Kinds."))
    }

    fn takes(&mut self, fields: &[Field]) -> String {
        fields.iter().map(|field| format!("{}.take(in)", self.kind(&field.of).trim_start_matches("Kinds."))).collect::<Vec<_>>().join(", ")
    }

    /// A record, from its comment to the brace that opens it.
    fn record(&self, name: &str, about: &[String], fields: &[Field], names: &[String], indent: &str) -> String {
        let tags: Vec<String> = fields.iter().zip(names).filter_map(|(field, name)| self.said(&field.of).map(|said| format!("@param {name} {}", plain(&said)))).collect();
        let fields: Vec<String> = fields.iter().zip(names).map(|(field, name)| format!("{} {name}", self.of(&field.of, false))).collect();
        format!("{}{indent}public record {name}({})", described(about, &tags, indent), fields.join(", "))
    }

    /// Writes one type, and the kind that carries it.
    // @spec CALLED-031
    fn class(&mut self, of: &Type, at: usize, taken: &Taken, kinds: &mut String) -> String {
        let world = self.world;
        let Type::Made(id, inside) = of else { return String::new() };
        let (name, kind_name) = (self.types[of].clone(), self.known[of].clone());
        let info = &world.types[*id];
        let mut about: Vec<String> = world.about_type(*id).iter().map(|line| plain(line)).collect();
        let fields = match &info.kind {
            TypeKind::Cases(cases) if cases.iter().all(|case| case.fields.is_empty()) => {
                let mut own = Taken::default();
                let all: Vec<String> = cases.iter().map(|case| own.free(snake(&case.name).to_uppercase())).collect();
                let _ = writeln!(kinds, "    static final Lidra.Kind<{name}> {kind_name} = Lidra.names({name}.values());\n");
                return format!("{}public enum {name} {{\n    {}\n}}\n", described(&about, &[], ""), all.join(",\n    "));
            }
            TypeKind::Cases(cases) => {
                let mut own = taken.clone();
                let mut class = format!("{}public sealed interface {name} {{\n", described(&about, &[], ""));
                let (mut puts, mut takes) = (String::new(), String::new());
                for (at, case) in cases.iter().enumerate() {
                    let case = own.free(pascal(&case.name));
                    let fields = world.case_fields(*id, inside, at);
                    let names = field_names(&fields, &[]);
                    let _ = writeln!(class, "{}{} implements {name} {{}}", if at == 0 { "" } else { "\n" }, self.record(&case, &[], &fields, &names, "    ").replace("public record", "record"));
                    let _ = writeln!(puts, "{} (it instanceof {name}.{case} one) {{\n                out.count({at});", if at == 0 { "            if" } else { " else if" });
                    for (field, named) in fields.iter().zip(&names) {
                        puts += &format!("    {}", self.put("one", field, named));
                    }
                    puts += "            }";
                    let _ = writeln!(takes, "                case {at} -> new {name}.{case}({});", self.takes(&fields));
                }
                *kinds += &kind(&name, &kind_name, &(puts + "\n"), &format!("return switch (in.count()) {{\n{takes}                default -> throw new IllegalStateException();\n            }};"));
                return class + "}\n";
            }
            TypeKind::Named(base) => vec![Field { name: "value".into(), of: base.clone() }],
            _ => world.fields(*id, inside).unwrap_or_default(),
        };
        let names = field_names(&fields, &[]);
        let puts: String = fields.iter().zip(&names).map(|(field, name)| self.put("it", field, name)).collect();
        *kinds += &kind(&name, &kind_name, &puts, &format!("return new {name}({});", self.takes(&fields)));
        if info.rules.is_empty() {
            return self.record(&name, &about, &fields, &names, "") + " {}\n";
        }
        // Java lets nothing fail with a listed error while a record is made.
        about.push(format!("{{@link #of}} checks the rule{} at once, and every call that is given one checks again.", if info.rules.len() == 1 { "" } else { "s" }));
        let throws = self.throws(&rules_in(world, of));
        let given: Vec<String> = fields.iter().zip(&names).map(|(field, name)| format!("{} {name}", self.of(&field.of, false))).collect();
        format!("{} {{\n    /** Makes one that keeps its rules. */\n    public static {name} of({}){throws} {{\n        return Lidra.checked({at}, {}, Kinds.{kind_name}, new {name}({}));\n    }}\n}}\n", self.record(&name, &about, &fields, &names, ""), given.join(", "), quoted(&name), names.join(", "))
    }

    fn error(&self, id: ErrorId) -> Option<(usize, &str)> {
        let at = self.surface.errors.iter().position(|known| *known == id)?;
        Some((at, &self.errors[at]))
    }

    fn throws(&self, errors: &[ErrorId]) -> String {
        let names: Vec<&str> = errors.iter().filter_map(|id| Some(self.error(*id)?.1)).collect();
        if names.is_empty() { String::new() } else { format!(" throws {}", names.join(", ")) }
    }

    // @spec CALLED-022, CALLED-025, CALLED-060
    fn function(&mut self, at: usize, function: &Offered, name: &str, own: &str, error_kinds: &[String], inside: &mut Taken) -> String {
        let world = self.world;
        let mut taken = Taken::with(["out", "in"]);
        let names: Vec<String> = function.params.iter().map(|param| taken.free(kept(camel(input(&param.name))))).collect();
        let throws = self.throws(&function.errors);
        let about: Vec<String> = function.reasons.iter().map(|line| plain(line)).collect();
        let result = self.of(&function.result, false);
        let returned = self.said(&function.result).map(|said| format!("@return {}", plain(&said)));
        let raised: Vec<String> = function.errors.iter().filter_map(|id| Some(format!("@throws {} {}", self.error(*id)?.1, plain(&world.meaning(*id))))).collect();
        let (mut code, mut types, mut lines) = (String::new(), Vec::new(), Vec::new());
        for (param, name_here) in function.params.iter().zip(&names) {
            if let Type::Function(given) = &param.of {
                let class = inside.free(pascal(&function.name) + &capital(name_here));
                let mut own_names = Taken::with(OF_OBJECTS);
                let inputs: Vec<String> = given.params.iter().map(|(name, of)| format!("{} {}", self.of(of, false), own_names.free(kept(camel(input(name)))))).collect();
                let errors: Vec<ErrorId> = given.fails.iter().filter_map(|fail| if let Fail::Known(id) = fail { Some(*id) } else { None }).collect();
                // One of its own that stands in the way of an object's gets another name, as anywhere.
                let method = Taken::with(OF_OBJECTS).free(name_here.clone());
                let _ = writeln!(code, "\n    /** What {{@link {own}#{name}}} is given as {name_here}. */\n    @FunctionalInterface\n    public interface {class} {{\n        {} {method}({}){};\n    }}", self.of(&given.result, false), inputs.join(", "), self.throws(&errors));
                let takes: Vec<String> = given.params.iter().map(|(_, of)| format!("{}.take(in)", self.kind(of))).collect();
                let call = format!("{name_here}.{method}({})", takes.join(", "));
                let gives = if given.result == Type::Nothing { format!("{call};\nreturn Lidra.gives({}, null, null);", quoted(name_here)) } else { format!("return Lidra.gives({}, {}, {call});", quoted(name_here), self.kind(&given.result)) };
                let body = if errors.is_empty() {
                    gives
                } else {
                    let catches: String = errors.iter().filter_map(|id| self.error(*id)).map(|(at, error)| format!(" catch ({error} why) {{\n    return Lidra.fails({}, {at}, Kinds.{}, why);\n}}", quoted(name_here), error_kinds[at])).collect();
                    format!("try {{\n    {}\n}}{catches}", gives.replace('\n', "\n    "))
                };
                lines.push(format!("        out.ask({}, {name_here}, in -> {{\n            {}\n        }});\n", quoted(name_here), body.replace('\n', "\n            ")));
                types.push(class);
            } else {
                lines.push(format!("        out.put({}, {}, {name_here});\n", quoted(name_here), self.kind(&param.of)));
                types.push(self.of(&param.of, false));
            }
        }
        let call = if function.result == Type::Nothing { format!("Lidra.run({at}, out);") } else { format!("return {}.take(Lidra.run({at}, out));", self.kind(&function.result)) };
        let mut one = |full: bool| {
            let mut tags: Vec<String> = Vec::new();
            let (mut given, mut puts) = (Vec::new(), String::new());
            for (place, param) in function.params.iter().enumerate() {
                if param.start.is_some() {
                    puts += &format!("        out.flag({full});\n");
                    if !full {
                        continue;
                    }
                }
                tags.extend(self.said(&param.of).map(|said| format!("@param {} {}", names[place], plain(&said))));
                given.push(format!("{} {}", types[place], names[place]));
                puts += &lines[place];
            }
            tags.extend(returned.iter().chain(&raised).cloned());
            let mut about = about.clone();
            if !full {
                let left: Vec<&str> = function.params.iter().zip(&names).filter(|(param, _)| param.start.is_some()).map(|(_, name)| name.as_str()).collect();
                about.push(format!("The library says where {} {}.", left.join(" and "), if left.len() == 1 { "starts" } else { "start" }));
            }
            let _ = writeln!(code, "\n{}    public static {result} {name}({}){throws} {{\n        Lidra.Out out = new Lidra.Out();\n{puts}        {call}\n    }}", described(&about, &tags, "    "), given.join(", "));
        };
        if function.params.iter().any(|param| param.start.is_some()) {
            one(false);
        }
        one(true);
        code
    }
}
