//! The package for Python: a module with types, functions and errors of its own, which
//! calls the native library through `ctypes`.

use crate::compiler::check::held::Held;
use super::names::{input, pascal, snake, Taken};
use super::surface::{Offered, Surface};
use super::trial;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::collections::HashMap;
use std::fmt::Write;

/// The words that Python keeps for itself.
const KEPT: &str = "False None True and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield";

/// What stands in the hints of a class or a module, where a name of the library's own would hide it.
const HINTS: [&str; 10] = ["bool", "int", "float", "str", "bytes", "list", "dict", "set", "object", "property"];

/// What the module has itself.
const USED: [&str; 5] = ["LidraBug", "ValueError", "TypeError", "Exception", "super"];

/// What every exception and every member of an `Enum` has already.
const OF_ERRORS: [&str; 6] = ["args", "add_note", "with_traceback", "self", "_fields", "mro"];

/// Some values together, as Python writes them.
fn together(parts: &[String]) -> String {
    if let [one] = parts { format!("({one},)") } else { format!("({})", parts.join(", ")) }
}

struct Writer<'w> {
    world: &'w World<'w>,
    surface: &'w Surface,
    types: HashMap<Type, String>,
    cases: HashMap<Type, Vec<String>>,
    errors: Vec<String>,
    /// The kinds that are made from others, each once.
    kinds: Vec<String>,
}

fn kept(name: String) -> String {
    if KEPT.split(' ').any(|kept| kept == name) { name + "_" } else { name }
}

fn quoted(text: &str) -> String {
    let mut made = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' | '\\' => made.extend(['\\', letter]),
            '\n' => made += "\\n",
            '\0'..='\u{1f}' | '\u{7f}' => made += &format!("\\x{:02x}", letter as u32),
            _ => made.push(letter),
        }
    }
    made + "\""
}

fn described(lines: &[String], indent: &str) -> String {
    let lines: Vec<String> = lines.iter().flat_map(|line| line.split('\n')).map(|line| line.replace('\\', "\\\\").replace('"', "\\\"")).collect();
    match lines.as_slice() {
        [] => String::new(),
        [one] => format!("{indent}\"\"\"{one}\"\"\"\n"),
        lines => format!("{indent}\"\"\"{}\n{indent}\"\"\"\n", lines.join(&format!("\n{indent}"))).replace(&format!("\n{indent}\n"), "\n\n"),
    }
}

fn field_names(fields: &[Field], more: &[&str]) -> Vec<String> {
    let mut taken = Taken::with(HINTS.iter().chain(more).copied());
    fields.iter().map(|field| taken.free(kept(snake(&field.name)))).collect()
}

/// The name under which Python imports a package.
pub fn module(name: &str) -> String {
    kept(name.replace(['-', '.'], "_"))
}

pub fn read_me(surface: &Surface, name: &str) -> String {
    let mut text = format!("# {}\n\n{}\n\n", surface.name, surface.goal);
    surface.reaches.iter().for_each(|line| text += &format!("{line}\n\n"));
    let module = module(name);
    text + &format!("```python\nimport {module}\n```\n\n`help({module})` says what each function does, what it is given and the errors that it raises. A fault in the package itself is raised as a `LidraBug`.\n\nIt runs in Python from version 3.10 on, on the systems that there is a wheel for.\n")
}

/// The files of the module, each with its name.
// @spec CALLED-020, CALLED-022, CALLED-023
pub fn write(world: &World, surface: &Surface, consts: &[Held], version: &str) -> Vec<(&'static str, String)> {
    let mut taken = Taken::with(USED.into_iter().chain(HINTS).chain(surface.access.iter().map(|access| access.name)));
    let errors = surface.errors.iter().map(|id| taken.free(pascal(&world.errors[*id].name))).collect();
    let types: HashMap<Type, String> = surface.types.iter().map(|of| (of.clone(), taken.free(pascal(&world.name_apart(of))))).collect();
    let mut cases = HashMap::new();
    for of in &surface.types {
        let Type::Made(id, _) = of else { continue };
        if let (TypeKind::Cases(all), false) = (&world.types[*id].kind, *id == world.known.json) {
            let plain = all.iter().all(|case| case.fields.is_empty());
            let mut own = Taken::with(["mro", "name", "value"]);
            let names = all.iter().map(|case| if plain { own.free(snake(&case.name).to_uppercase()) } else { taken.free(kept(case.name.clone())) });
            cases.insert(of.clone(), names.collect::<Vec<_>>());
        }
    }
    let functions: Vec<String> = surface.functions.iter().map(|function| taken.free(kept(snake(&function.name)))).collect();
    let consts_named: Vec<String> = surface.consts.iter().map(|id| taken.free(snake(&world.consts[*id].name).to_uppercase())).collect();
    let mut writer = Writer { world, surface, types, cases, errors, kinds: vec![] };

    let mut offered = vec!["LidraBug".to_string()];
    let (mut classes, mut aliases, mut filled) = (String::new(), String::new(), String::new());
    for access in &surface.access {
        let name = access.name;
        let part = if access.limits.is_empty() { "" } else { ", all or a part" };
        let _ = write!(classes, "\n\nclass {name}(_lidra.Access):\n    \"\"\"{name} for a call to use{part}.\"\"\"\n\n    all: _ClassVar[{name}]\n");
        for (at, (limit, _)) in access.limits.iter().enumerate() {
            let _ = writeln!(classes, "    {limit} = _lidra.Limit({})", at + 2);
        }
        let _ = write!(classes, "\n\n{name}.all = {name}._made(())\n_{name} = _lidra.Handed({name})\n");
        offered.push(name.into());
    }
    for (at, of) in surface.types.iter().enumerate() {
        writer.class(of, surface.functions.len() + at, &mut classes, &mut aliases, &mut filled, &mut offered);
    }
    let mut body = String::new();
    for (at, id) in surface.errors.iter().enumerate() {
        let error = &world.errors[*id];
        let name = writer.errors[at].clone();
        let names = field_names(&error.fields, &OF_ERRORS);
        let _ = write!(body, "\n\nclass {name}(_lidra.LidraError):\n{}", described(&[world.meaning(*id)], "    "));
        let hint = |(field, name): (&Field, &String)| format!("{name}: {}", writer.of(&field.of));
        body += "\n";
        error.fields.iter().zip(&names).for_each(|field| body += &format!("    {}\n", hint(field)));
        let hints: Vec<String> = error.fields.iter().zip(&names).map(|field| hint(field) + if writer.is_option(&field.0.of) { " = None" } else { "" }).collect();
        let given = if hints.is_empty() { String::new() } else { format!(", *, {}", hints.join(", ")) };
        let _ = write!(body, "{}    def __init__(self{given}) -> None:\n        super().__init__({})\n", if hints.is_empty() { "" } else { "\n" }, words(&world.why(error.words), &error.fields, &names));
        names.iter().for_each(|name| body += &format!("        self.{name} = {name}\n"));
        let kinds = writer.pairs(&error.fields, &names);
        let _ = writeln!(filled, "{name}._fields = {kinds}");
        offered.push(name);
    }
    let _ = writeln!(filled, "_library.errors = [{}]", writer.errors.join(", "));
    let mut calls = String::new();
    for (at, (function, name)) in surface.functions.iter().zip(&functions).enumerate() {
        calls += &writer.function(at, function, name);
        offered.push(name.clone());
    }
    let mut values = String::new();
    for ((id, name), held) in surface.consts.iter().zip(&consts_named).zip(consts) {
        let of = &world.consts[*id].of;
        let written = match (held, of) {
            (Held::Bool(it), _) => if *it { "True" } else { "False" }.into(),
            (Held::Whole(it), _) => it.to_string(),
            (Held::Text(it), Type::Text) => quoted(&String::from_utf8_lossy(it)),
            _ => format!("{}.take(_lidra.In(bytes.fromhex(\"{}\")))", writer.kind(of), trial::bytes(world, of, held).iter().map(|byte| format!("{byte:02x}")).collect::<String>()),
        };
        let _ = writeln!(values, "{name}: {} = {written}", writer.of(of));
        offered.push(name.clone());
    }
    let kinds: String = writer.kinds.iter().enumerate().map(|(at, kind)| format!("_k{at} = {kind}\n")).collect();
    let mut top = vec![format!("{} {version}. {}", surface.name, surface.goal)];
    if !surface.reaches.is_empty() {
        top.push(String::new());
        top.extend(surface.reaches.iter().cloned());
    }
    let mut imports = String::from("from __future__ import annotations\n\n");
    let all = format!("{classes}{aliases}{body}{calls}{values}");
    for (word, line) in [("_datetime.", "import datetime as _datetime\n"), ("_decimal.", "import decimal as _decimal\n"), ("_Callable[", "from collections.abc import Callable as _Callable\n"), ("@_dataclass(", "from dataclasses import dataclass as _dataclass\n"), ("(_Enum)", "from enum import Enum as _Enum\n"), ("_ClassVar[", "from typing import ClassVar as _ClassVar\n")] {
        if all.contains(word) {
            imports += line;
        }
    }
    imports += "\nfrom . import _lidra\nfrom ._lidra import LidraBug as LidraBug\n";
    let names: String = offered.iter().map(|name| format!("    {},\n", quoted(name))).collect();
    let module = format!("{}\n{imports}\n__all__ = [\n{names}]\n\n_library = _lidra.Library()\n{classes}{aliases}{body}\n\n{kinds}{filled}{calls}{}{values}", described(&top, ""), if values.is_empty() { "" } else { "\n\n" });
    vec![("__init__.py", module), ("_lidra.py", include_str!("python/lidra.py").into()), ("py.typed", String::new())]
}

/// What the trial calls, in the order of the types that cross.
// @spec CALLED-010
pub fn tried(world: &World, surface: &Surface, module: &str) -> String {
    let mut code = format!("import sys\nimport {module} as it\nfrom {module} import _lidra\n\ntried = [\n");
    let mut taken = Taken::with(USED.into_iter().chain(HINTS).chain(surface.access.iter().map(|access| access.name)));
    let _ = surface.errors.iter().map(|id| taken.free(pascal(&world.errors[*id].name))).count();
    let types = surface.types.iter().map(|of| (of.clone(), taken.free(pascal(&world.name_apart(of))))).collect();
    let mut writer = Writer { world, surface, types, cases: HashMap::new(), errors: vec![], kinds: vec![] };
    let mut each = String::new();
    for (at, of) in surface.crossing().enumerate() {
        let _ = writeln!(each, "    ({}, {}),", surface.functions.len() + at, writer.kind(of));
    }
    // The kinds of the module's own types are there under the names that it gives them.
    let own: String = surface.types.iter().filter(|of| !matches!(of, Type::Made(id, _) if *id == world.known.json)).map(|of| format!("_{0} = it._{0}\n", writer.types[of])).collect();
    let kinds: String = writer.kinds.iter().enumerate().map(|(at, kind)| format!("_k{at} = {kind}\n")).collect();
    code = code.replace("tried = [\n", &format!("{own}{kinds}tried = [\n"));
    code + &each + "]\n" + include_str!("python/trial.py")
}

/// The message of an error that Python makes.
fn words(words: &str, fields: &[Field], names: &[String]) -> String {
    let mut made = quoted(words);
    let filled = fields.iter().zip(names).filter(|(field, _)| made.contains(&format!("{{{}}}", field.name))).count();
    if filled == 0 {
        return made;
    }
    made = made.replace('{', "{{").replace('}', "}}");
    for (field, name) in fields.iter().zip(names) {
        made = made.replace(&format!("{{{{{}}}}}", field.name), &format!("{{{name}}}"));
    }
    format!("f{made}")
}

impl Writer<'_> {
    /// What reads and writes a value of this type.
    fn kind(&mut self, of: &Type) -> String {
        let world = self.world;
        let known = &world.known;
        if let Some(access) = world.access(of) {
            return format!("_{}", access.name);
        }
        if matches!(of, Type::Made(id, _) if *id == known.json) {
            return "_lidra.json".into();
        }
        if let Some(name) = self.types.get(of) {
            return format!("_{name}");
        }
        if matches!(of, Type::Made(id, _) if *id == known.date) {
            return "_lidra.dates".into();
        }
        let made = match of {
            Type::Bool => return "_lidra.boolean".into(),
            Type::Text => return "_lidra.text".into(),
            Type::Num(Num::Decimal) => return "_lidra.decimals".into(),
            Type::Num(Num::Int) => return "_lidra.whole".into(),
            Type::Num(Num::Float) => return "_lidra.floating".into(),
            Type::Num(Num::Float32) => return "_lidra.float32".into(),
            Type::Made(id, _) if *id == known.bytes => return "_lidra.raw".into(),
            Type::Num(num) => {
                let (least, most) = num.limits().unwrap_or_default();
                format!("_lidra.Whole({}, {least}, {most})", quoted(&a(num.name())))
            }
            of if world.said(of).is_some() => format!("_lidra.Said({})", quoted(world.said(of).map_or("", |said| said.what))),
            Type::Made(id, _) if *id == known.duration => "_lidra.Said(\"a Duration in seconds, such as 90 or 0.5\")".into(),
            Type::Function(given) => {
                let inputs: Vec<String> = given.params.iter().map(|(_, of)| self.kind(of)).collect();
                let result = if given.result == Type::Nothing { "None".into() } else { self.kind(&given.result) };
                let errors: Vec<String> = given.fails.iter().filter_map(|fail| if let Fail::Known(id) = fail { self.surface.errors.iter().position(|known| known == id) } else { None }).map(|at| format!("({at}, {})", self.errors[at])).collect();
                format!("_lidra.Given({}, {result}, [{}])", together(&inputs), errors.join(", "))
            }
            Type::Made(id, inside) => {
                let word = if *id == known.option {
                    "Maybe"
                } else if *id == known.list {
                    "List"
                } else if *id == known.set {
                    "Set"
                } else {
                    "Map"
                };
                let inside: Vec<String> = inside.iter().map(|of| self.kind(of)).collect();
                format!("_lidra.{word}({})", inside.join(", "))
            }
            _ => "None".into(),
        };
        let at = self.kinds.iter().position(|kind| *kind == made).unwrap_or_else(|| {
            self.kinds.push(made);
            self.kinds.len() - 1
        });
        format!("_k{at}")
    }

    /// A type as Python's hints write it.
    fn of(&self, of: &Type) -> String {
        let known = &self.world.known;
        if let Some(access) = self.world.access(of) {
            return access.name.into();
        }
        if matches!(of, Type::Made(id, _) if *id == known.json) {
            return "object".into();
        }
        if let Some(name) = self.types.get(of) {
            return name.clone();
        }
        if self.world.said(of).is_some() {
            return if matches!(of, Type::Made(id, _) if *id == known.date) { "_datetime.date".into() } else { "str".into() };
        }
        match of {
            Type::Bool => "bool".into(),
            Type::Text => "str".into(),
            Type::Num(Num::Decimal) => "_decimal.Decimal".into(),
            Type::Num(num) => if num.is_float() { "float" } else { "int" }.into(),
            Type::Nothing => "None".into(),
            Type::Function(given) => format!("_Callable[[{}], {}]", given.params.iter().map(|(_, of)| self.of(of)).collect::<Vec<_>>().join(", "), self.of(&given.result)),
            Type::Made(id, _) if *id == known.bytes => "bytes".into(),
            Type::Made(id, _) if *id == known.duration => "str".into(),
            Type::Made(id, inside) if *id == known.option => format!("{} | None", self.of(&inside[0])),
            Type::Made(id, inside) => {
                let word = if *id == known.list {
                    "list"
                } else if *id == known.set {
                    "set"
                } else {
                    "dict"
                };
                format!("{word}[{}]", inside.iter().map(|of| self.of(of)).collect::<Vec<_>>().join(", "))
            }
            _ => "object".into(),
        }
    }

    /// What a hint does not say about a value.
    fn said(&self, of: &Type) -> Option<String> {
        let known = &self.world.known;
        match of {
            Type::Num(Num::Int) => None,
            Type::Num(num) if num.limits().is_some() => num.limits().map(|(least, most)| format!("a whole number from {least} to {most}")),
            Type::Num(Num::Float32) => Some("a number that a Float32 holds exactly".into()),
            Type::Made(id, _) if *id == known.date => None,
            Type::Made(id, _) if *id == known.duration => Some("a Duration in seconds, such as 90 or 0.5".into()),
            Type::Made(id, _) if *id == known.json => Some("what JSON can hold".into()),
            Type::Made(id, inside) if [known.option, known.list, known.set].contains(id) => self.said(&inside[0]),
            of => self.world.said(of).map(|said| said.what.to_string()),
        }
    }

    fn is_option(&self, of: &Type) -> bool {
        matches!(of, Type::Made(id, _) if *id == self.world.known.option)
    }

    /// Fields, each with its kind.
    fn pairs(&mut self, fields: &[Field], names: &[String]) -> String {
        together(&fields.iter().zip(names).map(|(field, name)| format!("({}, {})", quoted(name), self.kind(&field.of))).collect::<Vec<_>>())
    }

    /// The fields of a dataclass.
    fn fields(&self, fields: &[Field], names: &[String]) -> String {
        let field = |(field, name): (&Field, &String)| {
            let said = self.said(&field.of).map_or(String::new(), |what| described(&[what], "    "));
            format!("    {name}: {}{}\n{said}", self.of(&field.of), if self.is_option(&field.of) { " = None" } else { "" })
        };
        fields.iter().zip(names).map(field).collect()
    }

    fn dataclass(&self, name: &str, about: &[String], fields: &[Field], names: &[String], more: &str) -> String {
        let body = [described(about, "    "), self.fields(fields, names), more.to_string()].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n");
        let how = if fields.len() > 1 { ", kw_only=True" } else { "" };
        format!("\n\n@_dataclass(frozen=True, slots=True{how})\nclass {name}:\n{}", if body.is_empty() { "    pass\n".into() } else { body })
    }

    /// Writes one type, and what its kind knows of it once all types are there.
    // @spec CALLED-031
    fn class(&mut self, of: &Type, at: usize, classes: &mut String, aliases: &mut String, filled: &mut String, offered: &mut Vec<String>) {
        let world = self.world;
        let Type::Made(id, inside) = of else { return };
        if *id == world.known.json {
            return;
        }
        let name = self.types[of].clone();
        let info = &world.types[*id];
        let about = world.about_type(*id);
        let checks = if info.rules.is_empty() { String::new() } else { format!("    def __post_init__(self) -> None:\n        _library.check({at}, _{name}, self)\n") };
        offered.push(name.clone());
        match &info.kind {
            TypeKind::Cases(cases) => {
                let names = self.cases[of].clone();
                if cases.iter().all(|case| case.fields.is_empty()) {
                    let all: String = names.iter().zip(cases).map(|(name, case)| format!("    {name} = {}\n", quoted(&case.name))).collect();
                    let about = described(&about, "    ");
                    let _ = write!(classes, "\n\nclass {name}(_Enum):\n{about}{}{all}\n\n_{name} = _lidra.Names({name})\n", if about.is_empty() { "" } else { "\n" });
                    return;
                }
                let mut all = String::new();
                for (at, case) in names.iter().enumerate() {
                    let fields = world.case_fields(*id, inside, at);
                    let own = field_names(&fields, &[]);
                    *classes += &self.dataclass(case, &[], &fields, &own, "");
                    all += &format!("    ({case}, {}),\n", self.pairs(&fields, &own));
                    offered.push(case.clone());
                }
                let _ = write!(aliases, "\n\n{name} = {}\n{}_{name} = _lidra.Cases({})\n", names.join(" | "), described(&about, ""), quoted(&world.a(of)));
                let _ = write!(filled, "_{name}.all = [\n{all}]\n");
            }
            _ => {
                let fields = match &info.kind {
                    TypeKind::Named(base) => vec![Field { name: "value".into(), of: base.clone() }],
                    _ => world.fields(*id, inside).unwrap_or_default(),
                };
                let names = field_names(&fields, &[]);
                *classes += &self.dataclass(&name, &about, &fields, &names, &checks);
                let _ = write!(classes, "\n\n_{name} = _lidra.Record({name})\n");
                let _ = writeln!(filled, "_{name}.fields = {}", self.pairs(&fields, &names));
            }
        }
    }

    // @spec CALLED-021, CALLED-022
    fn function(&mut self, at: usize, function: &Offered, name: &str) -> String {
        let world = self.world;
        let mut taken = Taken::with(["_library", "_lidra"]);
        let names: Vec<String> = function.params.iter().map(|param| taken.free(kept(snake(input(&param.name))))).collect();
        let hint = |(param, name): (&ParamInfo, &String)| format!("{name}: {}{}", self.of(&param.of), if param.start.is_some() { " = _lidra.LEFT_OUT" } else if self.is_option(&param.of) { " = None" } else { "" });
        let hints: Vec<String> = function.params.iter().zip(&names).map(hint).collect();
        let mut about = function.reasons.clone();
        let mut section = |title: &str, lines: Vec<String>| {
            if !lines.is_empty() {
                about.push(String::new());
                about.push(format!("{title}:"));
                about.extend(lines.into_iter().map(|line| format!("    {line}")));
            }
        };
        section("Args", function.params.iter().zip(&names).filter_map(|(param, name)| self.said(&param.of).map(|what| format!("{name}: {what}"))).collect());
        section("Returns", self.said(&function.result).into_iter().collect());
        section("Raises", function.errors.iter().filter_map(|id| Some(format!("{}: {}", self.errors[self.surface.errors.iter().position(|known| known == id)?], world.meaning(*id)))).collect());
        let inputs: Vec<String> = function.params.iter().zip(&names).map(|(param, name)| format!("({}, {}, {name}{})", quoted(name), self.kind(&param.of), if param.start.is_some() { ", True" } else { "" })).collect();
        let of = self.of(&function.result);
        let inputs = together(&inputs);
        let call = if function.result == Type::Nothing { format!("_library.call({at}, {inputs})") } else { format!("_made: {of} = _library.call({at}, {inputs}, {})\n    return _made", self.kind(&function.result)) };
        let star = if names.len() > 1 { "*, " } else { "" };
        format!("\n\ndef {name}({star}{}) -> {of}:\n{}    {call}\n", hints.join(", "), described(&about, "    "))
    }
}
