//! The package for JavaScript: what offers the library's functions there, and the types
//! that TypeScript reads.

use crate::compiler::check::held::Held;
use super::names::{camel, input, pascal, Taken};
use super::surface::{Offered, Surface};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::collections::HashMap;

/// The library itself, within the package.
pub const BUILT: &str = "library.wasm";
/// The library itself where it is made for one system, within the system's folder.
pub const ADDON: &str = "library.node";

/// Every file that a package may have beside the folders for its systems.
pub const FILES: [&str; 10] = ["package.json", "README.md", "index.d.ts", "index.js", "node.js", "library.js", "lidra.js", "wasm.js", "native.js", BUILT];

/// The words that JavaScript keeps for itself.
const KEPT: &str = "arguments await break case catch class const continue debugger default delete do else enum eval export extends false finally for function if implements import in instanceof interface let new null package private protected public return static super switch this throw true try typeof undefined var void while with yield NaN Infinity";

/// What the package uses itself, by names that a type could have too.
const USED: [&str; 14] = ["LidraBug", "LidraError", "Array", "BigInt", "Error", "Map", "Number", "Object", "Promise", "Set", "String", "Symbol", "Uint8Array", "Json"];

struct Writer<'w> {
    world: &'w World<'w>,
    surface: &'w Surface,
    types: HashMap<Type, String>,
    errors: Vec<String>,
}

fn quoted(text: &str) -> String {
    let mut made = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' | '\\' => made.extend(['\\', letter]),
            '\n' => made += "\\n",
            '\u{2028}' | '\u{2029}' | '\0'..='\u{1f}' | '\u{7f}' => made += &format!("\\u{:04x}", letter as u32),
            _ => made.push(letter),
        }
    }
    made + "\""
}

fn remark(lines: &[String], indent: &str) -> String {
    let lines: Vec<String> = lines.iter().flat_map(|line| line.split('\n')).map(|line| format!(" {}", line.replace("*/", "* /")).trim_end().to_string()).collect();
    match lines.as_slice() {
        [] => String::new(),
        [one] => format!("{indent}/**{one} */\n"),
        lines => format!("{indent}/**\n{}{indent} */\n", lines.iter().map(|line| format!("{indent} *{line}\n")).collect::<String>()),
    }
}

/// A name that a declaration can have.
fn declared(name: String) -> String {
    if KEPT.split(' ').any(|kept| kept == name) { name + "_" } else { name }
}

fn field_names(fields: &[Field], kept: &[&str]) -> Vec<String> {
    let mut taken = Taken::with(kept.iter().copied());
    fields.iter().map(|field| taken.free(camel(&field.name))).collect()
}

/// What an error of JavaScript has already.
const OF_ERRORS: [&str; 4] = ["name", "message", "stack", "cause"];

/// The files of the package that are written for this library, each with its name.
// @spec CALLED-020, CALLED-022, CALLED-023
pub fn write(world: &World, surface: &Surface, consts: &[Held], named: Option<&str>, version: &str, made: &str) -> Result<Vec<(&'static str, String)>, String> {
    let package = quoted(&named.map_or_else(|| super::names::package("js", &surface.name), String::from));
    let (writer, mut taken) = Writer::new(world, surface);
    let functions: Vec<String> = surface.functions.iter().map(|function| taken.free(declared(camel(&function.name)))).collect();
    let native = surface.native().is_some();
    let consts_named: Vec<String> = surface.consts.iter().map(|id| taken.free(declared(camel(&world.consts[*id].name)))).collect();

    let mut code = String::from("import * as lidra from \"./lidra.js\";\n\nexport { LidraBug } from \"./lidra.js\";\n\n");
    let mut types = remark(&writer.top(version), "");
    types += "\n/** A fault in the library, with the words of it. The program that called it can go on. */\nexport class LidraBug extends Error {}\n";
    let mut offered = vec!["LidraBug".to_string()];
    let mut brand = false;

    for access in &surface.access {
        let limits: Vec<(String, &str)> = access.limits.iter().map(|(limit, what)| (camel(limit), *what)).collect();
        let name = access.name;
        code += &format!("export const {name} = lidra.access({}, [{}]);\nconst {name}$ = lidra.handed({name});\n", quoted(name), limits.iter().map(|(limit, _)| quoted(limit)).collect::<Vec<_>>().join(", "));
        types += &format!("\n/** {name} for a call to use{}. */\nexport class {name} {{\n  #private;\n  private constructor();\n  static readonly all: {name};\n", if limits.is_empty() { "" } else { ", all or a part" });
        for start in ["static ", ""] {
            types.extend(limits.iter().map(|(limit, what)| format!("  {start}{limit}({what}: string): {name};\n")));
        }
        types += "}\n";
        offered.push(name.to_string());
    }
    for of in &surface.types {
        let name = &writer.types[of];
        code += &format!("const {name}$ = {};\n", writer.kind_made(of));
        types += &format!("\n{}", writer.type_made(of, name, &mut brand));
    }
    for (at, id) in surface.errors.iter().enumerate() {
        let error = &world.errors[*id];
        let name = &writer.errors[at];
        let names = field_names(&error.fields, &OF_ERRORS);
        let fields: Vec<String> = error.fields.iter().zip(&names).map(|(field, name)| format!("[{}, {}]", quoted(name), writer.kind(&field.of))).collect();
        code += &format!("export const {name} = lidra.error({}, (it) => {}, [{}]);\n", quoted(name), words(&world.why(error.words), &error.fields, &names), fields.join(", "));
        types += &format!("\n{}export class {name} extends Error {{\n", remark(&[world.meaning(*id)], ""));
        let fields = writer.fields(&error.fields, &names, "  ");
        types += &format!("{fields}  constructor({});\n}}\n", if fields.is_empty() { String::new() } else { format!("values: {{\n{}  }}", writer.fields(&error.fields, &names, "    ")) });
        offered.push(name.clone());
    }
    code += &format!("\nconst library = lidra.library([{}]);\nexport const begin = library.begin;\n\n", writer.errors.join(", "));
    let count = surface.functions.len();
    for (at, of) in surface.types.iter().enumerate() {
        if !writer.is_made(of) {
            continue;
        }
        let name = &writer.types[of];
        code += &format!("export const {name} = library.one({}, \"value\", {name}$, {name}$);\n", count + at);
        types += &format!("\n{}export function {name}(value: {}): {name};\n", remark(&writer.about_maker(of), ""), writer.type_unmade(of));
        offered.push(name.clone());
    }
    for (at, (function, name)) in surface.functions.iter().zip(&functions).enumerate() {
        code += &writer.function(at, function, name);
        types += &format!("\n{}export function {}\n", remark(&writer.about(function), ""), writer.function_type(function, name));
        offered.push(name.clone());
    }
    for ((id, name), held) in surface.consts.iter().zip(&consts_named).zip(consts) {
        let of = &world.consts[*id].of;
        let written = writer.literal(of, held).ok_or_else(|| format!("{} cannot be exported to JavaScript, because it has an Int that a number there cannot hold.\n  instead: a Text or a Decimal", world.consts[*id].name))?;
        code += &format!("export const {name} = {written};\n");
        types += &format!("\nexport const {name}: {};\n", writer.of(of));
        offered.push(name.clone());
    }
    if brand {
        types += "\ndeclare const brand: unique symbol;\n";
    }
    if types.contains("Json") {
        types += "\n/** What JSON can hold. */\nexport type Json = null | boolean | number | string | Json[] | { [name: string]: Json };\n";
    }
    let offers = format!("export {{\n  {},\n}} from \"./library.js\";\n", offered.join(",\n  "));
    let (node, others) = if native {
        (format!("import {{ createRequire }} from \"node:module\";\nimport {{ host }} from \"./native.js\";\nimport {{ begin }} from \"./library.js\";\n\nbegin(host(createRequire(import.meta.url), {}));\n\n{offers}", quoted(made)), "")
    } else {
        (format!("import {{ readFileSync }} from \"node:fs\";\nimport {{ host }} from \"./wasm.js\";\nimport {{ begin }} from \"./library.js\";\n\nbegin(host(new WebAssembly.Module(readFileSync(new URL(\"./{BUILT}\", import.meta.url)))));\n\n{offers}"), ",\n    \"default\": \"./index.js\"")
    };
    let about = format!(
        "{{\n  \"name\": {},\n  \"version\": {},\n  \"description\": {},\n  \"type\": \"module\",\n  \"types\": \"./index.d.ts\",\n  \"exports\": {{\n    \"types\": \"./index.d.ts\",\n    \"node\": \"./node.js\"{others}\n  }},\n  \"engines\": {{ \"node\": \">=20\" }}\n}}\n",
        package,
        quoted(version),
        quoted(&surface.goal)
    );
    let mut files = vec![
        ("package.json", about),
        ("README.md", writer.read_me(&offered, &package)),
        ("index.d.ts", types),
        ("node.js", node),
        ("library.js", code),
        ("lidra.js", crate::compiler::output::emit::without_remarks(include_str!("js/lidra.js"))),
    ];
    if native {
        files.push(("native.js", crate::compiler::output::emit::without_remarks(include_str!("js/native.js"))));
    } else {
        files.push(("index.js", format!("import {{ host }} from \"./wasm.js\";\nimport {{ begin }} from \"./library.js\";\n\nconst built = await fetch(new URL(\"./{BUILT}\", import.meta.url));\nif (!built.ok) throw new Error(`{BUILT} could not be loaded: ${{built.status}}`);\nbegin(host(await WebAssembly.compile(await built.arrayBuffer())));\n\n{offers}")));
        files.push(("wasm.js", crate::compiler::output::emit::without_remarks(include_str!("js/wasm.js"))));
    }
    Ok(files)
}

/// What a trial adds to `library.js`: how to send a value of each type through.
// @spec CALLED-010
pub fn tried(world: &World, surface: &Surface) -> String {
    let (writer, _) = Writer::new(world, surface);
    let each: Vec<String> = surface.crossing().enumerate().map(|(at, of)| format!("  library.tried({}, {}),\n", surface.functions.len() + at, writer.kind(of))).collect();
    format!("export {{ LidraError }} from \"./lidra.js\";\nexport const tried = [\n{}];\n", each.concat())
}

/// The message of an error that JavaScript makes, as a template of its own.
fn words(words: &str, fields: &[Field], names: &[String]) -> String {
    let mut made = words.replace('\\', "\\\\").replace('`', "\\`").replace("${", "\\${");
    for (field, name) in fields.iter().zip(names) {
        made = made.replace(&format!("{{{}}}", field.name), &format!("${{it.{name}}}"));
    }
    format!("`{made}`")
}

impl<'w> Writer<'w> {
    /// Gives the names that are taken too.
    fn new(world: &'w World<'w>, surface: &'w Surface) -> (Writer<'w>, Taken) {
        let mut taken = Taken::with(USED.into_iter().chain(surface.access.iter().map(|access| access.name)));
        let errors = surface.errors.iter().map(|id| taken.free(pascal(&world.errors[*id].name))).collect();
        let types = surface.types.iter().map(|of| (of.clone(), taken.free(pascal(&world.name_apart(of))))).collect();
        (Writer { world, surface, types, errors }, taken)
    }

    fn top(&self, version: &str) -> Vec<String> {
        let mut lines = vec![format!("{} {version}. {}", self.surface.name, self.surface.goal)];
        lines.extend(self.surface.reaches.iter().cloned());
        lines
    }

    // @spec CALLED-024
    fn read_me(&self, offered: &[String], package: &str) -> String {
        let mut text = format!("# {}\n\n{}\n\n", self.surface.name, self.surface.goal);
        for line in &self.surface.reaches {
            text += &format!("{line}\n\n");
        }
        text += &format!("```js\nimport {{ {} }} from {};\n```\n\n", offered[1..].join(", "), package);
        text + "`index.d.ts` says what each does, what it is given and the errors that it throws. A fault in the package itself is thrown as a `LidraBug`.\n\n"
            + &match self.surface.native() {
                Some((function, why)) => format!("It runs in Node from version 20 on, on the systems that it has a folder for. It is not for browsers, because `{}` {why}.\n", camel(&function.name)),
                None => "It runs in Node from version 20 on, and in browsers.\n".into(),
            }
    }

    // ---- Types ----

    fn cases_of(&self, of: &Type) -> Option<Vec<(String, Vec<Field>)>> {
        let Type::Made(id, inside) = of else { return None };
        match &self.world.types[*id].kind {
            TypeKind::Cases(cases) => Some(cases.iter().enumerate().map(|(at, case)| (case.name.clone(), self.world.case_fields(*id, inside, at))).collect()),
            _ => None,
        }
    }

    /// Whether JavaScript gets a function that makes a value of this type and checks it.
    fn is_made(&self, of: &Type) -> bool {
        matches!(of, Type::Made(id, _) if matches!(self.world.types[*id].kind, TypeKind::Named(_)) || !self.world.types[*id].rules.is_empty())
    }

    /// What reads and writes a value of this type.
    fn kind(&self, of: &Type) -> String {
        let known = &self.world.known;
        if let Some(access) = self.world.access(of) {
            return format!("{}$", access.name);
        }
        if let Some(name) = self.types.get(of) {
            return format!("{name}$");
        }
        if let Some(said) = self.world.said(of) {
            return format!("lidra.said({})", quoted(said.what));
        }
        match of {
            Type::Bool => "lidra.bool".into(),
            Type::Text => "lidra.text".into(),
            Type::Num(Num::Decimal) => "lidra.said(\"a Decimal such as 2.50\")".into(),
            Type::Num(Num::Int) => "lidra.int".into(),
            Type::Num(Num::UInt64) => "lidra.uint64".into(),
            Type::Num(Num::Float) => "lidra.float".into(),
            Type::Num(Num::Float32) => "lidra.float32".into(),
            Type::Num(num) => {
                let (least, most) = num.limits().unwrap_or_default();
                format!("lidra.whole({}, {least}, {most})", quoted(&a(num.name())))
            }
            Type::Function(given) => {
                let inputs: Vec<String> = given.params.iter().map(|(_, of)| self.kind(of)).collect();
                let result = if given.result == Type::Nothing { "undefined".into() } else { self.kind(&given.result) };
                let errors: Vec<String> = given.fails.iter().filter_map(|fail| if let Fail::Known(id) = fail { self.surface.errors.iter().position(|known| known == id) } else { None }).map(|at| format!("[{at}, {}]", self.errors[at])).collect();
                format!("lidra.given([{}], {result}, [{}])", inputs.join(", "), errors.join(", "))
            }
            Type::Made(id, _) if *id == known.bytes => "lidra.bytes".into(),
            Type::Made(id, _) if *id == known.duration => "lidra.said(\"a Duration in seconds, such as 90 or 0.5\")".into(),
            Type::Made(id, inside) => {
                let word = if *id == known.option {
                    "option"
                } else if *id == known.list {
                    "list"
                } else if *id == known.set {
                    "set"
                } else {
                    "map"
                };
                format!("lidra.{word}({})", inside.iter().map(|of| self.kind(of)).collect::<Vec<_>>().join(", "))
            }
            _ => "undefined".into(),
        }
    }

    fn kind_fields(&self, fields: &[Field], kept: &[&str]) -> String {
        let all: Vec<String> = fields.iter().zip(field_names(fields, kept)).map(|(field, name)| format!("[{}, {}]", quoted(&name), self.kind(&field.of))).collect();
        format!("[{}]", all.join(", "))
    }

    /// The kind of a type with a name, which may use some that are made after it.
    fn kind_made(&self, of: &Type) -> String {
        let Type::Made(id, inside) = of else { return String::new() };
        let info = &self.world.types[*id];
        if *id == self.world.known.json {
            return "lidra.json".into();
        }
        if let TypeKind::Named(base) = &info.kind {
            return format!("lidra.named(() => {})", self.kind(base));
        }
        let name = quoted(&self.world.a(of));
        if let Some(cases) = self.cases_of(of) {
            if cases.iter().all(|(_, fields)| fields.is_empty()) {
                return format!("lidra.names({name}, [{}])", cases.iter().map(|(name, _)| quoted(name)).collect::<Vec<_>>().join(", "));
            }
            let cases: Vec<String> = cases.iter().map(|(name, fields)| format!("  [{}, {}],\n", quoted(name), self.kind_fields(fields, &["kind"]))).collect();
            return format!("lidra.cases({name}, () => [\n{}])", cases.concat());
        }
        format!("lidra.record({name}, () => {})", self.kind_fields(&self.world.fields(*id, inside).unwrap_or_default(), &[]))
    }

    /// A type as TypeScript writes it.
    fn of(&self, of: &Type) -> String {
        let known = &self.world.known;
        if let Some(access) = self.world.access(of) {
            return access.name.into();
        }
        if let Some(name) = self.types.get(of) {
            return if matches!(of, Type::Made(id, _) if *id == known.json) { "Json".into() } else { name.clone() };
        }
        if self.world.said(of).is_some() {
            return "string".into();
        }
        match of {
            Type::Bool => "boolean".into(),
            Type::Text | Type::Num(Num::Decimal) => "string".into(),
            Type::Num(Num::UInt64) => "bigint".into(),
            Type::Num(_) => "number".into(),
            Type::Nothing => "void".into(),
            Type::Function(given) => {
                let mut taken = Taken::default();
                let params: Vec<String> = given.params.iter().enumerate().map(|(at, (name, of))| format!("{}: {}", taken.free(declared(if name.is_empty() { format!("value{}", at + 1) } else { camel(name) })), self.of(of))).collect();
                format!("({}) => {}", params.join(", "), self.of(&given.result))
            }
            Type::Made(id, _) if *id == known.bytes => "Uint8Array".into(),
            Type::Made(id, _) if *id == known.duration => "string".into(),
            Type::Made(id, inside) if *id == known.option => format!("{} | null", self.of(&inside[0])),
            Type::Made(id, inside) if *id == known.list => {
                let inner = self.of(&inside[0]);
                if inner.contains(" | ") { format!("({inner})[]") } else { format!("{inner}[]") }
            }
            Type::Made(id, inside) => format!("{}<{}>", if *id == known.set { "Set" } else { "Map" }, inside.iter().map(|of| self.of(of)).collect::<Vec<_>>().join(", ")),
            _ => "never".into(),
        }
    }

    /// What a text stands for, where it is no `Text` in Lidra.
    fn said(&self, of: &Type) -> Option<String> {
        let known = &self.world.known;
        match of {
            Type::Num(Num::Decimal) => Some("a Decimal such as \"2.50\"".into()),
            Type::Num(Num::Int) => None,
            Type::Num(num) if num.limits().is_some() => num.limits().map(|(least, most)| format!("a whole number from {least} to {most}")),
            Type::Num(Num::Float32) => Some("a number that a Float32 holds exactly".into()),
            Type::Made(id, _) if *id == known.duration => Some("a Duration in seconds, such as \"90\" or \"0.5\"".into()),
            Type::Made(id, inside) if *id == known.option || *id == known.list || *id == known.set => self.said(&inside[0]),
            of => self.world.said(of).map(|said| said.what.to_string()),
        }
    }

    fn is_option(&self, of: &Type) -> bool {
        match of {
            Type::Made(id, _) if *id == self.world.known.option => true,
            Type::Made(id, _) => matches!(&self.world.types[*id].kind, TypeKind::Named(base) if self.is_option(base)),
            _ => false,
        }
    }

    fn fields(&self, fields: &[Field], names: &[String], indent: &str) -> String {
        let field = |(field, name): (&Field, &String)| {
            let said: Vec<String> = self.said(&field.of).into_iter().collect();
            format!("{}{indent}{name}{}: {};\n", remark(&said, indent), if self.is_option(&field.of) { "?" } else { "" }, self.of(&field.of))
        };
        fields.iter().zip(names).map(field).collect()
    }

    /// What a type with a name looks like without the name.
    fn type_unmade(&self, of: &Type) -> String {
        match of {
            Type::Made(id, _) => match &self.world.types[*id].kind {
                TypeKind::Named(base) => self.of(base),
                _ => self.of(of),
            },
            of => self.of(of),
        }
    }

    fn type_made(&self, of: &Type, name: &str, brand: &mut bool) -> String {
        let Type::Made(id, inside) = of else { return String::new() };
        if *id == self.world.known.json {
            return String::new();
        }
        let about = remark(&self.world.about_type(*id), "");
        if let TypeKind::Named(base) = &self.world.types[*id].kind {
            *brand = true;
            let base = self.of(base);
            return format!("{about}export type {name} = {} & {{ readonly [brand]: {} }};\n", if base.contains(' ') { format!("({base})") } else { base }, quoted(name));
        }
        if let Some(cases) = self.cases_of(of) {
            if cases.iter().all(|(_, fields)| fields.is_empty()) {
                return format!("{about}export type {name} = {};\n", cases.iter().map(|(name, _)| quoted(name)).collect::<Vec<_>>().join(" | "));
            }
            let cases: Vec<String> = cases
                .iter()
                .map(|(name, fields)| match fields.as_slice() {
                    [] => format!("  | {{ kind: {} }}", quoted(name)),
                    fields => format!("  | {{\n      kind: {};\n{}    }}", quoted(name), self.fields(fields, &field_names(fields, &["kind"]), "      ")),
                })
                .collect();
            return format!("{about}export type {name} =\n{};\n", cases.join("\n"));
        }
        let fields = self.world.fields(*id, inside).unwrap_or_default();
        format!("{about}export interface {name} {{\n{}}}\n", self.fields(&fields, &field_names(&fields, &[]), "  "))
    }

    // ---- Functions ----

    fn throws(&self, errors: impl Iterator<Item = ErrorId>) -> Vec<String> {
        errors.filter_map(|id| self.surface.errors.iter().position(|known| *known == id).map(|at| format!("@throws {{{}}} {}", self.errors[at], self.world.meaning(id)))).collect()
    }

    fn about_maker(&self, of: &Type) -> Vec<String> {
        let Type::Made(id, _) = of else { return vec![] };
        let info = &self.world.types[*id];
        let mut lines = vec![if info.rules.is_empty() { format!("Makes {}.", self.world.a(of)) } else { format!("Makes {}, whose rules it has to keep.", self.world.a(of)) }];
        lines.extend(self.throws(info.rules.iter().map(|rule| rule.error)));
        lines
    }

    // @spec CALLED-022
    fn about(&self, function: &Offered) -> Vec<String> {
        let mut lines = function.reasons.clone();
        if let ([param], Some(said)) = (function.params.as_slice(), function.params.first().and_then(|param| self.said(&param.of))) {
            lines.push(format!("@param {} {said}", declared(camel(input(&param.name)))));
        }
        lines.extend(self.said(&function.result).map(|said| format!("@returns {said}")));
        lines.extend(self.throws(function.errors.iter().copied()));
        lines
    }

    fn param_names(function: &Offered) -> Vec<String> {
        let mut taken = Taken::default();
        function.params.iter().map(|param| taken.free(camel(input(&param.name)))).collect()
    }

    fn function(&self, at: usize, function: &Offered, name: &str) -> String {
        let names = Self::param_names(function);
        let result = if function.result == Type::Nothing { "undefined".to_string() } else { self.kind(&function.result) };
        // @spec CALLED-051
        let library = if function.outside.is_some() { "library.later" } else { "library" };
        match function.params.as_slice() {
            [] => format!("export const {name} = {library}.one({at}, \"\", undefined, {result});\n"),
            [param] => format!("export const {name} = {library}.one({at}, {}, {}, {result}{});\n", quoted(&names[0]), self.kind(&param.of), if param.start.is_some() { ", true" } else { "" }),
            params => {
                let inputs: Vec<String> = params.iter().zip(&names).map(|(param, name)| format!("  [{}, {}{}],\n", quoted(name), self.kind(&param.of), if param.start.is_some() { ", true" } else { "" })).collect();
                format!("export const {name} = {library}.many({at}, {}, [\n{}], {result});\n", quoted(name), inputs.concat())
            }
        }
    }

    fn function_type(&self, function: &Offered, name: &str) -> String {
        let names = Self::param_names(function);
        let may_go = |param: &ParamInfo| if param.start.is_some() || self.is_option(&param.of) { "?" } else { "" };
        let given = match function.params.as_slice() {
            [] => String::new(),
            [param] => format!("{}{}: {}", declared(names[0].clone()), may_go(param), self.of(&param.of)),
            params => {
                let inputs = params.iter().zip(&names).map(|(param, name)| {
                    let said: Vec<String> = self.said(&param.of).into_iter().collect();
                    format!("{}  {name}{}: {};\n", remark(&said, "  "), may_go(param), self.of(&param.of))
                });
                format!("inputs: {{\n{}}}", inputs.collect::<String>())
            }
        };
        let result = self.of(&function.result);
        if function.outside.is_some() { format!("{name}({given}): Promise<{result}>;") } else { format!("{name}({given}): {result};") }
    }

    // ---- Constants ----

    /// A value as JavaScript writes it, or nothing if it has a number that is lost there.
    fn literal(&self, of: &Type, held: &Held) -> Option<String> {
        let world = self.world;
        if let Type::Made(id, _) = of {
            if let (TypeKind::Named(base), None) = (&world.types[*id].kind, world.said(of)) {
                return self.literal(base, held);
            }
            if *id == world.known.json {
                return self.json(held);
            }
        }
        let fields = |fields: &[Field], items: &[Held], kept: &[&str]| -> Option<Vec<String>> {
            let written = fields.iter().zip(items).zip(field_names(fields, kept)).filter(|((_, held), _)| **held != Held::None);
            written.map(|((field, held), name)| Some(format!("{name}: {}", self.literal(&field.of, held)?))).collect()
        };
        Some(match (held, of) {
            (Held::Bool(it), _) => it.to_string(),
            (Held::Whole(it), Type::Num(Num::UInt64)) => format!("{it}n"),
            (Held::Whole(it), _) if it.abs() > (1 << 53) - 1 => return None,
            (Held::Whole(it), _) => it.to_string(),
            (Held::Float(it), _) => match it {
                it if it.is_nan() => "NaN".into(),
                it if it.is_infinite() => if *it > 0.0 { "Infinity" } else { "-Infinity" }.into(),
                it => format!("{it:?}"),
            },
            (Held::Text(it), Type::Made(id, _)) if *id == world.known.bytes => format!("Uint8Array.of({})", it.iter().map(u8::to_string).collect::<Vec<_>>().join(", ")),
            (Held::Text(it), _) => quoted(&String::from_utf8_lossy(it)),
            (Held::None, _) => "null".into(),
            (Held::Some(it), Type::Made(_, inside)) => self.literal(&inside[0], it)?,
            (Held::List(items), Type::Made(id, inside)) => {
                let all = items.iter().map(|item| self.literal(&inside[0], item)).collect::<Option<Vec<_>>>()?.join(", ");
                if *id == world.known.set { format!("new Set([{all}])") } else { format!("[{all}]") }
            }
            (Held::Map(items), Type::Made(_, inside)) => {
                let all = items.iter().map(|(key, value)| Some(format!("[{}, {}]", self.literal(&inside[0], key)?, self.literal(&inside[1], value)?))).collect::<Option<Vec<_>>>()?;
                format!("new Map([{}])", all.join(", "))
            }
            (Held::Fields(items), Type::Made(id, inside)) => format!("{{ {} }}", fields(&world.fields(*id, inside)?, items, &[])?.join(", ")),
            (Held::Case(at, items), of) => {
                let cases = self.cases_of(of)?;
                if cases.iter().all(|(_, fields)| fields.is_empty()) {
                    return Some(quoted(&cases[*at].0));
                }
                let mut all = vec![format!("kind: {}", quoted(&cases[*at].0))];
                all.extend(fields(&cases[*at].1, items, &["kind"])?);
                format!("{{ {} }}", all.join(", "))
            }
            _ => return None,
        })
    }

    fn json(&self, held: &Held) -> Option<String> {
        let Held::Case(_, items) = held else { return None };
        Some(match items.as_slice() {
            [] => "null".into(),
            [Held::Bool(it)] => it.to_string(),
            [Held::Text(it)] if matches!(held, Held::Case(2, _)) => String::from_utf8_lossy(it).into(),
            [Held::Text(it)] => quoted(&String::from_utf8_lossy(it)),
            [Held::List(items)] => format!("[{}]", items.iter().map(|item| self.json(item)).collect::<Option<Vec<_>>>()?.join(", ")),
            [Held::Map(items)] => {
                let all = items.iter().map(|(key, value)| if let Held::Text(key) = key { Some(format!("[{}]: {}", quoted(&String::from_utf8_lossy(key)), self.json(value)?)) } else { None }).collect::<Option<Vec<_>>>()?;
                format!("{{ {} }}", all.join(", "))
            }
            _ => return None,
        })
    }
}
