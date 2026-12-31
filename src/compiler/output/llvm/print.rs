//! Writes one function of the steps in LLVM's form.

use super::debug::Debug;
use std::path::PathBuf;
use super::heads::{Ty, OF_C};
use super::kinds::{Kinds, Parts};
use crate::compiler::steps::lower::Site;
use crate::shared::fingerprint::fingerprint;
use crate::compiler::steps::code::{By, Code, Function, Item, Line, Of, Origin, Place as Source};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// What a program is for, which changes what a turn of a loop costs.
#[derive(Clone)]
pub struct Purpose {
    pub tests: bool,
    pub tasks: bool,
    /// Whether it is built as WebAssembly, whose addresses are half as long.
    pub wasm: bool,
    /// What the names of the program and its runtime start with for the linker, so that no
    /// library's function can have the same one.
    pub own: String,
    /// What a debugger is told of it, if anything.
    pub shows: Option<Shows>,
}

impl Purpose {
    /// Whether the program is to be built soon rather than made quick.
    pub fn soon(&self) -> bool {
        self.shows.as_ref().is_some_and(|shows| shows.all)
    }
}

/// What a debugger is told of a program.
#[derive(Clone)]
pub struct Shows {
    /// Where the program's files are.
    pub files: Vec<PathBuf>,
    /// Whether LLVM leaves the program as it is written, so that no value is ever missing.
    pub all: bool,
}

/// What the functions of a program share: its types, its letters, and what they call.
pub struct Press<'s, 'w> {
    pub kinds: Kinds<'s, 'w>,
    pub purpose: Purpose,
    pub debug: Option<Debug>,
    /// The places in the source that the program tells of, by their numbers.
    sites: Vec<Site>,
    /// What the program has under each name that was asked for.
    items: HashMap<String, Option<Rc<Item>>>,
    /// Texts, rows and places that never change. Each has its name from what it holds, so that
    /// the same steps look the same in every program.
    pub fixed: BTreeMap<String, String>,
    /// The runtime's functions and variables that the program names, as it knows them.
    pub declared: BTreeMap<String, String>,
    /// The runtime's functions whose values go by address.
    pub by_address: BTreeSet<String>,
}

/// A value: what it is, and what LLVM calls it.
#[derive(Clone, Debug)]
struct Value {
    of: Ty,
    text: String,
}

impl Value {
    fn new(of: Ty, text: impl Into<String>) -> Value {
        Value { of, text: text.into() }
    }

    fn number(&self) -> Option<i128> {
        self.text.parse().ok()
    }
}

/// Where a value stands: its address, and what is there.
#[derive(Clone, Debug)]
struct Place {
    of: Ty,
    at: String,
}

struct Block {
    lines: String,
    /// Whether something already leads away from its end.
    ended: bool,
}

struct Writer<'p, 's, 'w> {
    press: &'p mut Press<'s, 'w>,
    name: &'p str,
    blocks: Vec<Block>,
    now: usize,
    /// The variables, those of the innermost lines last.
    scopes: Vec<HashMap<String, Place>>,
    marks: HashMap<String, usize>,
    /// Where the next turn of each loop starts.
    turns: Vec<usize>,
    room: String,
    count: usize,
    gives: Ty,
    /// Where the function comes from, with the number of the note on it for a debugger.
    origin: Option<(&'p Origin, usize)>,
    /// The number of the note on the line that is being written.
    from: Option<usize>,
    /// The places of what a debugger shows and the program may let go.
    shown: HashSet<String>,
}

const POINTER: &str = "i64";

/// What a debugger shows for a text that the rest of its function does not use. What else is
/// let go has no address then.
const GONE: &str = "<used for the last time above>";

/// The same for one that the function has not come to.
const NOT_YET: &str = "<not there yet>";

fn is_small(of: &Ty) -> Option<&'static str> {
    match of {
        Ty::Bool => Some("zeroext"),
        Ty::Int(8 | 16, true) => Some("signext"),
        Ty::Int(8 | 16, false) => Some("zeroext"),
        _ => None,
    }
}

/// Whether a value of this type can go between the program and its runtime.
pub fn crosses(of: &Ty) -> bool {
    // Machines differ in how they hand over what is larger than their registers.
    !matches!(of, Ty::Whole(_) | Ty::Row(..) | Ty::Int(128, _))
}

/// Letters in quotes, as LLVM writes them.
pub fn quoted(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| if (b' '..=b'~').contains(byte) && !b"\"\\".contains(byte) { char::from(*byte).to_string() } else { format!("\\{byte:02X}") }).collect()
}

/// A number with a point in LLVM's form, which is its bits.
fn floating(number: f64) -> String {
    format!("0x{:016X}", number.to_bits())
}

impl<'s, 'w> Press<'s, 'w> {
    pub fn new(kinds: Kinds<'s, 'w>, purpose: Purpose, sites: &[Site]) -> Press<'s, 'w> {
        let debug = purpose.shows.clone().map(Debug::new);
        Press { kinds, purpose, debug, sites: sites.to_vec(), items: HashMap::new(), fixed: BTreeMap::new(), declared: BTreeMap::new(), by_address: BTreeSet::new() }
    }

    pub fn letters(&mut self, text: &[u8]) -> String {
        self.fix("letters", format!("[{} x i8] c\"{}\\00\", align 1", text.len() + 1, quoted(text)))
    }

    /// Makes something that never changes part of the program, and gives its address.
    fn fix(&mut self, what: &str, holds: String) -> String {
        let name = format!("@{what}.{}", fingerprint(&holds));
        self.fixed.entry(name.clone()).or_insert_with(|| format!("{name} = private unnamed_addr constant {holds}\n"));
        name
    }

    fn row(&mut self, of: &str, all: &str) -> String {
        self.fix("row", format!("{of} {all}"))
    }

    fn site(&mut self, at: usize) -> String {
        let Site { place, code, purpose } = self.sites[at].clone();
        let parts = [place, code, purpose].map(|text| format!("ptr {}", self.letters(text.as_bytes())));
        let of = self.kinds.memory(&Ty::whole("site"));
        self.fix("site", format!("{of} {{ {} }}", parts.join(", ")))
    }

    /// The type of a function with these: what it gives, and what it takes.
    pub fn head(&mut self, gives: &Ty, takes: &[Ty], names: Option<&str>, called: &str) -> String {
        let small = is_small(gives).map_or(String::new(), |small| format!("{small} "));
        let takes: Vec<String> = takes
            .iter()
            .enumerate()
            .map(|(at, of)| {
                let small = is_small(of).map_or(String::new(), |small| format!(" {small}"));
                let name = names.map_or(String::new(), |start| format!(" %{start}{at}"));
                format!("{}{small}{name}", self.kinds.value(of))
            })
            .collect();
        format!("{small}{} @{called}({})", self.kinds.value(gives), takes.join(", "))
    }

    /// The item of the program that has this name.
    pub fn item(&mut self, name: &str) -> Option<Rc<Item>> {
        if let Some(item) = self.items.get(name) {
            return item.clone();
        }
        let item = match self.kinds.shapes.items.get(name) {
            Some(item) => Some(item.clone()),
            // The runtime has its own way of some of what is made for each type.
            None if self.kinds.heads.function(name).is_some() => None,
            None => self.kinds.shapes.part(name),
        };
        let item = item.map(Rc::new);
        self.items.insert(name.into(), item.clone());
        item
    }

    /// What a function of the program gives and takes.
    pub fn signature(&mut self, function: &Function) -> (Ty, Vec<Ty>) {
        (function.gives.as_ref().map_or(Ty::Void, |of| self.kinds.of(of)), function.takes.iter().map(|(of, _)| self.kinds.of(of)).collect())
    }

    // ---- Items ----

    /// Something of the program in LLVM's form, which nothing outside it can name.
    pub fn write(&mut self, name: &str, item: &Item) -> String {
        match item {
            Item::Function(function) => self.function(name, function),
            Item::Outside { does, here: true } => self.function(&format!("\"{name}\""), does).replacen("define internal ", "define ", 1),
            Item::Outside { does, .. } => {
                let (gives, takes) = self.signature(does);
                format!("declare {}\n", self.head(&gives, &takes, None, &format!("\"{name}\"")))
            }
            Item::Whole { .. } => String::new(),
            Item::Text(bytes) => {
                let size = bytes.len();
                let head = self.kinds.memory(&Ty::whole("head"));
                format!("@{name} = internal global {{ {head}, i64, i64, [{} x i8] }} {{ {head} zeroinitializer, i64 {size}, i64 {size}, [{} x i8] c\"{}\\00\" }}\n", size + 1, size + 1, quoted(bytes))
            }
            Item::Cell(of) | Item::Const { of, .. } => {
                let of = self.kinds.of(of);
                format!("@{name} = internal global {} zeroinitializer\n", self.kinds.sized(&of))
            }
            Item::Marks(count) if self.purpose.tests => format!("@{name} = internal global [{count} x i8] zeroinitializer\n"),
            Item::Marks(_) => String::new(),
            Item::Closure(runs) => {
                let of = self.kinds.memory(&Ty::whole("closure"));
                format!("@{name} = internal global {of} {{ {} zeroinitializer, ptr @{runs}, ptr null, ptr null }}\n", self.kinds.memory(&Ty::whole("head")))
            }
            Item::ErrorKind { name: words, words: says, show, share } => {
                let letters = self.letters(words.as_bytes());
                format!("@{name} = internal constant {} {{ ptr {letters}, ptr @{says}, ptr @{show}, ptr @{share} }}\n", self.kinds.memory(&Ty::whole("error_kind")))
            }
            Item::Error { whole, kind } => {
                let [of, error, head] = [whole.as_str(), "error", "head"].map(|of| self.kinds.memory(&Ty::whole(of)));
                format!("@{name} = internal global {of} {{ {error} {{ {head} zeroinitializer, ptr @{kind} }} }}\n")
            }
            Item::Fixed(of, given) => {
                let whole = Ty::whole(*of);
                let value = self.fixed_parts(given, &whole);
                format!("@{name} = internal constant {} {value}\n", self.kinds.memory(&whole))
            }
            Item::Rows(of, rows) => {
                let whole = Ty::whole(*of);
                let of = self.kinds.memory(&whole);
                let rows: Vec<String> = rows.iter().map(|parts| format!("{of} {}", self.fixed_parts(parts, &whole))).collect();
                format!("@{name} = internal constant [{} x {of}] [{}]\n", rows.len(), rows.join(", "))
            }
            Item::Known(of, value) => {
                let of = self.kinds.of(of);
                let value = self.fixed(value, &of);
                format!("@{name} = internal global {} {value}\n", self.kinds.memory(&of))
            }
            Item::Standing(parts) => {
                let of: Vec<Ty> = parts.iter().map(|(of, _)| self.kinds.of(of)).collect();
                let written: Vec<String> = of.iter().map(|of| self.kinds.memory(of)).collect();
                let values: Vec<String> = parts.iter().zip(of.iter().zip(&written)).map(|((_, value), (of, written))| format!("{written} {}", self.fixed(value, of))).collect();
                format!("@{name} = internal global {{ {} }} {{ {} }}\n", written.join(", "), values.join(", "))
            }
            Item::Bytes(bytes) => format!("@{name} = internal constant [{} x i8] c\"{}\"\n", bytes.len(), quoted(bytes)),
            Item::Flag(it) => format!("@{name} = internal constant i8 {}\n", u8::from(*it)),
        }
    }

    /// The values of a type's cases that hold nothing.
    pub fn cases_alone(&mut self, of: &str) -> String {
        let [whole, head] = [of, "head"].map(|of| Ty::whole(of));
        let all = self.kinds.cases_alone(of);
        all.iter().map(|(case, name)| format!("@{name} = hidden global {} {{ {} zeroinitializer, i32 {case} }}\n", self.kinds.memory(&whole), self.kinds.memory(&head))).collect()
    }

    /// A value that is known before the program runs, as it stands in memory.
    fn fixed(&mut self, code: &Code, of: &Ty) -> String {
        match code {
            Code::None => "null".into(),
            Code::Empty(_) => "zeroinitializer".into(),
            Code::Made(_, parts) => self.fixed_parts(parts, of),
            Code::Decimal { .. } | Code::Float { .. } => self.number(code),
            Code::Number(0, _) if matches!(of, Ty::At(_)) => "null".into(),
            Code::Number(number, _) => number.to_string(),
            Code::Bool(it) => u8::from(*it).to_string(),
            Code::Letters(text) => self.letters(text),
            Code::Name(name) if matches!(self.item(name).as_deref(), Some(Item::Outside { .. })) => format!("@\"{name}\""),
            Code::Name(name) => {
                self.name_function(name);
                format!("@{name}")
            }
            Code::Place(on) => self.fixed(on, &Ty::any()),
            Code::As(_, on) => self.fixed(on, of),
            Code::Size(of) => self.size(of),
            Code::Before(whole, part) => self.before(whole, part),
            other => panic!("{other:?} is not known before the program runs"),
        }
    }

    /// The same for one made of parts. What is not given is empty.
    fn fixed_parts(&mut self, given: &[Code], of: &Ty) -> String {
        let ((parts, places), [open, close]) = match of {
            Ty::Whole(name) => (self.kinds.places(name).unwrap_or_else(|| panic!("nothing says what {name} looks like")), ["{", "}"]),
            Ty::Row(of, count) => ((vec![(**of).clone(); *count], (0..*count).collect()), ["[", "]"]),
            of => return self.fixed(&given[0], of),
        };
        if given.is_empty() {
            return "zeroinitializer".into();
        }
        let mut values = vec!["zeroinitializer".to_string(); parts.len()];
        for (at, given) in places.into_iter().zip(given) {
            values[at] = self.fixed(given, &parts[at]);
        }
        let all: Vec<String> = parts.iter().zip(values).map(|(of, value)| format!("{} {value}", self.kinds.memory(of))).collect();
        format!("{open} {} {close}", all.join(", "))
    }

    /// A number with a point that the program holds.
    fn number(&mut self, code: &Code) -> String {
        match code {
            Code::Float { digits, single: true } => floating(digits.parse::<f32>().unwrap_or_else(|_| panic!("{digits} is no number")).into()),
            Code::Float { digits, .. } => floating(digits.parse().unwrap_or_else(|_| panic!("{digits} is no number"))),
            Code::Decimal { digits, power, minus } => {
                let parts = [*digits as i128, (*power).into(), (*minus).into()].map(|part| Code::Number(part, None));
                self.fixed_parts(&parts, &Ty::whole("decimal"))
            }
            other => panic!("{other:?} has no point"),
        }
    }

    /// Has the program know a function that it names, if that is one of the runtime's.
    fn name_function(&mut self, name: &str) {
        if self.item(name).is_none() {
            if let Some(head) = self.kinds.heads.function(name).cloned() {
                let gives = self.kinds.known(head.gives);
                let takes: Vec<Ty> = head.takes.into_iter().map(|of| self.kinds.known(of)).collect();
                self.declare(name, &gives, &takes, head.never_returns);
            }
        }
    }

    /// Names something of the program that its runtime has already.
    pub fn elsewhere(&mut self, name: &str, item: &Item) -> String {
        let Item::Function(function) = item else { return format!("@{name} = external hidden global i8\n") };
        let (gives, takes) = self.signature(function);
        format!("declare hidden {} nounwind\n", self.head(&gives, &takes, None, name))
    }

    fn declare(&mut self, name: &str, gives: &Ty, takes: &[Ty], never_returns: bool) {
        if !self.declared.contains_key(name) {
            let head = self.head(gives, takes, None, name);
            self.declared.insert(name.into(), format!("declare hidden {head} nounwind{}\n", if never_returns { " noreturn cold" } else { "" }));
        }
    }

    fn size(&mut self, of: &Of) -> String {
        let of = self.kinds.of(of);
        self.size_of(&of)
    }

    fn size_of(&mut self, of: &Ty) -> String {
        format!("ptrtoint (ptr getelementptr ({}, ptr null, i32 1) to {POINTER})", self.kinds.sized(of))
    }

    fn before(&mut self, whole: &str, part: &str) -> String {
        let parts = self.kinds.parts(whole).unwrap_or_else(|| panic!("nothing says what {whole} looks like"));
        let at = parts.iter().position(|(name, _)| name == part).unwrap_or_else(|| panic!("{whole} has no {part}"));
        format!("ptrtoint (ptr getelementptr ({}, ptr null, i32 0, i32 {at}) to {POINTER})", self.kinds.memory(&Ty::whole(whole)))
    }

    fn function(&mut self, name: &str, function: &Function) -> String {
        let (gives, takes) = self.signature(function);
        let head = self.head(&gives, &takes, Some("in"), name);
        // @spec LLVM-030
        let origin = self.debug.as_mut().and_then(|debug| function.origin.as_ref().map(|origin| (origin, debug.function(origin))));
        let mut writer = Writer { press: self, name, blocks: vec![Block { lines: String::new(), ended: false }], now: 0, scopes: vec![HashMap::new()], marks: HashMap::new(), turns: vec![], room: String::new(), count: 0, gives, origin, from: None, shown: HashSet::new() };
        for (at, (of, (_, called))) in takes.iter().zip(&function.takes).enumerate() {
            let place = writer.variable(called, of.clone());
            writer.store(&place, Value::new(of.clone(), format!("%in{at}")));
        }
        // What puts the inputs in their places belongs to no line, so a debugger stops after it.
        writer.comes_from(function.origin.as_ref().map(|origin| origin.place));
        writer.lines(&function.body);
        if !writer.blocks[writer.now].ended {
            let end = if writer.gives == Ty::Void { "ret void" } else { "unreachable" };
            writer.end(end.into());
        }
        let mut text = format!("define internal {head} nounwind{}{} {{\nstart:\n{}", if function.small { " inlinehint" } else { "" }, origin.map_or(String::new(), |(_, note)| format!(" \"frame-pointer\"=\"all\" !dbg !{note}")), writer.room);
        text += "  br label %b0\n";
        for (at, block) in writer.blocks.iter().enumerate() {
            text += &format!("b{at}:\n{}{}", block.lines, if block.ended { "" } else { "  unreachable\n" });
        }
        text + "}\n"
    }
}

impl Writer<'_, '_, '_> {
    // ---- Blocks ----

    fn put(&mut self, line: String) {
        let block = &mut self.blocks[self.now];
        if !block.ended {
            block.lines += "  ";
            block.lines += &line;
            if let Some(from) = self.from {
                block.lines += &format!(", !dbg !{from}");
            }
            block.lines.push('\n');
        }
    }

    /// Ends the block with what leads away from it.
    fn end(&mut self, line: String) {
        self.put(line);
        self.blocks[self.now].ended = true;
    }

    fn block(&mut self) -> usize {
        self.blocks.push(Block { lines: String::new(), ended: false });
        self.blocks.len() - 1
    }

    fn go(&mut self, to: usize) {
        self.end(format!("br label %b{to}"));
    }

    fn branch(&mut self, test: &Value, yes: usize, no: usize) {
        self.end(format!("br i1 {}, label %b{yes}, label %b{no}", test.text));
    }

    fn mark(&mut self, name: &str) -> usize {
        if let Some(block) = self.marks.get(name) {
            return *block;
        }
        let block = self.block();
        self.marks.insert(name.into(), block);
        block
    }

    fn fresh(&mut self) -> String {
        self.count += 1;
        format!("%x{}", self.count)
    }

    /// A line that makes a value.
    fn make(&mut self, of: Ty, line: String) -> Value {
        let name = self.fresh();
        self.put(format!("{name} = {line}"));
        Value::new(of, name)
    }

    // ---- Places ----

    fn space(&mut self, of: Ty) -> Place {
        let at = self.fresh();
        let memory = self.press.kinds.sized(&of);
        self.room += &format!("  {at} = alloca {memory}\n");
        Place { of, at }
    }

    fn variable(&mut self, name: &str, of: Ty) -> Place {
        let place = self.space(of);
        self.scopes.last_mut().expect("a function has lines").insert(name.into(), place.clone());
        self.show(name, &place);
        place
    }

    /// Notes from which line of the source the next lines come.
    fn comes_from(&mut self, place: Option<Source>) {
        let (Some(debug), Some((origin, function)), Some(place)) = (&mut self.press.debug, self.origin, place) else { return };
        if place.file == origin.place.file {
            self.from = Some(debug.line(function, place));
        }
    }

    /// Tells a debugger where a variable is, if it has a name in the source. Gives whether
    /// that is where it always is.
    // @spec LLVM-031
    fn show(&mut self, name: &str, place: &Place) -> bool {
        let (Some(debug), Some((origin, function))) = (&mut self.press.debug, self.origin) else { return false };
        let Some(var) = name.strip_prefix('v').and_then(|var| var.parse::<usize>().ok()) else { return false };
        let Some(value) = origin.values.iter().find(|value| value.var == var) else { return false };
        let given = origin.values.iter().filter(|value| value.given).position(|value| value.var == var).map(|at| at + 1);
        let Some(shown) = debug.value(&mut self.press.kinds, function, origin.place, value, given) else { return false };
        let (line, debug_all) = (debug.line(function, origin.place), debug.shows.all);
        if matches!(place.of, Ty::At(_) | Ty::Whole(_)) {
            self.shown.insert(place.at.clone());
            if given.is_none() {
                if let Some(nothing) = self.nothing(&place.of, NOT_YET) {
                    self.room += &format!("  store {nothing}, ptr {}\n", place.at);
                }
            }
        }
        for (note, way) in shown {
            let way = if way.is_empty() { way } else { format!("DW_OP_deref, {way}") };
            self.press.declared.entry("llvm.dbg.declare".into()).or_insert_with(|| "declare void @llvm.dbg.declare(metadata, metadata, metadata)\n".into());
            let from = self.from.replace(line);
            self.put(format!("call void @llvm.dbg.declare(metadata ptr {}, metadata !{note}, metadata !DIExpression({way}))", place.at));
            self.from = from;
        }
        debug_all
    }

    /// What a variable holds, with its type in LLVM's form, for a debugger to see that it has no
    /// value. An option that is neither there nor not is as good as none.
    fn nothing(&mut self, of: &Ty, says: &str) -> Option<String> {
        match of {
            Ty::At(of) if **of == Ty::whole("text") => {
                let head = self.press.kinds.memory(&Ty::whole("head"));
                let size = says.len();
                Some(format!("ptr {}", self.press.row(&format!("{{ {head}, i64, i64, [{size} x i8] }}"), &format!("{{ {head} zeroinitializer, i64 {size}, i64 {size}, [{size} x i8] c\"{}\" }}", quoted(says.as_bytes())))))
            }
            Ty::At(_) => Some("ptr null".into()),
            Ty::Whole(name) if name.starts_with("T_Option_") => Some("i8 2".into()),
            _ => None,
        }
    }

    fn load(&mut self, place: &Place) -> Value {
        // A row is used by the address of its first.
        if let Ty::Row(of, _) = &place.of {
            return Value::new(Ty::At(of.clone()), place.at.clone());
        }
        let memory = self.press.kinds.memory(&place.of);
        let value = self.make(place.of.clone(), format!("load {memory}, ptr {}", place.at));
        self.from_memory(value)
    }

    fn from_memory(&mut self, value: Value) -> Value {
        if value.of == Ty::Bool { self.make(Ty::Bool, format!("trunc i8 {} to i1", value.text)) } else { value }
    }

    /// A value as it stands in memory.
    fn for_memory(&mut self, value: Value) -> Value {
        match (&value.of, value.text.as_str()) {
            (Ty::Bool, "true") => Value::new(Ty::Bool, "1"),
            (Ty::Bool, "false") => Value::new(Ty::Bool, "0"),
            (Ty::Bool, _) => self.make(Ty::Bool, format!("zext i1 {} to i8", value.text)),
            _ => value,
        }
    }

    fn store(&mut self, place: &Place, value: Value) {
        let value = self.convert(value, &place.of);
        let value = self.for_memory(value);
        let memory = self.press.kinds.memory(&place.of);
        self.put(format!("store {memory} {}, ptr {}", value.text, place.at));
    }

    fn part(&mut self, whole: &str, at: &str, part: &str) -> Place {
        let (index, of) = self.part_of(whole, part);
        let memory = self.press.kinds.memory(&Ty::whole(whole));
        let made = self.make(Ty::any(), format!("getelementptr inbounds {memory}, ptr {at}, i32 0, i32 {index}"));
        Place { of, at: made.text }
    }

    fn part_of(&mut self, whole: &str, part: &str) -> (usize, Ty) {
        let parts = self.parts(whole);
        let index = parts.iter().position(|(name, _)| name == part).unwrap_or_else(|| panic!("{whole} has no {part}, in {}", self.name));
        (index, parts[index].1.clone())
    }

    fn parts(&mut self, whole: &str) -> Parts {
        self.press.kinds.parts(whole).unwrap_or_else(|| panic!("nothing says what {whole} looks like, in {}", self.name))
    }

    fn items(&mut self, of: &Ty, at: &str, number: Value) -> Place {
        let number = if let Ty::Int(64, _) = number.of { number } else { self.convert(number, &Ty::INT) };
        let memory = self.press.kinds.sized(of);
        let made = self.make(Ty::any(), format!("getelementptr inbounds {memory}, ptr {at}, i64 {}", number.text));
        Place { of: of.clone(), at: made.text }
    }

    fn there(&mut self, on: &Code) -> Place {
        let on = self.value(on);
        match on.of {
            Ty::At(of) => Place { of: *of, at: on.text },
            // A row that stands nowhere yet is put somewhere, and leads to its first.
            Ty::Row(ref of, _) => {
                let first = Ty::clone(of);
                let place = self.space(on.of.clone());
                self.store(&place, on);
                Place { of: first, at: place.at }
            }
            of => panic!("{of:?} leads nowhere, in {}", self.name),
        }
    }

    /// Where something stands. What stands nowhere is put somewhere first.
    fn place(&mut self, code: &Code) -> Place {
        match code {
            Code::Var(var) => self.named(&format!("v{var}")),
            Code::Name(name) => self.named(name),
            Code::Part(on, part) => {
                let place = self.place(on);
                match &place.of {
                    Ty::Whole(whole) => self.part(whole, &place.at, part),
                    of => panic!("{of:?} has no part {part}, in {}", self.name),
                }
            }
            Code::Through(on, part) => {
                let place = self.there(on);
                match &place.of {
                    Ty::Whole(whole) => self.part(whole, &place.at, part),
                    of => panic!("{of:?} has no part {part}, in {}", self.name),
                }
            }
            Code::Item(on, number) => {
                let place = self.there(on);
                let number = self.value(number);
                self.items(&place.of, &place.at, number)
            }
            Code::There(on) => self.there(on),
            other => {
                let value = self.value(other);
                let place = self.space(value.of.clone());
                self.store(&place, value);
                place
            }
        }
    }

    fn local(&self, name: &str) -> Option<Place> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name)).cloned()
    }

    /// Where something with a name stands: a variable, or something of the program or its runtime.
    fn named(&mut self, name: &str) -> Place {
        if let Some(place) = self.local(name) {
            return place;
        }
        let at = format!("@{name}");
        if let Some(item) = self.press.item(name) {
            let of = match &*item {
                Item::Function(_) => Ty::Void,
                Item::Outside { .. } => return Place { of: Ty::Void, at: format!("@\"{name}\"") },
                Item::Whole { .. } => panic!("{name} is a type, in {}", self.name),
                Item::Text(_) => Ty::whole("text"),
                Item::Cell(of) | Item::Const { of, .. } => self.press.kinds.of(of),
                Item::Marks(count) => Ty::Row(Ty::Int(8, false).into(), *count),
                Item::Closure(_) => Ty::whole("closure"),
                Item::ErrorKind { .. } => Ty::whole("error_kind"),
                Item::Error { whole, .. } => Ty::whole(whole.as_str()),
                Item::Fixed(of, _) => Ty::whole(*of),
                Item::Known(of, _) => self.press.kinds.of(of),
                Item::Rows(of, rows) => Ty::Row(Ty::whole(*of).into(), rows.len()),
                // Its address is all that is used.
                Item::Standing(_) => Ty::Void,
                Item::Bytes(bytes) => Ty::Row(Ty::Int(8, false).into(), bytes.len()),
                Item::Flag(_) => Ty::Bool,
            };
            return Place { of, at };
        }
        if let Some(of) = self.press.kinds.of_case_alone(name) {
            return Place { of, at };
        }
        if self.press.kinds.heads.function(name).is_some() {
            self.press.name_function(name);
            return Place { of: Ty::Void, at };
        }
        let Some(variable) = self.press.kinds.variable(name) else { panic!("nothing has the name {name}, in {}", self.name) };
        // Only the address of one that is not known in full is ever used.
        let of = &variable.of;
        let memory = if let Ty::Whole(whole) = of { if self.press.kinds.parts(whole).is_some() { self.press.kinds.memory(of) } else { "i8".into() } } else { self.press.kinds.memory(of) };
        self.press.declared.entry(name.into()).or_insert_with(|| format!("@{name} = external hidden {}global {memory}\n", if variable.each_thread { "thread_local " } else { "" }));
        Place { of: variable.of, at }
    }

    // ---- Values ----

    fn convert(&mut self, value: Value, to: &Ty) -> Value {
        if value.of == *to {
            return value;
        }
        let as_it = |value: Value| Value::new(to.clone(), value.text);
        if let Some(number) = value.number().filter(|_| !matches!(value.of, Ty::At(_))) {
            // What is known already is turned here.
            match to {
                Ty::Bool => return Value::new(Ty::Bool, (number != 0).to_string()),
                Ty::Int(128, _) => return as_it(value),
                Ty::Int(bits, _) => {
                    let above = 1i128 << bits;
                    let number = number.rem_euclid(above);
                    return Value::new(to.clone(), if number >= above / 2 { number - above } else { number }.to_string());
                }
                Ty::Double | Ty::Single => return Value::new(to.clone(), floating(if *to == Ty::Single { (number as f32).into() } else { number as f64 })),
                Ty::At(_) if number == 0 => return Value::new(to.clone(), "null"),
                _ => {}
            }
        }
        if let (Ty::Row(..), Ty::At(_)) = (&value.of, to) {
            let place = self.space(value.of.clone());
            self.store(&place, value);
            return Value::new(to.clone(), place.at);
        }
        let text = value.text.clone();
        match (&value.of, to) {
            (Ty::At(_), Ty::At(_)) => as_it(value),
            (Ty::Bool, Ty::Int(bits, _)) => match text.as_str() {
                "true" => Value::new(to.clone(), "1"),
                "false" => Value::new(to.clone(), "0"),
                _ => self.make(to.clone(), format!("zext i1 {text} to i{bits}")),
            },
            (Ty::Int(from, signed), Ty::Int(bits, _)) => {
                let how = match from.cmp(bits) {
                    std::cmp::Ordering::Equal => return as_it(value),
                    std::cmp::Ordering::Greater => "trunc",
                    std::cmp::Ordering::Less if *signed => "sext",
                    std::cmp::Ordering::Less => "zext",
                };
                self.make(to.clone(), format!("{how} i{from} {text} to i{bits}"))
            }
            (Ty::Int(bits, _), Ty::Bool) => self.make(Ty::Bool, format!("icmp ne i{bits} {text}, 0")),
            (Ty::At(_), Ty::Bool) => self.make(Ty::Bool, format!("icmp ne ptr {text}, null")),
            (Ty::Double, Ty::Bool) => self.make(Ty::Bool, format!("fcmp une double {text}, 0.0")),
            (Ty::At(_), Ty::Int(bits, _)) => self.make(to.clone(), format!("ptrtoint ptr {text} to i{bits}")),
            (Ty::Int(bits, _), Ty::At(_)) => self.make(to.clone(), format!("inttoptr i{bits} {text} to ptr")),
            (Ty::Int(bits, signed), Ty::Double | Ty::Single) => {
                let of = self.press.kinds.memory(to);
                self.make(to.clone(), format!("{} i{bits} {text} to {of}", if *signed { "sitofp" } else { "uitofp" }))
            }
            (Ty::Double | Ty::Single, Ty::Int(bits, signed)) => {
                let of = self.press.kinds.memory(&value.of);
                self.make(to.clone(), format!("{} {of} {text} to i{bits}", if *signed { "fptosi" } else { "fptoui" }))
            }
            (Ty::Double, Ty::Single) => self.make(Ty::Single, format!("fptrunc double {text} to float")),
            (Ty::Single, Ty::Double) => self.make(Ty::Double, format!("fpext float {text} to double")),
            (from, to) => panic!("a value of {from:?} is not one of {to:?}, in {}", self.name),
        }
    }

    fn test(&mut self, code: &Code) -> Value {
        let value = self.value(code);
        self.convert(value, &Ty::Bool)
    }

    /// The type in which C would work with two numbers.
    fn both(a: &Ty, b: &Ty) -> Ty {
        let of = |of: &Ty| match of {
            Ty::Bool | Ty::Int(8 | 16, _) => Ty::SMALL,
            of => of.clone(),
        };
        match (of(a), of(b)) {
            (Ty::Double, _) | (_, Ty::Double) => Ty::Double,
            (Ty::Single, _) | (_, Ty::Single) => Ty::Single,
            (Ty::Int(a, a_signed), Ty::Int(b, b_signed)) => match a.cmp(&b) {
                std::cmp::Ordering::Equal => Ty::Int(a, a_signed && b_signed),
                std::cmp::Ordering::Greater => Ty::Int(a, a_signed),
                std::cmp::Ordering::Less => Ty::Int(b, b_signed),
            },
            (Ty::At(a), _) => Ty::At(a),
            (_, Ty::At(b)) => Ty::At(b),
            (a, _) => a,
        }
    }

    fn sum(&mut self, by: By, a: &Code, b: &Code) -> Value {
        if matches!(by, By::And | By::Or) {
            // The second is looked at only if the first does not settle it.
            let first = self.test(a);
            let (from, more, end) = (self.now, self.block(), self.block());
            if by == By::And { self.branch(&first, more, end) } else { self.branch(&first, end, more) }
            self.now = more;
            let second = self.test(b);
            let last = self.now;
            self.go(end);
            self.now = end;
            return self.make(Ty::Bool, format!("phi i1 [ {}, %b{from} ], [ {}, %b{last} ]", by == By::Or, second.text));
        }
        let (a, b) = (self.value(a), self.value(b));
        if let (By::Add, Ty::At(of), Ty::Int(..)) = (by, &a.of, &b.of) {
            let place = self.items(of, &a.text, b.clone());
            return Value::new(a.of, place.at);
        }
        let of = if matches!(by, By::Left | By::Right) { Self::both(&a.of, &Ty::SMALL) } else { Self::both(&a.of, &b.of) };
        let (a, b) = (self.convert(a, &of), self.convert(b, &of));
        let memory = self.press.kinds.memory(&of);
        let (is_float, signed) = (matches!(of, Ty::Double | Ty::Single), matches!(of, Ty::Int(_, true)));
        let compares = match by {
            By::Same => Some(("eq", "oeq")),
            By::Differs => Some(("ne", "une")),
            By::Less => Some((if signed { "slt" } else { "ult" }, "olt")),
            By::AtMost => Some((if signed { "sle" } else { "ule" }, "ole")),
            By::More => Some((if signed { "sgt" } else { "ugt" }, "ogt")),
            By::AtLeast => Some((if signed { "sge" } else { "uge" }, "oge")),
            _ => None,
        };
        if let Some((whole, float)) = compares {
            let how = if is_float { format!("fcmp {float}") } else { format!("icmp {whole}") };
            return self.make(Ty::Bool, format!("{how} {memory} {}, {}", a.text, b.text));
        }
        let how = match (by, is_float) {
            (By::Add, true) => "fadd",
            (By::Subtract, true) => "fsub",
            (By::Multiply, true) => "fmul",
            (By::Divide, true) => "fdiv",
            (By::Add, _) => "add",
            (By::Subtract, _) => "sub",
            (By::Multiply, _) => "mul",
            (By::Divide, _) => if signed { "sdiv" } else { "udiv" },
            (By::Mix, _) => "xor",
            (By::Left, _) => "shl",
            _ => if signed { "ashr" } else { "lshr" },
        };
        self.make(of, format!("{how} {memory} {}, {}", a.text, b.text))
    }

    fn choice(&mut self, test: &Code, yes: &Code, no: &Code) -> Value {
        let test = self.test(test);
        let (then, other, end) = (self.block(), self.block(), self.block());
        self.branch(&test, then, other);
        self.now = then;
        let first = self.value(yes);
        let first_end = self.now;
        self.now = other;
        let second = self.value(no);
        let second_end = self.now;
        let of = if first.of == second.of { first.of.clone() } else { Self::both(&first.of, &second.of) };
        if of == Ty::Void {
            self.go(end);
            self.now = first_end;
            self.go(end);
            self.now = end;
            return Value::new(Ty::Void, "");
        }
        let second = self.convert(second, &of);
        self.go(end);
        self.now = first_end;
        let first = self.convert(first, &of);
        // Where one side never comes back, only the other has a value.
        self.go(end);
        self.now = end;
        let memory = self.press.kinds.value(&of);
        self.make(of, format!("phi {memory} [ {}, %b{first_end} ], [ {}, %b{second_end} ]", first.text, second.text))
    }

    fn value(&mut self, code: &Code) -> Value {
        match code {
            Code::Name(name) => {
                if self.local(name).is_none() {
                    if let Some(number) = self.press.kinds.heads.number(name) {
                        return Value::new(Ty::SMALL, number.to_string());
                    }
                }
                let place = self.named(name);
                // A function is known by its address.
                if place.of == Ty::Void { Value::new(Ty::any(), place.at) } else { self.load(&place) }
            }
            Code::Var(_) | Code::Through(..) | Code::Item(..) | Code::There(_) => {
                let place = self.place(code);
                self.load(&place)
            }
            Code::Part(on, part) => {
                if matches!(**on, Code::Name(_) | Code::Var(_) | Code::Part(..) | Code::Through(..) | Code::Item(..) | Code::There(_)) {
                    let place = self.place(code);
                    return self.load(&place);
                }
                let whole = self.value(on);
                let Ty::Whole(name) = &whole.of else { panic!("{:?} has no part {part}, in {}", whole.of, self.name) };
                let (at, of) = self.part_of(name, part);
                let memory = self.press.kinds.memory(&whole.of);
                let value = self.make(of, format!("extractvalue {memory} {}, {at}", whole.text));
                self.from_memory(value)
            }
            Code::Arg(_) | Code::To => unreachable!("a step was not filled in"),
            Code::Bool(it) => Value::new(Ty::Bool, it.to_string()),
            Code::Number(number, of) => {
                let of = match of {
                    Some(of) => self.press.kinds.of(of),
                    None if i32::try_from(*number).is_ok() => Ty::SMALL,
                    None if i64::try_from(*number).is_ok() => Ty::INT,
                    None => Ty::Int(64, false),
                };
                self.convert(Value::new(Ty::Int(128, true), number.to_string()), &of)
            }
            Code::Float { single, .. } => Value::new(if *single { Ty::Single } else { Ty::Double }, self.press.number(code)),
            Code::Decimal { .. } => {
                self.press.kinds.memory(&Ty::whole("decimal"));
                Value::new(Ty::whole("decimal"), self.press.number(code))
            }
            Code::Letters(text) => Value::new(Ty::BYTE.at(), self.press.letters(text)),
            Code::Site(at) => {
                let site = self.press.site(*at);
                Value::new(Ty::whole("site").at(), site)
            }
            Code::None => Value::new(Ty::any(), "null"),
            Code::Empty(of) => {
                let of = self.press.kinds.of(of);
                self.empty(of)
            }
            Code::Made(of, parts) => {
                let of = self.press.kinds.of(of);
                self.made(of, parts)
            }
            Code::Place(on) => {
                let place = self.place(on);
                Value::new(place.of.at(), place.at)
            }
            Code::As(of, on) => {
                let value = self.value(on);
                let of = self.press.kinds.of(of);
                self.convert(value, &of)
            }
            Code::Call(name, given) => self.call(name, given),
            Code::CallAt { at, gives, takes, given } => {
                let at = self.value(at);
                let gives = gives.as_ref().map_or(Ty::Void, |of| self.press.kinds.of(of));
                let takes: Vec<Ty> = takes.iter().map(|of| self.press.kinds.of(of)).collect();
                let given = given.iter().zip(&takes).map(|(given, of)| self.given(given, of)).collect();
                self.called(&at.text, gives, given)
            }
            Code::Sum(by, a, b) => self.sum(*by, a, b),
            Code::Not(on) => {
                let on = self.test(on);
                self.make(Ty::Bool, format!("xor i1 {}, true", on.text))
            }
            Code::Minus(on) => {
                let on = self.value(on);
                if let Some(number) = on.number() {
                    return self.convert(Value::new(Ty::Int(128, true), (-number).to_string()), &on.of);
                }
                let of = Self::both(&on.of, &Ty::SMALL);
                let on = self.convert(on, &of);
                let memory = self.press.kinds.memory(&of);
                self.make(of.clone(), if matches!(of, Ty::Int(..)) { format!("sub {memory} 0, {}", on.text) } else { format!("fneg {memory} {}", on.text) })
            }
            Code::Choice(test, yes, no) => self.choice(test, yes, no),
            Code::Next(on) => {
                let place = self.place(on);
                let before = self.load(&place);
                let after = if let Ty::At(of) = &before.of {
                    let of = of.clone();
                    let next = self.items(&of, &before.text, Value::new(Ty::INT, "1"));
                    Value::new(before.of.clone(), next.at)
                } else {
                    let memory = self.press.kinds.memory(&before.of);
                    self.make(before.of.clone(), format!("add {memory} {}, 1", before.text))
                };
                self.store(&place, after);
                before
            }
            Code::Into(place, value) => {
                let value = self.value(value);
                let place = self.place(place);
                let value = self.convert(value, &place.of);
                self.store(&place, value.clone());
                value
            }
            Code::Size(of) => Value::new(Ty::Int(64, false), self.press.size(of)),
            Code::Before(whole, part) => Value::new(Ty::Int(64, false), self.press.before(whole, part)),
            Code::Shared(place) => {
                let place = self.place(place);
                let memory = self.press.kinds.memory(&place.of);
                let size = match &place.of {
                    Ty::Int(bits, _) => bits / 8,
                    Ty::Bool => 1,
                    _ => 8,
                };
                let value = self.make(place.of.clone(), format!("load atomic {memory}, ptr {} acquire, align {size}", place.at));
                self.from_memory(value)
            }
        }
    }

    fn empty(&mut self, of: Ty) -> Value {
        let text = match &of {
            Ty::Whole(_) | Ty::Row(..) => "zeroinitializer",
            Ty::At(_) => "null",
            Ty::Bool => "false",
            Ty::Double | Ty::Single => "0.0",
            _ => "0",
        };
        Value::new(of, text)
    }

    /// A value from its parts in order. What is not given is empty.
    fn made(&mut self, of: Ty, given: &[Code]) -> Value {
        let (parts, places) = match &of {
            Ty::Whole(name) => self.press.kinds.places(name).unwrap_or_else(|| panic!("nothing says what {name} looks like, in {}", self.name)),
            Ty::Row(of, count) => (vec![(**of).clone(); *count], (0..*count).collect()),
            of => {
                let value = self.value(&given[0]);
                return self.convert(value, of);
            }
        };
        assert!(given.len() <= places.len(), "{of:?} has {} parts, not {}, in {}", places.len(), given.len(), self.name);
        let memory = self.press.kinds.memory(&of);
        let mut whole = if given.len() < parts.len() || parts.is_empty() { "zeroinitializer" } else { "poison" }.to_string();
        for (at, given) in places.into_iter().zip(given) {
            let part = &parts[at];
            let value = self.given(given, part);
            let value = self.for_memory(value);
            let part = self.press.kinds.memory(part);
            whole = self.make(of.clone(), format!("insertvalue {memory} {whole}, {part} {}, {at}", value.text)).text;
        }
        Value::new(of, whole)
    }

    /// What a function or a part is given.
    fn given(&mut self, code: &Code, of: &Ty) -> Value {
        let value = self.value(code);
        self.convert(value, of)
    }

    /// Puts a new value in a place part by part, so that a large one never stands anywhere else.
    fn fill(&mut self, place: &Place, code: &Code) {
        let Code::Made(_, given) = code else {
            let value = self.value(code);
            return self.store(place, value);
        };
        let Ty::Row(of, count) = &place.of else {
            let value = self.value(code);
            return self.store(place, value);
        };
        if given.len() < *count {
            let empty = self.empty(place.of.clone());
            self.store(place, empty);
        }
        for (at, given) in given.iter().enumerate() {
            let item = self.items(of, &place.at, Value::new(Ty::INT, at.to_string()));
            self.fill(&item, given);
        }
    }

    // ---- Calls ----

    fn called(&mut self, at: &str, gives: Ty, given: Vec<Value>) -> Value {
        let given: Vec<String> = given
            .into_iter()
            .map(|value| {
                let small = is_small(&value.of).map_or(String::new(), |small| format!(" {small}"));
                format!("{}{small} {}", self.press.kinds.value(&value.of), value.text)
            })
            .collect();
        let small = is_small(&gives).map_or(String::new(), |small| format!("{small} "));
        let line = format!("call {small}{} {at}({}) nounwind", self.press.kinds.value(&gives), given.join(", "));
        if gives == Ty::Void {
            self.put(line);
            return Value::new(Ty::Void, "");
        }
        self.make(gives, line)
    }

    fn call(&mut self, name: &str, given: &[Code]) -> Value {
        if let Some(Item::Function(function)) = self.press.item(name).as_deref() {
            let (gives, takes) = self.press.signature(function);
            assert_eq!(takes.len(), given.len(), "{name} takes something else, in {}", self.name);
            let given = given.iter().zip(&takes).map(|(given, of)| self.given(given, of)).collect();
            let value = self.called(&format!("@{name}"), gives, given);
            // Inside a function that nobody wrote, LLVM would forget the lines of one that
            // somebody did.
            if self.press.debug.is_some() && self.origin.is_none() && function.origin.is_some() {
                self.blocks[self.now].lines.pop();
                self.blocks[self.now].lines += " noinline\n";
            }
            return value;
        }
        let Some(head) = self.press.kinds.heads.function(name).cloned() else { panic!("the runtime has no function {name}, which {} calls", self.name) };
        // @spec LLVM-014
        assert_eq!(head.takes.len(), given.len(), "the runtime's {name} takes something else, in {}", self.name);
        let gives = self.press.kinds.known(head.gives);
        let takes: Vec<Ty> = head.takes.into_iter().map(|of| self.press.kinds.known(of)).collect();
        let mut given: Vec<Value> = given.iter().zip(&takes).map(|(given, of)| self.given(given, of)).collect();
        if takes.iter().chain([&gives]).all(crosses) && !OF_C.contains(&name) {
            self.press.declare(name, &gives, &takes, head.never_returns);
            let value = self.called(&format!("@{name}"), gives, given);
            if head.never_returns {
                self.end("unreachable".into());
                self.now = self.block();
            }
            return value;
        }
        // What is larger than a number goes by its address.
        self.press.by_address.insert(name.into());
        let into = (!crosses(&gives)).then(|| self.space(gives.clone()));
        for value in given.iter_mut().filter(|value| !crosses(&value.of)) {
            let place = self.space(value.of.clone());
            self.store(&place, value.clone());
            *value = Value::new(place.of.at(), place.at);
        }
        let given: Vec<Value> = into.iter().map(|place| Value::new(place.of.clone().at(), place.at.clone())).chain(given).collect();
        let takes: Vec<Ty> = given.iter().map(|value| value.of.clone()).collect();
        let name = format!("x_{name}");
        let result = if into.is_some() { Ty::Void } else { gives };
        self.press.declare(&name, &result, &takes, false);
        let value = self.called(&format!("@{name}"), result, given);
        match into {
            Some(place) => self.load(&place),
            None => value,
        }
    }

    // ---- Lines ----

    fn lines(&mut self, lines: &[Line]) {
        self.scopes.push(HashMap::new());
        lines.iter().for_each(|line| self.line(line));
        self.scopes.pop();
    }

    /// Lines in a block of their own, which then go on elsewhere.
    fn inside(&mut self, block: usize, lines: &[Line], then: usize) {
        self.now = block;
        self.lines(lines);
        self.go(then);
    }

    fn line(&mut self, line: &Line) {
        // What comes after the end of a block can only be reached by a mark.
        if self.blocks[self.now].ended && !matches!(line, Line::Mark(_)) {
            self.now = self.block();
        }
        match line {
            Line::Let { name, of, value } => {
                let of = self.press.kinds.of(of);
                let name = match name {
                    Code::Var(var) => format!("v{var}"),
                    Code::Name(name) => name.clone(),
                    other => panic!("{other:?} is no name"),
                };
                let place = self.space(of);
                if let Some(value) = value {
                    self.fill(&place, value);
                }
                if self.show(&name, &place) && value.is_none() {
                    // Before it has a value, a debugger shows that, or else that it is empty.
                    match self.nothing(&place.of, NOT_YET) {
                        Some(nothing) => self.put(format!("store {nothing}, ptr {}", place.at)),
                        None => {
                            let empty = self.empty(place.of.clone());
                            self.store(&place, empty);
                        }
                    }
                }
                self.scopes.last_mut().expect("a function has lines").insert(name, place);
            }
            Line::Table { name, rows } => {
                let count = rows.first().map_or(0, Vec::len);
                let all: Vec<String> = rows
                    .iter()
                    .map(|row| {
                        let row: Vec<String> = row.iter().map(|text| format!("ptr {}", self.press.letters(text.as_bytes()))).collect();
                        format!("[{count} x ptr] [{}]", row.join(", "))
                    })
                    .collect();
                let at = self.press.row(&format!("[{} x [{count} x ptr]]", rows.len()), &format!("[{}]", all.join(", ")));
                let of = Ty::Row(Ty::Row(Ty::BYTE.at().into(), count).into(), rows.len());
                self.scopes.last_mut().expect("a function has lines").insert(name.clone(), Place { of, at });
            }
            Line::Numbers { name, all } => {
                let numbers: Vec<String> = all.iter().map(|number| format!("i64 {number}")).collect();
                let at = self.press.row(&format!("[{} x i64]", all.len()), &format!("[{}]", numbers.join(", ")));
                self.scopes.last_mut().expect("a function has lines").insert(name.clone(), Place { of: Ty::Row(Ty::INT.into(), all.len()), at });
            }
            Line::Set(place, value) => {
                let value = self.value(value);
                let place = self.place(place);
                self.store(&place, value);
            }
            Line::Do(value) => {
                self.value(value);
            }
            Line::If(test, then, other) => {
                let test = self.test(test);
                let (yes, end) = (self.block(), self.block());
                let no = if other.is_empty() { end } else { self.block() };
                self.branch(&test, yes, no);
                self.inside(yes, then, end);
                if !other.is_empty() {
                    self.inside(no, other, end);
                }
                self.now = end;
            }
            Line::Switch { on, arms, other } => {
                let on = self.value(on);
                let on = self.convert(on, &Ty::SMALL);
                let end = self.block();
                let starts: Vec<usize> = arms.iter().map(|_| self.block()).collect();
                let last = if other.is_some() { self.block() } else { end };
                let cases: String = arms.iter().zip(&starts).map(|((at, _), start)| format!(" i32 {at}, label %b{start}")).collect();
                self.end(format!("switch i32 {}, label %b{last} [{cases} ]", on.text));
                for ((_, arm), start) in arms.iter().zip(starts) {
                    self.inside(start, arm, end);
                }
                if let Some(other) = other {
                    self.inside(last, other, end);
                }
                self.now = end;
            }
            Line::Count { name, from, during, body } => {
                self.scopes.push(HashMap::new());
                let from = self.value(from);
                let place = self.variable(name, Ty::INT);
                self.store(&place, from);
                self.round(during, body, Some(&place));
                self.scopes.pop();
            }
            Line::While(test, body) => self.round(test, body, None),
            Line::Again => {
                let turn = *self.turns.last().expect("this is in a loop");
                self.go(turn);
            }
            Line::Scope(body) => self.lines(body),
            Line::Mark(mark) => {
                let block = self.mark(mark);
                self.go(block);
                self.now = block;
            }
            Line::Go(mark) => {
                let block = self.mark(mark);
                self.go(block);
            }
            Line::Return(None) => self.end("ret void".into()),
            Line::Return(Some(value)) => {
                let gives = self.gives.clone();
                let value = self.given(value, &gives);
                if gives == Ty::Void {
                    return self.end("ret void".into());
                }
                let of = self.press.kinds.value(&gives);
                self.end(format!("ret {of} {}", value.text));
            }
            Line::Never => self.end("unreachable".into()),
            Line::Turn if self.press.purpose.tests || self.press.purpose.tasks => {
                self.call("one_turn", &[]);
            }
            Line::Turn => {}
            Line::From(place) => self.comes_from(Some(*place)),
            Line::Gone(var) => {
                let Some(place) = self.scopes.iter().rev().find_map(|scope| scope.get(&format!("v{var}"))).filter(|place| self.shown.contains(&place.at)).cloned() else { return };
                if let Some(nothing) = self.nothing(&place.of, GONE) {
                    self.put(format!("store {nothing}, ptr {}", place.at));
                }
            }
            Line::Seen(marks, at) if self.press.purpose.tests => self.put(format!("store i8 1, ptr getelementptr inbounds (i8, ptr @{marks}, i64 {at})")),
            Line::Seen(..) => {}
            Line::Chance { site, words } if self.press.purpose.tests && self.press.purpose.tasks => {
                self.call("chance", &[site.clone(), Code::Letters(words.clone().into_bytes())]);
            }
            Line::Chance { .. } => {}
            Line::Clear(place) => {
                let place = self.place(place);
                let size = self.press.size_of(&place.of);
                self.put(format!("call void @llvm.memset.p0.i64(ptr {}, i8 0, i64 {size}, i1 false)", place.at));
            }
            Line::Used(value) => {
                let value = self.value(value);
                let of = self.press.kinds.value(&value.of);
                self.put(format!("call void asm sideeffect \"\", \"r,~{{memory}}\"({of} {})", value.text));
            }
        }
    }

    /// A loop: a test before each turn, and a number that goes up after it.
    fn round(&mut self, test: &Code, body: &[Line], counts: Option<&Place>) {
        let (start, turn, end) = (self.block(), self.block(), self.block());
        let next = if counts.is_some() { self.block() } else { start };
        self.go(start);
        self.now = start;
        let test = self.test(test);
        self.branch(&test, turn, end);
        self.turns.push(next);
        self.inside(turn, body, next);
        self.turns.pop();
        if let Some(place) = counts {
            self.now = next;
            let now = self.load(place);
            let more = self.make(Ty::INT, format!("add i64 {}, 1", now.text));
            self.store(place, more);
            self.go(start);
        }
        self.now = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::ast::reader;
    use crate::compiler::ast::source::{File, Files};
    use crate::compiler::check::checker;
    use crate::compiler::steps::code::call;
    use crate::compiler::steps::shapes::Shapes;

    /// A function that calls the runtime's `twice`, which takes one number.
    fn calls_twice(given: Code) -> String {
        let files = Files(vec![File::new("library.lid".into(), crate::LIBRARY.into()), File::new("try.lid".into(), "goal Try \"Try.\"\nmodule Try for Try\n".into())]);
        let trees: Vec<_> = files.0.iter().enumerate().map(|(at, file)| reader::read(&file.text, at, at == 0).0).collect();
        let (checked, _) = checker::check(&files, &trees);
        let mut shapes = Shapes::new(&checked.world);
        let kinds = Kinds::new(&mut shapes, vec!["static int64_t twice(int64_t n) {\n".into()], 64);
        let purpose = Purpose { tests: false, tasks: false, wasm: false, own: String::new(), shows: None };
        Press::new(kinds, purpose, &[]).function("tries", &Function::new(None, vec![], vec![Line::Do(given)]))
    }

    // @spec LLVM-014
    #[test]
    fn a_call_that_fits_the_runtime_is_written() {
        assert!(calls_twice(call!("twice", 21)).contains("call i64 @twice(i64 21)"));
    }

    // @spec LLVM-014
    #[test]
    #[should_panic(expected = "the runtime's twice takes something else, in tries")]
    fn a_call_that_does_not_fit_the_runtime_is_refused() {
        calls_twice(call!("twice", 21, 2));
    }
}
