//! What a program is made of, by name: its own parts, which are steps, and those of its
//! runtime, which is C and so has to know the types of the program in C.

use crate::compiler::steps::names;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use crate::compiler::steps::code;
use crate::compiler::steps::shapes::{Layout, Shapes};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

const LIBRARY: [&str; 34] = [
    include_str!("../../library/native/core/letters.c"),
    include_str!("../../library/native/core/library.c"),
    include_str!("../../library/native/core/lists.c"),
    include_str!("../../library/native/core/curves.c"),
    include_str!("../../library/native/core/values.c"),
    include_str!("../../library/native/core/time.c"),
    include_str!("../../library/native/core/json.c"),
    include_str!("../../library/native/outside/access.c"),
    include_str!("../../library/native/outside/files.c"),
    include_str!("../../library/native/outside/open.c"),
    include_str!("../../library/native/outside/outside.c"),
    include_str!("../../library/native/languages/far.c"),
    include_str!("../../library/native/screens/browser.c"),
    include_str!("../../library/native/languages/clang.c"),
    include_str!("../../library/native/languages/crossing.c"),
    include_str!("../../library/native/outside/network.c"),
    include_str!("../../library/native/outside/serve.c"),
    include_str!("../../library/native/screens/app.c"),
    include_str!("../../library/native/outside/agents.c"),
    include_str!("../../library/native/screens/screen.c"),
    include_str!("../../library/native/testing/tests.c"),
    include_str!("../../library/native/testing/any.c"),
    include_str!("../../library/native/core/bake.c"),
    include_str!("../../library/native/tasks/tasks.c"),
    include_str!("../../library/native/tasks/crew.c"),
    include_str!("../../library/native/testing/orders.c"),
    include_str!("../../library/native/screens/page.c"),
    include_str!("../../library/native/screens/window.c"),
    include_str!("../../library/native/screens/cells.c"),
    include_str!("../../library/native/screens/native.c"),
    include_str!("../../library/native/screens/native_gtk.c"),
    include_str!("../../library/native/screens/terminal.c"),
    include_str!("../../library/native/outside/program.c"),
    include_str!("../../library/native/testing/mocks.c"),
];

/// Something with a name of its own. What is made of steps has nothing in C.
#[derive(Default)]
pub struct Item {
    /// Whether it is made of steps.
    pub steps: bool,
    /// The names that it uses, in order.
    pub names: Vec<String>,
    /// What everything may use before it is written in full: a type's name.
    pub early: String,
    /// A type written in full, which may need others before it.
    pub shape: String,
    /// The first line of a function.
    pub head: String,
    /// What stands outside any function, such as a table.
    pub data: String,
    pub body: String,
    /// The one value of each case that holds nothing.
    pub single: Vec<String>,
    /// What tells it from another, once that was asked.
    pub print: Option<String>,
}

impl Item {
    pub fn text(&self) -> String {
        [&self.early, &self.shape, &self.head, &self.data, &self.body].map(String::as_str).concat()
    }

    fn of_steps(item: &code::Item) -> Item {
        Item { steps: true, names: names::of_item(item), ..Item::default() }
    }

    /// Notes the names in its C.
    fn named(mut self) -> Item {
        let text = self.text();
        let mut seen = HashSet::new();
        self.names = words(&text).filter(|word| seen.insert(*word)).map(String::from).collect();
        self
    }
}

/// Whether the C is for Windows, which only a trial on another system asks for by name.
// @spec SYS-011
fn for_windows() -> bool {
    cfg!(windows) || std::env::var_os("LIDRA_FOR").is_some_and(|system| system == "windows")
}

/// What a program on Windows has in place of the usual.
const ON_WINDOWS: [&str; 3] = [include_str!("../../library/native/core/on_windows.c"), include_str!("../../library/native/screens/window_windows.c"), include_str!("../../library/native/screens/native_windows.c")];

/// The parts of a file of the runtime, each with its name.
fn sections(text: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    text.split("//// ").skip(1).filter_map(|section| section.split_once('\n'))
}

/// Everything that a program has, by name.
pub struct Written {
    sections: HashMap<&'static str, &'static str>,
    pub items: HashMap<String, Item>,
    /// The names that stand for nothing, while no more than this many are known.
    unknown: (usize, HashSet<String>),
}

impl Written {
    pub fn new() -> Written {
        let sections = LIBRARY.iter().flat_map(|text| sections(text)).collect();
        let mut written = Written { sections, items: HashMap::new(), unknown: Default::default() };
        written.for_here();
        written
    }

    /// Takes what this system has in place of the usual.
    pub fn for_here(&mut self) {
        if for_windows() {
            ON_WINDOWS.iter().for_each(|text| self.has(text));
        }
    }

    /// Takes the usual again in place of this system's own, for a program as WebAssembly.
    // @spec WASM-001
    pub fn for_wasm(&mut self) {
        if for_windows() {
            for (name, _) in ON_WINDOWS.iter().flat_map(|text| sections(text)) {
                self.sections.remove(name);
                self.forget(name);
            }
            LIBRARY.iter().for_each(|text| self.has(text));
        }
    }

    /// Takes the same runtime as another program.
    pub fn takes_after(&mut self, other: &Written) {
        self.sections = other.sections.clone();
        self.items.clear();
        self.unknown.1.clear();
    }

    /// The names of what the runtime has, apart from what each type has its own way of, as
    /// they stand in its files.
    pub fn names(&self) -> Vec<&'static str> {
        let usual: HashMap<&str, usize> = LIBRARY.iter().flat_map(|text| sections(text)).enumerate().map(|(at, (name, _))| (name, at)).collect();
        let mut names: Vec<_> = self.sections.keys().filter(|name| !name.starts_with("shape_of_")).copied().collect();
        names.sort_by_key(|name| (usual.get(name).copied().unwrap_or(usize::MAX), *name));
        names
    }

    /// The runtime's C, apart from what every program has.
    pub fn runtime(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.sections.values().copied()
    }

    /// Takes what an app on Android has in place of a computer's own.
    // @spec PHONE-002
    pub fn for_android(&mut self) {
        self.has(include_str!("../../library/native/screens/android.c"));
    }

    /// Takes what a program has in place of the usual, such as one in a web page.
    pub fn has(&mut self, runtime: &'static str) {
        for (name, code) in sections(runtime) {
            self.sections.insert(name, code);
            self.forget(name);
        }
    }

    /// Has a part made anew when it is next needed.
    fn forget(&mut self, name: &str) {
        self.unknown.1.clear();
        self.items.remove(name);
        self.items.remove(&name.replacen("shape_of_", "T_", 1));
    }

    /// Makes what has these names, and everything that needs in turn.
    /// Gives their names, each after the ones it needs where it can be.
    pub fn reach<'n>(&mut self, shapes: &mut Shapes, names: impl IntoIterator<Item = &'n str>) -> Vec<String> {
        for name in std::mem::take(&mut shapes.items.changed) {
            self.items.remove(&name);
            self.unknown.1.remove(&name);
        }
        if self.unknown.0 != shapes.known() {
            self.unknown = (shapes.known(), HashSet::new());
        }
        let (mut seen, mut order) = (HashSet::new(), Vec::new());
        names.into_iter().for_each(|name| self.visit(shapes, name, &mut seen, &mut order));
        order
    }

    fn visit(&mut self, shapes: &mut Shapes, name: &str, seen: &mut HashSet<String>, order: &mut Vec<String>) {
        if self.unknown.1.contains(name) || !seen.insert(name.to_string()) {
            return;
        }
        // It is out of the way while what it needs is made.
        let Some((name, item)) = self.items.remove_entry(name).or_else(|| Some((name.to_string(), self.make(shapes, name)?))) else {
            self.unknown.1.insert(name.to_string());
            return;
        };
        item.names.iter().for_each(|name| self.visit(shapes, name, seen, order));
        order.push(name.clone());
        self.items.insert(name, item);
    }

    fn make(&mut self, shapes: &mut Shapes, word: &str) -> Option<Item> {
        if let Some(item) = shapes.items.get(word) {
            return Some(Item::of_steps(item));
        }
        if let Some(of) = word.strip_prefix("T_").and_then(|name| single(shapes, name)) {
            return Some(self.shape(shapes, &of).named());
        }
        if self.sections.contains_key(word) {
            return Some(self.section(shapes, word, &[]).named());
        }
        if !word.contains('_') {
            return None;
        }
        if let Some(item) = shapes.part(word) {
            return Some(Item::of_steps(&item));
        }
        for (at, _) in word.match_indices('_') {
            let (start, Some(types)) = (&word[..at], shapes.named.get(&word[at + 1..]).cloned()) else { continue };
            if self.sections.contains_key(start) {
                return Some(self.section(shapes, start, &types).named());
            }
        }
        None
    }

    /// A part of the runtime, with its types filled in.
    fn section(&self, shapes: &mut Shapes, name: &str, of: &[Type]) -> Item {
        let text = self.sections[name];
        let mut code = String::new();
        if of.is_empty() {
            code.push_str(text);
        } else {
            // What it gives back or works with may be new.
            for one in of {
                let option = shapes.world.option(one.clone());
                shapes.name(&option);
                let list = shapes.world.list(one.clone());
                shapes.name(&list);
            }
            let list = shapes.world.list(Type::INT);
            shapes.name(&list);
            let all = shapes.names(of);
            let each: Vec<String> = of.iter().map(|of| shapes.name(of)).collect();
            let mut rest = text;
            while let Some(at) = rest.find(is_letter) {
                code += &rest[..at];
                rest = &rest[at..];
                let word = &rest[..rest.find(|letter| !is_letter(letter)).unwrap_or(rest.len())];
                rest = &rest[word.len()..];
                match word.rsplit_once('_') {
                    Some((start, "T")) => code += &format!("{start}_{all}"),
                    Some((start, "K")) => code += &format!("{start}_{}", each[0]),
                    Some((start, "V")) => code += &format!("{start}_{}", each[1]),
                    _ => code += word,
                }
            }
            code += rest;
        }
        for of in [shapes.world.list(Type::Text), shapes.world.option(Type::INT), shapes.world.option(Type::DECIMAL), shapes.world.option(Type::Text), shapes.world.option(Type::Made(shapes.world.known.bytes, vec![])), shapes.world.option(Type::Num(Num::UInt8))] {
            shapes.name(&of);
        }
        // Everything before the function itself stands outside it.
        let start = code.match_indices("static ").map(|(at, _)| at).find(|at| {
            let line = code[*at..].lines().next().unwrap_or_default();
            (*at == 0 || code[..*at].ends_with('\n')) && line.contains(") {")
        });
        let Some(start) = start else {
            // A type of the runtime's own comes before every function that takes one.
            return if code.contains("typedef ") && !name.starts_with("shape_of_") { Item { shape: code, ..Item::default() } } else { Item { data: code, ..Item::default() } };
        };
        let head = code[start..].split_once(" {").map_or("", |(head, _)| head);
        Item { data: code[..start].to_string(), head: format!("{head};\n"), body: code[start..].to_string(), ..Item::default() }
    }

    // ---- Types ----

    fn shape(&self, shapes: &mut Shapes, of: &Type) -> Item {
        let name = shapes.name(of);
        let early = |text: &str| Item { early: format!("typedef {text} T_{name};\n"), ..Item::default() };
        let shape = |text: String| Item { shape: text, ..Item::default() };
        let pointer = format!("typedef struct {name} *T_{name};\n");
        match shapes.layout(of) {
            Layout::Lent(inner) => shape(format!("typedef T_{} *T_{name};\n", shapes.name(&inner))),
            // Windows hands back a struct with nothing in it through a hidden input, which a
            // function that gives nothing does not have. One of a single letter has none.
            Layout::Nothing if for_windows() => early("struct { char none; }"),
            Layout::Nothing => early("struct {}"),
            Layout::Bool => early("bool"),
            Layout::Number(num) => early(match num {
                Num::Int => "int64_t",
                Num::Int8 => "int8_t",
                Num::Int16 => "int16_t",
                Num::Int32 => "int32_t",
                Num::UInt8 => "uint8_t",
                Num::UInt16 => "uint16_t",
                Num::UInt32 => "uint32_t",
                Num::UInt64 => "uint64_t",
                Num::Decimal => "decimal",
                Num::Float => "double",
                Num::Float32 => "float",
            }),
            Layout::Text => early("text *"),
            Layout::Function => early("closure *"),
            Layout::Error => early("error *"),
            Layout::Range => early("struct { int64_t from, end; bool whole; }"),
            Layout::Native { name: own, inside } => {
                shapes.runtime_names(&own);
                let shape = self.section(shapes, &format!("shape_of_{own}"), &inside).data;
                Item { early: pointer, shape, ..Item::default() }
            }
            Layout::Option(inner) => shape(format!("typedef struct {{ bool has; T_{} value; }} T_{name};\n", shapes.name(&inner))),
            Layout::List(inner) => Item { early: pointer, shape: format!("struct {name} {{ head head; int64_t count, room; T_{} items[]; }};\n", shapes.name(&inner)), ..Item::default() },
            Layout::Map(key, value) => {
                let entry = format!("struct {} {{ uint64_t hash; bool live; T_{} key; T_{} value; }}", shapes.entry(&key, &value), shapes.name(&key), shapes.name(&value));
                Item { early: pointer, shape: format!("struct {name} {{ head head; int64_t count, used, room, slots, *index; {entry} *entries; }};\n"), ..Item::default() }
            }
            Layout::Record { plain: true, fields } => shape(format!("typedef struct {{{} }} T_{name};\n", in_row(shapes, &fields))),
            Layout::Record { fields, .. } => Item { early: pointer, shape: format!("struct {name} {{ head head;{} }};\n", in_row(shapes, &fields)), ..Item::default() },
            Layout::Tag => early("int"),
            Layout::Cases(cases) => {
                let mut shape = format!("struct {name} {{ head head; int tag; }};\n");
                let mut single = Vec::new();
                for (case, fields) in cases.iter().enumerate() {
                    let own = shapes.case(of, case);
                    if fields.is_empty() {
                        single.push(own);
                    } else {
                        let _ = writeln!(shape, "struct {own} {{ head head; int tag;{} }};", in_row(shapes, fields));
                    }
                }
                Item { early: pointer, shape, single, ..Item::default() }
            }
        }
    }
}

/// The one type that has this name, or what it is made from.
fn single(shapes: &Shapes, name: &str) -> Option<Type> {
    shapes.named.get(name).filter(|types| types.len() == 1).map(|types| shapes.plain(&types[0]))
}

/// The fields `f0`, `f1` and so on, as they stand in a struct.
fn in_row(shapes: &mut Shapes, fields: &[Field]) -> String {
    fields.iter().enumerate().fold(String::new(), |mut text, (at, field)| {
        let _ = write!(text, " T_{} f{at};", shapes.name(&field.of));
        text
    })
}

fn is_letter(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || letter == '_'
}

/// The names and words in some C, without those of its texts and comments.
pub fn words(code: &str) -> impl Iterator<Item = &str> {
    let mut rest = code;
    std::iter::from_fn(move || {
        while let Some(at) = rest.find(|letter: char| is_letter(letter) || letter == '"' || letter == '/' || letter == '\'') {
            rest = &rest[at..];
            if let Some(comment) = rest.strip_prefix("/*") {
                rest = comment.split_once("*/").map_or("", |(_, after)| after);
            } else if rest.starts_with(['"', '\'']) {
                rest = after_quotes(rest);
            } else if let Some(after) = rest.strip_prefix('/') {
                rest = after;
            } else {
                let (word, after) = rest.split_at(rest.find(|letter| !is_letter(letter)).unwrap_or(rest.len()));
                rest = after;
                if !word.starts_with(|first: char| first.is_ascii_digit()) {
                    return Some(word);
                }
            }
        }
        None
    })
}

/// What comes after the text that some C starts with.
fn after_quotes(code: &str) -> &str {
    let quote = code.as_bytes()[0];
    let mut letters = code.bytes().enumerate().skip(1);
    while let Some((at, letter)) = letters.next() {
        if letter == b'\\' {
            letters.next();
        } else if letter == quote {
            return &code[at + 1..];
        }
    }
    ""
}
