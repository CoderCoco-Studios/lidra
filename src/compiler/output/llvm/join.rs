//! Puts a program together from what is written in LLVM's form and the C of its runtime,
//! and lets each call the other.

use super::heads::{Ty, OF_C};
use super::debug::Debug;
use super::kinds::Kinds;
use super::print::{crosses, Press, Purpose};
use super::ready::Ready;
use crate::compiler::steps::code::{Function, Item, Of};
use crate::compiler::steps::lower::Site;
use crate::compiler::steps::shapes::Shapes;
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

/// A program in LLVM's form, and the C with which its runtime calls it and is called.
pub struct Joined {
    pub program: String,
    /// What the runtime's C has to know of the program before its own functions.
    pub before: String,
    /// What gives the program the runtime's functions whose values go by address.
    pub after: String,
    /// Whether the runtime does what this program needs of it. One built ahead does not where a
    /// test puts something else in place of what the runtime calls.
    pub fits: bool,
    /// The names of what it has in LLVM's form.
    pub has: Vec<String>,
}

/// What the runtime has already when a program is built with it.
#[derive(Clone, Copy)]
pub enum Built<'a> {
    /// The runtime is built with the program, and knows only what its C names of it.
    Now,
    /// This is the runtime that is built ahead, with all that comes from Lidra's own library.
    /// These names are for each program to fill in.
    Ahead(&'a HashSet<String>),
    /// It was built ahead, and has already what is under these names.
    Before(&'a Ready, &'a HashSet<&'a str>),
}

/// How many lines of LLVM's form a function of the runtime may have for LLVM to put it into
/// a program where it is called.
const SHORT: usize = 40;

/// Something of the program, as it is while the program is put together.
struct Part<'n> {
    name: &'n str,
    item: Option<Rc<Item>>,
    text: String,
}

/// Joins what the program has under these names, in LLVM's form, with its runtime, whose C
/// names others.
// @spec LLVM-020
pub fn join(shapes: &mut Shapes, runtime: Vec<String>, order: &[String], named: &BTreeSet<&str>, built: Built, sites: &[Site], purpose: Purpose) -> Joined {
    let mut press = Press::new(Kinds::new(shapes, runtime, if purpose.wasm { 32 } else { 64 }), purpose, sites);
    let own = press.purpose.own.clone();
    let used: HashSet<&str> = match &built {
        Built::Now => named.iter().copied().collect(),
        Built::Ahead(_) => order.iter().map(String::as_str).collect(),
        Built::Before(ready, _) => ready.open.iter().map(String::as_str).collect(),
    };
    let nothing = HashSet::new();
    let there = if let Built::Before(_, there) = &built { *there } else { &nothing };
    let mut parts = Vec::new();
    for name in order {
        let item = press.item(name);
        let text = match (item.as_deref(), name.strip_prefix("T_")) {
            // LLVM may still put a function where it is called, if it is to be made quick.
            (Some(item @ (Item::Function(_) | Item::Text(_) | Item::Cell(_) | Item::Const { .. } | Item::Closure(_) | Item::Known(..))), _) if there.contains(name.as_str()) && (press.purpose.soon() || !matches!(item, Item::Function(_))) => press.elsewhere(name, item),
            (Some(item), _) => press.write(name, item),
            (None, Some(of)) => press.cases_alone(of),
            _ => continue,
        };
        if !text.is_empty() || item.is_some() {
            parts.push(Part { name, item, text });
        }
    }
    let fits = !matches!(&built, Built::Before(ready, _) if named.iter().any(|name| ready.holds.contains_key(*name) && !there.contains(name) && order.iter().any(|one| one == name)));
    let (mut items, mut before) = (String::new(), String::new());
    for Part { name, item, text } in &parts {
        let hidden = used.contains(name);
        let left_out = matches!(&built, Built::Ahead(open) if open.contains(*name));
        let Some(item) = item else {
            items += &match built {
                _ if there.contains(name) => only_named(text),
                Built::Before(..) => text.replace(" hidden ", " internal "),
                _ => text.clone(),
            };
            continue;
        };
        if there.contains(name) {
            items += &if let Item::Function(_) = **item { taken(text) } else { only_named(text) };
            continue;
        }
        let wrapped = if let (Item::Function(function), true) = (&**item, hidden && !left_out) { by_address(&mut press, name, function) } else { String::new() };
        // Where the runtime is built ahead, each calls what the other has in LLVM's form.
        let is_seen = hidden && (wrapped.is_empty() || !matches!(built, Built::Now));
        if !left_out {
            items += &if is_seen { text.replacen(" internal ", " hidden ", 1) } else { text.clone() };
            items += &wrapped;
        } else {
            items += &if let Item::Function(_) = **item { declared(text) } else { only_named(text) };
        }
        if hidden && !matches!(built, Built::Before(..)) {
            before += &known(&mut press, name, item);
        }
    }
    let asked: Vec<String> = match built {
        Built::Ahead(_) => {
            let names: BTreeSet<&str> = named.iter().copied().chain(OF_C).collect();
            names.into_iter().filter(|name| OF_C.contains(name) || goes_by_address(&mut press, name)).map(String::from).collect()
        }
        _ => press.by_address.iter().cloned().collect(),
    };
    let after = asked.iter().map(|name| for_program(&mut press, name)).collect();
    let types: String = press.kinds.written.values().map(String::as_str).collect();
    let declared: String = press.declared.values().map(String::as_str).collect();
    let fixed: String = press.fixed.values().map(String::as_str).collect();
    let notes = press.debug.as_mut().map_or(String::new(), Debug::text);
    let program = [&types, &declared, "declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)\n", &fixed, &items, &notes].concat();
    let has = parts.iter().map(|part| part.name.to_string()).collect();
    Joined { program: owned(&program, &own, false), before, after, fits, has }
}

/// A function that is in the runtime. LLVM may still put a short one where it is called.
fn taken(text: &str) -> String {
    if text.starts_with("declare ") {
        return text.into();
    }
    if text.lines().count() <= SHORT {
        return text.replacen("define internal ", "define available_externally hidden ", 1);
    }
    declared(text)
}

/// A function that is elsewhere.
fn declared(text: &str) -> String {
    let head = text.lines().next().unwrap_or_default();
    format!("{}\n", head.strip_suffix(" {").unwrap_or(head).replacen("define internal ", "declare hidden ", 1))
}

/// The same values, which are in the runtime. LLVM needs no more of them than their names.
fn only_named(text: &str) -> String {
    text.lines().filter_map(|line| line.split_once(" = ")).map(|(name, _)| format!("{name} = external hidden global i8\n")).collect()
}

/// Whether this is a function of the runtime that takes or gives something larger than a number.
fn goes_by_address(press: &mut Press, name: &str) -> bool {
    let Some(head) = press.kinds.heads.function(name).cloned() else { return false };
    press.item(name).is_none() && head.takes.into_iter().chain([head.gives]).any(|of| !crosses(&press.kinds.known(of)))
}

/// Has a function of the program take and give its larger values by address, for the runtime.
fn by_address(press: &mut Press, name: &str, function: &Function) -> String {
    let (gives, takes) = press.signature(function);
    if takes.iter().chain([&gives]).all(crosses) {
        return String::new();
    }
    let into = !crosses(&gives);
    let given: Vec<Ty> = into.then(Ty::any).into_iter().chain(takes.iter().map(|of| if crosses(of) { of.clone() } else { Ty::any() })).collect();
    let head = press.head(if into { &Ty::Void } else { &gives }, &given, Some("in"), &format!("y_{name}"));
    let mut text = format!("define hidden {head} nounwind {{\n");
    let mut all = Vec::new();
    for (at, of) in takes.iter().enumerate() {
        let from = at + usize::from(into);
        let written = press.kinds.value(of);
        if crosses(of) {
            all.push(format!("{written} %in{from}"));
        } else {
            text += &format!("  %v{at} = load {written}, ptr %in{from}\n");
            all.push(format!("{written} %v{at}"));
        }
    }
    let of = press.kinds.value(&gives);
    let call = format!("call {of} @{name}({})", all.join(", "));
    text += &match (&gives, into) {
        (Ty::Void, _) => format!("  {call}\n  ret void\n"),
        (_, true) => format!("  %made = {call}\n  store {of} %made, ptr %in0\n  ret void\n"),
        _ => format!("  %made = {call}\n  ret {of} %made\n"),
    };
    text + "}\n"
}

/// What the runtime's C says of something that the program has.
fn known(press: &mut Press, name: &str, item: &Item) -> String {
    let own = press.purpose.own.clone();
    let there = |of: String| format!("extern {of} {name} __asm__(\"{own}{name}\");\n");
    match item {
        Item::Whole { .. } => String::new(),
        Item::Text(_) => there("text".into()),
        // How many there are is only known where they are.
        Item::Cell(Of::Row(of, _)) => format!("extern {} {name}[] __asm__(\"{own}{name}\");\n", c_name(of)),
        Item::Cell(of) | Item::Const { of, .. } => there(c_name(of)),
        Item::Marks(count) => format!("extern unsigned char {name}[{count}] __asm__(\"{own}{name}\");\n"),
        Item::Closure(_) => there("closure".into()),
        Item::ErrorKind { .. } => there("const error_kind".into()),
        Item::Error { whole, .. } => there(format!("struct {whole}")),
        Item::Fixed(of, _) => there(format!("const {of}")),
        Item::Known(of, _) => there(c_name(of)),
        Item::Rows(of, _) => format!("extern const {of} {name}[] __asm__(\"{own}{name}\");\n"),
        // Only the program's own values name these.
        Item::Standing(_) | Item::Outside { .. } => String::new(),
        Item::Bytes(_) => format!("extern const unsigned char {name}[] __asm__(\"{own}{name}\");\n"),
        Item::Flag(_) => there("const bool".into()),
        Item::Function(function) => {
            let (gives, takes) = press.signature(function);
            let result = function.gives.as_ref().map_or("void".into(), c_name);
            let types: Vec<String> = function.takes.iter().map(|(of, _)| c_name(of)).collect();
            let listed = |all: Vec<String>| if all.is_empty() { "void".to_string() } else { all.join(", ") };
            if takes.iter().chain([&gives]).all(crosses) {
                return format!("{result} {name}({}) __asm__(\"{own}{name}\");\n", listed(types));
            }
            let into = !crosses(&gives);
            let outer = into.then(|| format!("{result} *")).into_iter().chain(types.iter().zip(&takes).map(|(of, is)| if crosses(is) { of.clone() } else { format!("{of} *") })).collect();
            let named = types.iter().enumerate().map(|(at, of)| format!("{of} v{at}")).collect();
            let given: Vec<String> = into.then(|| "&to".to_string()).into_iter().chain(takes.iter().enumerate().map(|(at, is)| if crosses(is) { format!("v{at}") } else { format!("&v{at}") })).collect();
            let given = given.join(", ");
            let body = if into { format!("{result} to; y_{name}({given}); return to;") } else if gives == Ty::Void { format!("y_{name}({given});") } else { format!("return y_{name}({given});") };
            let (gives, named) = (if into { "void" } else { &result }, listed(named));
            // What the program calls has the plain name.
            format!("{gives} y_{name}({}) __asm__(\"{own}y_{name}\");\nstatic {result} {name}({named}) __asm__(\"{own}c_{name}\");\nstatic {result} {name}({named}) {{ {body} }}\n", listed(outer))
        }
    }
}

/// A function of the runtime that takes and gives its larger values by address, for the program.
fn for_program(press: &mut Press, name: &str) -> String {
    let head = press.kinds.heads.function(name).cloned().unwrap_or_else(|| panic!("the runtime has no function {name}"));
    let into = !crosses(&press.kinds.known(head.gives.clone()));
    let mut takes = Vec::new();
    let mut given = Vec::new();
    for (at, of) in head.takes.iter().enumerate() {
        let by_value = crosses(&press.kinds.known(of.clone()));
        takes.push(format!("{}{} v{at}", in_c(of), if by_value { "" } else { " *" }));
        given.push(format!("{}v{at}", if by_value { "" } else { "*" }));
    }
    let gives = in_c(&head.gives);
    let call = format!("{name}({})", given.join(", "));
    let within = if head.within { "WITHIN " } else { "" };
    if into {
        takes.insert(0, format!("{gives} *to"));
        return format!("static inline {within}void x_{name}({}) {{ *to = {call}; }}\n", takes.join(", "));
    }
    format!("static inline {within}{gives} x_{name}({}) {{ {}{call}; }}\n", takes.join(", "), if head.gives == Ty::Void { "" } else { "return " })
}

/// How the runtime's C names a type.
fn c_name(of: &Of) -> String {
    match of {
        Of::Type(of) => format!("T_{of}"),
        Of::Whole(of) => format!("struct {of}"),
        Of::Native(of) => of.to_string(),
        Of::Bool => "bool".into(),
        Of::Byte => "char".into(),
        Of::Small => "int".into(),
        Of::Count => "uint32_t".into(),
        Of::Int => "int64_t".into(),
        Of::UInt => "uint64_t".into(),
        Of::Wide => "__int128".into(),
        Of::Float => "double".into(),
        Of::Function | Of::Any => "void *".into(),
        Of::At(of) => format!("{} *", c_name(of)),
        Of::Fixed(of) => format!("const {} *", c_name(of)),
        Of::Row(of, count) => format!("{}[{count}]", c_name(of)),
    }
}

fn in_c(of: &Ty) -> String {
    match of {
        Ty::Void => "void".into(),
        Ty::Bool => "bool".into(),
        Ty::Int(128, signed) => if *signed { "__int128" } else { "wide" }.into(),
        Ty::Int(bits, signed) => format!("{}int{bits}_t", if *signed { "" } else { "u" }),
        Ty::Double => "double".into(),
        Ty::Single => "float".into(),
        Ty::At(_) | Ty::Row(..) => "void *".into(),
        Ty::Whole(name) => name.clone(),
    }
}

/// The names of what some text in LLVM's form defines or declares, each with its line.
fn heads(code: &str) -> impl Iterator<Item = (&str, &str)> {
    let lines = code.lines().filter(|line| line.starts_with('@') || line.starts_with("define ") || line.starts_with("declare "));
    lines.filter_map(|line| {
        let name = &line[line.find('@')? + 1..];
        // What a library knows too is in quotes.
        let end = if name.starts_with('"') { name[1..].find('"').map(|end| end + 2) } else { name.find(|letter: char| !letter.is_ascii_alphanumeric() && !"._".contains(letter)) };
        Some((&name[..end.unwrap_or(name.len())], line))
    })
}

fn is_only_named(line: &str) -> bool {
    line.starts_with("declare ") || line.starts_with('@') && line.contains(" external ")
}

/// Makes one whole of a program and of its runtime as Clang wrote it, so that LLVM can put
/// small functions of the one where the other calls them.
pub fn merged(runtime: &str, program: &str, own: &str) -> String {
    let runtime = owned(&without_notes(runtime), own, true);
    let there: HashSet<&str> = heads(&runtime).map(|(name, _)| name).collect();
    let made: HashSet<&str> = heads(program).filter(|(_, line)| !is_only_named(line)).map(|(name, _)| name).collect();
    let keep = |code: &str, others: &HashSet<&str>| -> String {
        let is_extra = |line: &str| is_only_named(line) && heads(line).any(|(name, _)| others.contains(name));
        code.lines().filter(|line| !is_extra(line)).map(|line| format!("{line}\n")).collect()
    };
    // The runtime may know what the program only names.
    let types: HashSet<&str> = runtime.lines().filter(|line| line.starts_with('%')).filter_map(|line| line.split(' ').next()).collect();
    let program: String = program.lines().filter(|line| !line.ends_with(" = type opaque") || line.split(' ').next().is_none_or(|name| !types.contains(name))).map(|line| format!("{line}\n")).collect();
    // LLVM asks for the machine first, and for a type before what steps into it.
    let whole = keep(&runtime, &made) + &keep(&for_machine(&program, &runtime), &there);
    let (first, rest): (Vec<&str>, Vec<&str>) = whole.lines().partition(|line| line.starts_with("target ") || line.starts_with("source_filename"));
    let (types, rest): (Vec<&str>, Vec<&str>) = rest.into_iter().partition(|line| line.starts_with('%'));
    [first, types, rest].concat().join("\n") + "\n"
}

/// Leaves out the notes for a debugger that Clang writes for Windows also where nobody asks.
/// They say nothing of the C, and LLVM takes only one version of them: the program's.
// @spec LLVM-030
fn without_notes(runtime: &str) -> String {
    let version = runtime.lines().find(|line| line.starts_with('!') && line.contains("!\"Debug Info Version\"")).and_then(|line| line.split(" = ").next());
    let lines = runtime.lines().filter(|line| !line.starts_with("!llvm.dbg.cu = "));
    let left = lines.map(|line| match line.strip_prefix("!llvm.module.flags = !{") {
        Some(flags) => {
            let flags: Vec<&str> = flags.trim_end_matches('}').split(", ").filter(|flag| Some(*flag) != version).collect();
            format!("!llvm.module.flags = !{{{}}}\n", flags.join(", "))
        }
        None => format!("{line}\n"),
    });
    left.collect()
}

/// Has every function of a program say for what machine it is, as those of its runtime do:
/// LLVM puts one into another only where both are for the same.
fn for_machine(program: &str, runtime: &str) -> String {
    let each: Vec<&str> = ["target-cpu", "target-features", "tune-cpu"].iter().filter_map(|name| {
        let from = runtime.find(&format!("\"{name}\"=\""))?;
        let value = from + name.len() + 4;
        Some(&runtime[from..value + runtime[value..].find('"')? + 1])
    }).collect();
    let each = each.join(" ");
    program.lines().map(|line| line.strip_suffix(" {").filter(|_| line.starts_with("define ")).map_or(format!("{line}\n"), |line| line.split_once(" !dbg ").map_or(format!("{line} {each} {{\n"), |(line, note)| format!("{line} {each} !dbg {note} {{\n")))).collect()
}

/// Gives the names of the program and its runtime a start that nothing else has. In the
/// runtime those are the ones that are only for its own file.
fn owned(code: &str, own: &str, is_runtime: bool) -> String {
    let names: Option<BTreeSet<&str>> = is_runtime.then(|| heads(code).filter(|(_, line)| line.contains(" internal ")).map(|(name, _)| name).collect());
    let mut text = String::with_capacity(code.len() + code.len() / 8);
    for line in code.lines() {
        let mut rest = line;
        while let Some(at) = rest.find(['@', '"']) {
            text += &rest[..at];
            rest = &rest[at..];
            if rest.starts_with('"') {
                let end = rest[1..].find('"').map_or(rest.len(), |end| end + 2);
                text += &rest[..end];
                rest = &rest[end..];
                continue;
            }
            let size = 1 + rest[1..].find(|letter: char| !letter.is_ascii_alphanumeric() && !"._".contains(letter)).unwrap_or(rest.len() - 1);
            let name = &rest[1..size];
            let is_own = names.as_ref().map_or(!name.is_empty() && !name.starts_with("llvm."), |names| names.contains(name));
            text.push('@');
            if is_own {
                text += own;
            }
            text += name;
            rest = &rest[size..];
        }
        text += rest;
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::merged;

    // @spec LLVM-030
    #[test]
    fn only_the_program_has_notes_for_a_debugger() {
        let runtime = "!llvm.dbg.cu = !{!0}\n!llvm.module.flags = !{!2, !3}\n!0 = distinct !DICompileUnit()\n!2 = !{i32 2, !\"Debug Info Version\", i32 3}\n!3 = !{i32 1, !\"wchar_size\", i32 2}\n";
        let whole = merged(runtime, "!llvm.dbg.cu = !{!7}\n!llvm.module.flags = !{!8}\n", "own_");
        assert!(whole.contains("!llvm.module.flags = !{!3}\n") && whole.contains("!llvm.module.flags = !{!8}\n"), "{whole}");
        assert!(whole.contains("!llvm.dbg.cu = !{!7}\n") && !whole.contains("!llvm.dbg.cu = !{!0}"), "{whole}");
    }
}
