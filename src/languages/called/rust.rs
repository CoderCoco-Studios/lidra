//! The package for Rust: a crate with types, functions and errors of its own, which links
//! the native library in.

use crate::compiler::check::held::Held;
use super::names::{input, pascal, snake, Taken};
use super::surface::{rules_in, Offered, Surface};
use super::trial;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::collections::HashMap;
use std::fmt::Write;

const KEPT: &str = "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self static struct super trait true type unsafe use where while abstract become box do final gen macro override priv try typeof unsized virtual yield";

/// What the crate's own code uses, so that nothing of the library hides one.
const USED: [&str; 27] = [
    "String", "Vec", "Option", "Some", "None", "Result", "Ok", "Err", "Box", "Self", "Copy", "Clone", "Debug", "PartialEq", "Eq", "Hash", "Send", "Sync", "Sized", "Fn", "FnMut", "FnOnce", "From", "Into", "Default", "Drop",
    "ToString",
];

fn kept(name: String) -> String {
    if KEPT.split(' ').any(|kept| kept == name) { name + "_" } else { name }
}

/// Whether Cargo takes this version.
// @spec CALLED-007
pub fn is_version(version: &str) -> bool {
    let (rest, build) = version.split_once('+').map_or((version, None), |(rest, build)| (rest, Some(build)));
    let (numbers, before) = rest.split_once('-').map_or((rest, None), |(numbers, before)| (numbers, Some(before)));
    let is_number = |part: &str| part.parse::<u64>().is_ok_and(|number| number.to_string() == part);
    let is_word = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    let numbers: Vec<&str> = numbers.split('.').collect();
    numbers.len() == 3
        && numbers.iter().all(|part| is_number(part))
        && before.is_none_or(|before| before.split('.').all(|part| is_word(part) && (is_number(part) || !part.bytes().all(|byte| byte.is_ascii_digit()))))
        && build.is_none_or(|build| build.split('.').all(is_word))
}

fn quoted(text: &str) -> String {
    let mut made = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' | '\\' => made.extend(['\\', letter]),
            '\n' => made += "\\n",
            letter if letter.is_control() => made += &format!("\\u{{{:x}}}", letter as u32),
            _ => made.push(letter),
        }
    }
    made + "\""
}

/// Words within a comment that becomes Markdown.
fn plain(text: &str) -> String {
    let mut made = String::new();
    for letter in text.chars() {
        if "\\`*_[]<>".contains(letter) {
            made.push('\\');
        }
        made.push(letter);
    }
    made
}

fn described(lines: &[String], indent: &str) -> String {
    lines.iter().flat_map(|line| line.split('\n')).map(|line| if line.is_empty() { format!("{indent}///\n") } else { format!("{indent}/// {line}\n") }).collect()
}

/// Lines that each stand by themselves once they are shown.
fn apart(lines: &[String]) -> Vec<String> {
    let mut made: Vec<String> = Vec::new();
    for line in lines.iter().filter(|line| !line.is_empty()) {
        if !made.is_empty() {
            made.push(String::new());
        }
        made.push(plain(line));
    }
    made
}

fn field_names(fields: &[Field], more: &[&str]) -> Vec<String> {
    let mut taken = Taken::with(more.iter().copied());
    fields.iter().map(|field| taken.free(kept(snake(&field.name)))).collect()
}

struct Writer<'w> {
    world: &'w World<'w>,
    surface: &'w Surface,
    types: HashMap<Type, String>,
    /// The end of the names of the functions that write and read each type.
    kinds: HashMap<Type, String>,
    errors: Vec<String>,
    error_kinds: Vec<String>,
}

/// What a crate holds: each file by its name in it.
pub struct Crate {
    pub files: Vec<(String, String)>,
    pub trial: String,
}

// @spec CALLED-020, CALLED-022, CALLED-023
pub fn write(world: &World, surface: &Surface, consts: &[Held], name: &str, version: &str, core: &str) -> Crate {
    let mut taken = Taken::with(USED.into_iter().chain(surface.access.iter().map(|access| access.name)));
    let errors: Vec<String> = surface.errors.iter().map(|id| taken.free(pascal(&world.errors[*id].name))).collect();
    let types: HashMap<Type, String> = surface.types.iter().map(|of| (of.clone(), taken.free(pascal(&world.name_apart(of))))).collect();
    // Every package has the functions for the types that Rust has itself.
    let mut own = Taken::with(surface.access.iter().map(|access| access.name));
    let kinds = surface.types.iter().map(|of| (of.clone(), own.free(snake(&types[of])))).collect();
    let error_kinds = errors.iter().map(|name| own.free(snake(name))).collect();
    let writer = Writer { world, surface, types, kinds, errors, error_kinds };

    let mut top = vec![format!("{} {version}. {}", surface.name, surface.goal)];
    top.extend(surface.reaches.iter().cloned());
    let mut code: String = apart(&top).iter().map(|line| format!("//! {line}\n").replace(" \n", "\n")).collect();
    code += "\n#![allow(clippy::all)]\n\nmod kinds;\nmod lidra;\n";
    let mut kinds = String::from("//! How each type is written and read.\n\n#![allow(dead_code)]\n\nuse crate::lidra::{self, In, Out};\n");
    for access in &surface.access {
        let name = access.name;
        let _ = write!(code, "\n/// {name} for a call to use{}.\n#[derive(Clone, Debug, PartialEq, Eq, Hash)]\npub struct {name}(pub(crate) lidra::Steps);\n\nimpl {name} {{\n    /// The whole of it.\n    pub const ALL: {name} = {name}(Vec::new());\n", if access.limits.is_empty() { "" } else { ", all or a part" });
        for (at, (limit, what)) in access.limits.iter().enumerate() {
            let _ = write!(code, "\n    /// A part of it.\n    pub fn {limit}(&self, {what}: &str) -> {name} {{\n        {name}(lidra::and(&self.0, {}, {what}))\n    }}\n", at + 2);
        }
        code += "}\n";
    }
    for (at, of) in surface.types.iter().enumerate() {
        writer.type_(of, surface.functions.len() + at, &mut code, &mut kinds);
    }
    for (at, id) in surface.errors.iter().enumerate() {
        writer.error(at, &world.errors[*id], &mut code, &mut kinds);
    }
    let mut names = Taken::default();
    for (at, function) in surface.functions.iter().enumerate() {
        let name = names.free(kept(snake(&function.name)));
        code += &writer.function(at, function, &name, &mut taken);
    }
    let mut names = Taken::with(USED);
    for (id, held) in surface.consts.iter().zip(consts) {
        let of = &world.consts[*id].of;
        let name = names.free(snake(&world.consts[*id].name).to_uppercase());
        let text = |it: &[u8]| (quoted(&String::from_utf8_lossy(it)), "&str".to_string());
        let (written, of_it) = match (held, of) {
            (Held::Bool(it), _) => (it.to_string(), "bool".into()),
            (Held::Whole(it), Type::Num(_)) => (it.to_string(), writer.of(of)),
            (Held::Text(it), Type::Text | Type::Num(Num::Decimal)) => text(it),
            _ => {
                let bytes: Vec<String> = trial::bytes(world, of, held).iter().map(u8::to_string).collect();
                let _ = write!(code, "\npub static {name}: std::sync::LazyLock<{}> = std::sync::LazyLock::new(|| lidra::held(&[{}], {}));\n", writer.of(of), bytes.join(", "), writer.take(of));
                continue;
            }
        };
        let _ = write!(code, "\npub const {name}: {of_it} = {written};\n");
    }

    let mut arms = String::new();
    for (at, of) in surface.crossing().enumerate() {
        let _ = write!(arms, "        {at} => {{\n            let it = lidra::held(given, {});\n            let mut out = lidra::Out::default();\n            ({})(&mut out, &it);\n            let made = ({})(&mut lidra::run({}, out, &mut []).ok()?);\n            let mut out = lidra::Out::default();\n            ({})(&mut out, &made);\n            Some(out.bytes())\n        }}\n", writer.take(of), writer.put(of), writer.take(of), surface.functions.len() + at, writer.put(of));
    }
    let trial = format!("{code}\nfn tried(at: usize, given: &[u8]) -> Option<Vec<u8>> {{\n    match at {{\n{arms}        _ => None,\n    }}\n}}\n{}", include_str!("rust/trial.rs"));
    let about = format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2021\"\nrust-version = \"1.80\"\ndescription = {}\n", quoted(&surface.goal));
    let files = vec![
        ("Cargo.toml".into(), about),
        ("README.md".into(), read_me(surface, name)),
        ("build.rs".into(), include_str!("rust/build.rs").replace("LIDRA_LIBRARY", super::library(core))),
        ("src/lib.rs".into(), code),
        ("src/kinds.rs".into(), kinds),
        ("src/lidra.rs".into(), include_str!("rust/lidra.rs").replace("LIDRA_CALL", &format!("{core}call"))),
    ];
    Crate { files, trial }
}

fn read_me(surface: &Surface, name: &str) -> String {
    let mut text = format!("# {}\n\n{}\n\n", surface.name, surface.goal);
    surface.reaches.iter().for_each(|line| text += &format!("{line}\n\n"));
    text + &format!("`cargo add {name} --path` and the place of this folder puts it in a program, and `cargo doc` says what each function does, what it is given and the errors that it gives. A fault in the package itself is a panic.\n\nIt needs Rust 1.80 or later, and is for the systems that this folder has a library for.\n")
}

impl Writer<'_> {
    fn is(&self, of: &Type, what: TypeId) -> bool {
        matches!(of, Type::Made(id, _) if *id == what)
    }

    fn is_option(&self, of: &Type) -> bool {
        self.is(of, self.world.known.option)
    }

    fn is_names(&self, of: &Type) -> bool {
        matches!(of, Type::Made(id, _) if self.types.contains_key(of) && matches!(&self.world.types[*id].kind, TypeKind::Cases(cases) if cases.iter().all(|case| case.fields.is_empty())))
    }

    /// Whether Rust hands it over as it is, and not by reference.
    fn is_small(&self, of: &Type) -> bool {
        self.is_names(of) || matches!(of, Type::Bool) || matches!(of, Type::Num(num) if *num != Num::Decimal)
    }

    /// Whether a type fits in none that hold it, unless one of them is a pointer.
    fn is_boxed(&self, owner: &Type, of: &Type) -> bool {
        let known = &self.world.known;
        let (mut seen, mut waiting) = (Vec::new(), vec![of.clone()]);
        while let Some(of) = waiting.pop() {
            if of == *owner {
                return true;
            }
            if ![known.list, known.map, known.set].iter().any(|many| self.is(&of, *many)) && !seen.contains(&of) {
                waiting.extend(self.world.parts_of(&of));
                seen.push(of);
            }
        }
        false
    }

    /// Whether every value of it is equal to itself, which a `NaN` is not.
    fn is_whole(&self, of: &Type, seen: &mut Vec<Type>) -> bool {
        if seen.contains(of) {
            return true;
        }
        seen.push(of.clone());
        !matches!(of, Type::Num(num) if num.is_float()) && self.world.parts_of(of).iter().all(|part| self.is_whole(part, seen))
    }

    fn derived<'t>(&self, of: impl IntoIterator<Item = &'t Type>) -> &'static str {
        if of.into_iter().all(|of| self.is_whole(of, &mut Vec::new())) { "#[derive(Clone, Debug, PartialEq, Eq, Hash)]\n" } else { "#[derive(Clone, Debug, PartialEq)]\n" }
    }

    /// A type as Rust writes it.
    fn of(&self, of: &Type) -> String {
        let known = &self.world.known;
        if let Some(access) = self.world.access(of) {
            return access.name.into();
        }
        if let Some(name) = self.types.get(of) {
            return name.clone();
        }
        match of {
            Type::Bool => "bool".into(),
            Type::Nothing => "()".into(),
            Type::Num(num) => number(*num).into(),
            Type::Made(id, _) if *id == known.bytes => "Vec<u8>".into(),
            Type::Made(id, inside) if *id == known.option => format!("Option<{}>", self.of(&inside[0])),
            Type::Made(id, inside) if [known.list, known.set].contains(id) => format!("Vec<{}>", self.of(&inside[0])),
            Type::Made(id, inside) if *id == known.map => format!("Vec<({}, {})>", self.of(&inside[0]), self.of(&inside[1])),
            _ => "String".into(),
        }
    }

    /// A type as an input, which only lends its value.
    fn lent(&self, of: &Type) -> String {
        let known = &self.world.known;
        match of {
            Type::Made(id, inside) if *id == known.option => format!("Option<{}>", self.lent(&inside[0])),
            of if self.is_small(of) => self.of(of),
            Type::Made(id, _) if *id == known.bytes => "&[u8]".into(),
            Type::Made(id, _) if [known.list, known.set, known.map].contains(id) => format!("&[{}]", self.of(of).trim_start_matches("Vec<").strip_suffix('>').unwrap_or_default()),
            of => match self.of(of).as_str() {
                "String" => "&str".into(),
                of => format!("&{of}"),
            },
        }
    }

    /// What Rust's type does not say about a value.
    fn said(&self, of: &Type) -> Option<String> {
        let known = &self.world.known;
        match of {
            Type::Num(Num::Decimal) => Some("a Decimal such as 2.50".into()),
            Type::Made(id, _) if *id == known.duration => Some("a Duration in seconds, such as 90 or 0.5".into()),
            Type::Made(id, inside) if *id == known.set => Some(self.said(&inside[0]).map_or("each value once".into(), |said| format!("each {said}, once"))),
            Type::Made(id, inside) if [known.option, known.list].contains(id) => self.said(&inside[0]),
            Type::Made(id, _) if *id == known.map => Some("each key with its value".into()),
            of => self.world.said(of).map(|said| said.what.to_string()),
        }
    }

    /// A function that writes a value which it is lent.
    fn put(&self, of: &Type) -> String {
        let known = &self.world.known;
        if self.world.access(of).is_some() {
            return "|out, it| lidra::put_steps(out, &it.0)".into();
        }
        if let Some(kind) = self.kinds.get(of) {
            return format!("kinds::put_{kind}");
        }
        match of {
            Type::Bool => "lidra::put_bool".into(),
            Type::Num(num) if *num != Num::Decimal => format!("lidra::put_{}", number(*num)),
            Type::Made(id, _) if *id == known.bytes => "lidra::put_bytes".into(),
            Type::Made(id, inside) if *id == known.option => format!("|out: &mut lidra::Out, it: &{}| lidra::put_option(out, it.as_ref(), {})", self.of(of), self.put(&inside[0])),
            Type::Made(id, inside) if [known.list, known.set].contains(id) => format!("|out: &mut lidra::Out, it: &{}| lidra::put_list(out, it, {})", self.of(of), self.put(&inside[0])),
            Type::Made(id, inside) if *id == known.map => format!("|out: &mut lidra::Out, it: &{}| lidra::put_map(out, it, {}, {})", self.of(of), self.put(&inside[0]), self.put(&inside[1])),
            _ => "lidra::put_text".into(),
        }
    }

    /// A function that reads a value.
    fn take(&self, of: &Type) -> String {
        let known = &self.world.known;
        if let Some(kind) = self.kinds.get(of) {
            return format!("kinds::take_{kind}");
        }
        match of {
            Type::Bool => "lidra::take_bool".into(),
            Type::Num(num) if *num != Num::Decimal => format!("lidra::take_{}", number(*num)),
            Type::Made(id, _) if *id == known.bytes => "lidra::take_bytes".into(),
            Type::Made(id, inside) if *id == known.option => format!("|from: &mut lidra::In| lidra::take_option(from, {})", self.take(&inside[0])),
            Type::Made(id, inside) if [known.list, known.set].contains(id) => format!("|from: &mut lidra::In| lidra::take_list(from, {})", self.take(&inside[0])),
            Type::Made(id, inside) if *id == known.map => format!("|from: &mut lidra::In| lidra::take_map(from, {}, {})", self.take(&inside[0]), self.take(&inside[1])),
            _ => "lidra::take_text".into(),
        }
    }

    /// The line that writes what a place holds, which is a reference to it.
    fn puts(&self, of: &Type, place: &str) -> String {
        let known = &self.world.known;
        match of {
            Type::Made(id, inside) if *id == known.option => format!("lidra::put_option(out, {place}.as_ref(), {});", self.put(&inside[0])),
            Type::Made(id, inside) if [known.list, known.set].contains(id) => format!("lidra::put_list(out, {place}, {});", self.put(&inside[0])),
            Type::Made(id, inside) if *id == known.map => format!("lidra::put_map(out, {place}, {}, {});", self.put(&inside[0]), self.put(&inside[1])),
            of if self.world.access(of).is_some() => format!("lidra::put_steps(out, &{place}.0);"),
            of => format!("{}(out, {place});", self.put(of)),
        }
    }

    fn takes(&self, of: &Type) -> String {
        let take = self.take(of);
        take.strip_prefix("|from: &mut lidra::In| ").map_or_else(|| format!("{take}(from)"), String::from)
    }

    /// How a field is held, written and read, where it may be in a box.
    fn boxed(&self, owner: Option<&Type>, of: &Type, place: &str) -> (String, String, String) {
        if !owner.is_some_and(|owner| self.is_boxed(owner, of)) {
            return (self.of(of), self.puts(of, place), self.takes(of));
        }
        if let (true, Type::Made(_, inside)) = (self.is_option(of), of) {
            let inside = &inside[0];
            return (format!("Option<Box<{}>>", self.of(inside)), format!("lidra::put_option(out, {place}.as_deref(), {});", self.put(inside)), format!("lidra::take_option(from, {}).map(Box::new)", self.take(inside)));
        }
        (format!("Box<{}>", self.of(of)), self.puts(of, place), format!("Box::new({})", self.takes(of)))
    }

    /// The lines of fields, each with what its type does not say.
    fn fields(&self, owner: Option<&Type>, fields: &[Field], names: &[String], start: &str) -> String {
        let line = |(field, name): (&Field, &String)| {
            let about = self.said(&field.of).map_or(String::new(), |said| described(&[plain(&said)], if start.starts_with("    pub") || start == "    " { "    " } else { "        " }));
            format!("{about}{start}{name}: {},\n", self.boxed(owner, &field.of, "").0)
        };
        fields.iter().zip(names).map(line).collect()
    }

    // @spec CALLED-031
    fn type_(&self, of: &Type, at: usize, code: &mut String, kinds: &mut String) {
        let world = self.world;
        let Type::Made(id, inside) = of else { return };
        let (name, kind) = (&self.types[of], &self.kinds[of]);
        let info = &world.types[*id];
        let mut about = apart(&world.about_type(*id));
        let (mut puts, mut takes) = (String::new(), String::new());
        let mut makes = String::new();
        match &info.kind {
            TypeKind::Cases(cases) => {
                let mut own = Taken::with(["Self"]);
                let parts: Vec<Vec<Field>> = (0..cases.len()).map(|at| world.case_fields(*id, inside, at)).collect();
                let derive = if self.is_names(of) { "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n" } else { self.derived([of]) };
                let _ = write!(code, "\n{}{derive}pub enum {name} {{\n", described(&about, ""));
                puts += "    match it {\n";
                takes += "    match from.count() {\n";
                for (at, (case, fields)) in cases.iter().zip(&parts).enumerate() {
                    let case = own.free(pascal(&case.name));
                    let names = field_names(fields, &["out", "from"]);
                    let last = if at + 1 == cases.len() { "_".to_string() } else { at.to_string() };
                    if fields.is_empty() {
                        let _ = writeln!(code, "    {case},");
                        let _ = writeln!(puts, "        crate::{name}::{case} => out.count({at}),");
                        let _ = writeln!(takes, "        {last} => crate::{name}::{case},");
                        continue;
                    }
                    let _ = write!(code, "    {case} {{\n{}    }},\n", self.fields(Some(of), fields, &names, "        "));
                    let _ = write!(puts, "        crate::{name}::{case} {{ {} }} => {{\n            out.count({at});\n", names.join(", "));
                    fields.iter().zip(&names).for_each(|(field, name)| puts += &format!("            {}\n", self.boxed(Some(of), &field.of, name).1));
                    puts += "        }\n";
                    let _ = writeln!(takes, "        {last} => crate::{name}::{case} {{ {} }},", fields.iter().zip(&names).map(|(field, name)| format!("{name}: {}", self.boxed(Some(of), &field.of, "").2)).collect::<Vec<_>>().join(", "));
                }
                *code += "}\n";
                puts += "    }\n";
                takes += "    }\n";
            }
            TypeKind::Named(base) => {
                about.extend(self.said(base).filter(|_| about.is_empty()).map(|said| plain(&said)));
                let (held, put, take) = self.boxed(Some(of), base, "&it.0");
                let _ = write!(code, "\n{}{}pub struct {name}(pub {held});\n", described(&about, ""), self.derived([of]));
                puts += &format!("    {}\n", put.replace("&it.0.as_", "it.0.as_"));
                takes += &format!("    crate::{name}({take})\n");
                makes = format!("value: {}|value|{name}(value)", self.of(base));
            }
            _ => {
                let fields = world.fields(*id, inside).unwrap_or_default();
                let names = field_names(&fields, &["out", "from"]);
                let _ = write!(code, "\n{}{}pub struct {name} {{\n{}}}\n", described(&about, ""), self.derived([of]), self.fields(Some(of), &fields, &names, "    pub "));
                for (field, name) in fields.iter().zip(&names) {
                    puts += &format!("    {}\n", self.boxed(Some(of), &field.of, &format!("&it.{name}")).1.replace(&format!("&it.{name}.as_"), &format!("it.{name}.as_")));
                }
                takes += &format!("    crate::{name} {{ {} }}\n", fields.iter().zip(&names).map(|(field, name)| format!("{name}: {}", self.boxed(Some(of), &field.of, "").2)).collect::<Vec<_>>().join(", "));
                makes = format!("{}|{}|{name} {{ {} }}", fields.iter().zip(&names).map(|(field, name)| format!("{name}: {}", self.boxed(Some(of), &field.of, "").0)).collect::<Vec<_>>().join(", "), names.join(", "), names.join(", "));
            }
        }
        let inside = |lines: &str| lines.replace("kinds::", "");
        let _ = write!(kinds, "\npub fn put_{kind}(out: &mut Out, it: &crate::{name}) {{\n{}}}\n\npub fn take_{kind}(from: &mut In) -> crate::{name} {{\n{}}}\n", inside(&puts), inside(&takes));
        if info.rules.is_empty() {
            return;
        }
        let errors = rules_in(world, of);
        let (fails, give) = self.failing(&errors, &format!("{name}Error"), code);
        let mut parts = makes.splitn(3, '|');
        let (given, made) = (parts.next().unwrap_or_default(), parts.nth(1).unwrap_or_default());
        let rule = if info.rules.len() == 1 { "rule" } else { "rules" };
        let _ = write!(code, "\nimpl {name} {{\n    /// Makes one that keeps its {rule}. Every call that is given one checks the {rule} again.\n    pub fn new({given}) -> Result<{name}, {fails}> {{\n        let made = {made};\n        let mut out = lidra::Out::default();\n        kinds::put_{kind}(&mut out, &made);\n        lidra::run({at}, out, &mut []).map(|_| made){give}\n    }}\n}}\n");
    }

    /// The error of a function, and the code that makes it from what the library gives.
    /// Several make a type that has exactly those.
    // @spec CALLED-041
    fn failing(&self, errors: &[ErrorId], name: &str, code: &mut String) -> (String, String) {
        let each: Vec<usize> = errors.iter().filter_map(|id| self.surface.errors.iter().position(|known| known == id)).collect();
        if let [one] = each.as_slice() {
            return (self.errors[*one].clone(), format!(".map_err(|mut from| {{\n            from.count();\n            kinds::take_{}(&mut from)\n        }})", self.error_kinds[*one]));
        }
        let names: Vec<&String> = each.iter().map(|at| &self.errors[*at]).collect();
        let all = |line: &dyn Fn(&str) -> String| names.iter().map(|name| line(name)).collect::<String>();
        let _ = write!(code, "\n/// Every error that this can end with.\n{}pub enum {name} {{\n{}}}\n", self.derived(errors.iter().flat_map(|id| self.world.errors[*id].fields.iter().map(|field| &field.of))), all(&|error| format!("    {error}({error}),\n")));
        let _ = write!(code, "\nimpl std::fmt::Display for {name} {{\n    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {{\n        match self {{\n{}        }}\n    }}\n}}\n\nimpl std::error::Error for {name} {{}}\n", all(&|error| format!("            {name}::{error}(it) => it.fmt(to),\n")));
        *code += &all(&|error| format!("\nimpl From<{error}> for {name} {{\n    fn from(it: {error}) -> {name} {{\n        {name}::{error}(it)\n    }}\n}}\n"));
        let last = each.len().saturating_sub(1);
        let arms: String = each.iter().enumerate().map(|(place, at)| format!("            {} => {name}::{}(kinds::take_{}(&mut from)),\n", if place == last { "_".to_string() } else { at.to_string() }, self.errors[*at], self.error_kinds[*at])).collect();
        (name.into(), format!(".map_err(|mut from| match from.count() {{\n{arms}        }})"))
    }

    // @spec CALLED-040
    fn error(&self, at: usize, error: &ErrorInfo, code: &mut String, kinds: &mut String) {
        let (name, kind) = (&self.errors[at], &self.error_kinds[at]);
        let words = self.world.why(error.words);
        let names = field_names(&error.fields, &["said", "out", "from"]);
        let each = || error.fields.iter().zip(&names);
        let _ = write!(code, "\n{}{}pub struct {name} {{\n{}    said: String,\n}}\n", described(&[plain(&self.world.meaning(self.surface.errors[at]))], ""), self.derived(error.fields.iter().map(|field| &field.of)), self.fields(None, &error.fields, &names, "    pub "));
        let given: Vec<String> = each().map(|(field, name)| format!("{name}: {}", self.of(&field.of))).collect();
        let mut said = quoted(&words.replace('{', "{{").replace('}', "}}"));
        for (field, name) in each() {
            let shown = matches!(self.of(&field.of).as_str(), "String" | "bool") || matches!(field.of, Type::Num(_));
            said = said.replace(&format!("{{{{{}}}}}", field.name), &format!("{{{name}{}}}", if shown { "" } else { ":?" }));
        }
        let all = names.iter().map(|name| format!("{name}, ")).collect::<String>();
        let _ = write!(code, "\nimpl {name} {{\n    pub fn new({}) -> {name} {{\n        let said = format!({said});\n        {name} {{ {all}said }}\n    }}\n\n    /// One with the words that the library gave.\n    pub(crate) fn with(said: String, mut made: {name}) -> {name} {{\n        made.said = said;\n        made\n    }}\n}}\n\nimpl std::fmt::Display for {name} {{\n    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {{\n        to.write_str(&self.said)\n    }}\n}}\n\nimpl std::error::Error for {name} {{}}\n", given.join(", "));
        let puts: String = each().map(|(field, name)| format!("    {}\n", self.puts(&field.of, &format!("&it.{name}")).replace(&format!("&it.{name}.as_"), &format!("it.{name}.as_")))).collect();
        let takes: Vec<String> = error.fields.iter().map(|field| self.takes(&field.of)).collect();
        let _ = write!(kinds, "\npub fn put_{kind}(out: &mut Out, it: &crate::{name}) {{\n    let _ = (&out, it);\n{}}}\n\npub fn take_{kind}(from: &mut In) -> crate::{name} {{\n    crate::{name}::with(lidra::take_text(from), crate::{name}::new({}))\n}}\n", puts.replace("kinds::", ""), takes.join(", ").replace("kinds::", ""));
    }

    // @spec CALLED-022, CALLED-025, CALLED-060
    fn function(&self, at: usize, function: &Offered, name: &str, taken: &mut Taken) -> String {
        let world = self.world;
        let mut own = Taken::with(["out", "from", "asks", "it"]);
        let names: Vec<String> = function.params.iter().map(|param| own.free(kept(snake(input(&param.name))))).collect();
        let mut code = String::new();
        let (mut given, mut puts, mut asks) = (Vec::new(), String::new(), Vec::new());
        let mut about = apart(&function.reasons);
        let mut section = |title: &str, lines: Vec<String>| {
            if !lines.is_empty() {
                about.extend([String::new(), format!("# {title}"), String::new()]);
                about.extend(lines);
            }
        };
        let fits: Vec<String> = function.params.iter().zip(&names).filter_map(|(param, name)| {
            let said = self.said(&param.of).map(|said| plain(&said));
            match (said, param.start.is_some()) {
                (None, false) => None,
                (Some(said), false) => Some(format!("- `{name}`: {said}")),
                (said, true) => Some(format!("- `{name}`: {}`None` leaves it out", said.map_or(String::new(), |said| said + ". "))),
            }
        }).collect();
        section("Inputs", fits);
        section("Result", self.said(&function.result).into_iter().map(|said| plain(&said)).collect());
        section("Errors", function.errors.iter().filter_map(|id| Some(format!("- [`{0}`]: {1}", self.errors[self.surface.errors.iter().position(|known| known == id)?], plain(&world.meaning(*id))))).collect());
        for (param, name) in function.params.iter().zip(&names) {
            if let Type::Function(asked) = &param.of {
                let errors: Vec<ErrorId> = asked.fails.iter().filter_map(|fail| if let Fail::Known(id) = fail { Some(*id) } else { None }).collect();
                let inputs: Vec<String> = asked.params.iter().map(|(_, of)| self.of(of)).collect();
                let takes: Vec<String> = asked.params.iter().map(|(_, of)| self.takes(of)).collect();
                let call = format!("{name}({})", takes.join(", "));
                let is_quiet = asked.result == Type::Nothing;
                let gives = |value: &str| if is_quiet { "lidra::gives(|_| {})".to_string() } else { format!("lidra::gives(|out| {})", self.puts(&asked.result, value).trim_end_matches(';')) };
                let result = self.of(&asked.result);
                let (result, body) = if errors.is_empty() {
                    let body = if is_quiet { format!("            {call};\n            {}\n", gives("")) } else { format!("            let it = {call};\n            {}\n", gives("&it").replace("&it.as_", "it.as_")) };
                    (if is_quiet { String::new() } else { format!(" -> {result}") }, body)
                } else {
                    let whole = taken.free(format!("{}{}Error", pascal(&function.name), pascal(name)));
                    let mut made = String::new();
                    let (fails, _) = self.failing(&errors, &whole, &mut made);
                    code += &made;
                    let places: Vec<usize> = errors.iter().filter_map(|id| self.surface.errors.iter().position(|known| known == id)).collect();
                    let arms: String = places.iter().map(|at| format!("                Err({}) => lidra::fails({at}, |out| kinds::put_{}(out, &it)),\n", if places.len() == 1 { "it".into() } else { format!("{fails}::{}(it)", self.errors[*at]) }, self.error_kinds[*at])).collect();
                    (format!(" -> Result<{result}, {fails}>"), format!("            match {call} {{\n                Ok({}) => {},\n{arms}            }}\n", if is_quiet { "()" } else { "it" }, gives("&it").replace("&it.as_", "it.as_")))
                };
                given.push(format!("mut {name}: impl FnMut({}){result}", inputs.join(", ")));
                puts += &format!("    out.count({});\n", asks.len());
                asks.push(format!("&mut |from: &mut lidra::In| {{\n            let _ = &from;\n{body}        }}"));
                continue;
            }
            let of = self.lent(&param.of);
            let one = |name: &str| {
                let place = if self.is_small(&param.of) { format!("&{name}") } else { name.to_string() };
                match (&param.of, self.is_option(&param.of)) {
                    (Type::Made(_, inside), true) if !self.is_small(&inside[0]) => format!("lidra::put_option(out, {name}, {});", self.lent_put(&inside[0])),
                    _ => self.puts(&param.of, &place),
                }
            };
            if param.start.is_some() {
                given.push(format!("{name}: Option<{of}>"));
                puts += &format!("    out.flag({name}.is_some());\n    if let Some({name}) = {name} {{\n        {}\n    }}\n", one(name));
            } else {
                given.push(format!("{name}: {of}"));
                puts += &format!("    {}\n", one(name));
            }
        }
        let result = self.of(&function.result);
        let is_quiet = function.result == Type::Nothing;
        let asks = if asks.is_empty() { "&mut []".to_string() } else { format!("&mut [\n        {},\n    ]", asks.join(",\n        ")) };
        let start = if puts.is_empty() { "    let whole = lidra::Out::default();\n".to_string() } else { format!("    let mut whole = lidra::Out::default();\n    let out = &mut whole;\n{puts}") };
        let (gives, body) = if function.errors.is_empty() {
            if is_quiet {
                (String::new(), format!("    lidra::sure({at}, whole, {asks});\n"))
            } else {
                (format!(" -> {result}"), format!("    let from = &mut lidra::sure({at}, whole, {asks});\n    {}\n", self.takes(&function.result)))
            }
        } else {
            let whole = if function.errors.len() == 1 { String::new() } else { taken.free(format!("{}Error", pascal(&function.name))) };
            let (fails, give) = self.failing(&function.errors, &whole, &mut code);
            let give = give.replace("\n    ", "\n");
            if is_quiet {
                (format!(" -> Result<(), {fails}>"), format!("    lidra::run({at}, whole, {asks}).map(|_| ()){give}\n"))
            } else {
                (format!(" -> Result<{result}, {fails}>"), format!("    let from = &mut lidra::run({at}, whole, {asks}){give}?;\n    Ok({})\n", self.takes(&function.result)))
            }
        };
        let _ = write!(code, "\n{}#[track_caller]\npub fn {name}({}){gives} {{\n{start}{body}}}\n", described(&about, ""), given.join(", "));
        code
    }

    /// A function that writes what an input lends, such as a `str` or a slice.
    fn lent_put(&self, of: &Type) -> String {
        self.put(of).split_once("| ").filter(|_| self.world.access(of).is_none()).map_or_else(|| self.put(of), |(_, body)| format!("|out, it| {body}"))
    }
}

fn number(num: Num) -> &'static str {
    match num {
        Num::Int => "i64",
        Num::Int8 => "i8",
        Num::Int16 => "i16",
        Num::Int32 => "i32",
        Num::UInt8 => "u8",
        Num::UInt16 => "u16",
        Num::UInt32 => "u32",
        Num::UInt64 => "u64",
        Num::Float => "f64",
        Num::Float32 => "f32",
        Num::Decimal => "String",
    }
}
