//! The package for C: a header, and what stands between its types and the library's bytes.

use crate::compiler::check::held::Held;
use super::names::{input, snake, Taken};
use super::surface::{Access, Offered, Surface};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

/// The words that C or C++ keeps for itself.
const KEPT: &str = "alignas alignof and and_eq asm atomic auto bitand bitor bool break case catch char class compl concept const consteval constexpr constinit continue co_await co_return co_yield decltype default delete do double dynamic_cast else enum explicit export extern false float for friend goto if inline int long mutable namespace new noexcept not not_eq nullptr operator or or_eq private protected public register reinterpret_cast requires restrict return short signed sizeof static static_assert static_cast struct switch template this thread_local throw true try typedef typeid typename union unsigned using virtual void volatile wchar_t while xor xor_eq linux unix errno stdin stdout stderr";

pub struct Written {
    pub header: String,
    /// The C between the header and the library, which goes with it.
    pub layer: String,
    /// A program that ends with the layer, and sends values through it and back.
    pub trial: String,
}

struct Def {
    text: String,
    /// The types that have to be written in full before it.
    needs: Vec<String>,
    is_struct: bool,
}

struct Writer<'w> {
    world: &'w World<'w>,
    surface: &'w Surface,
    /// What every name starts with, in small letters and in large ones.
    start: String,
    big: String,
    taken: Taken,
    taken_big: Taken,
    named: HashMap<Type, String>,
    defs: HashMap<String, Def>,
    order: Vec<String>,
    /// The functions of the layer that write and read one type.
    ways: String,
    heads: String,
    has_ways: HashSet<String>,
    /// The constants of each type with cases, and the names of the parts that hold their fields.
    cases: HashMap<Type, Vec<(String, String)>>,
    errors: Vec<(String, String)>,
}

fn plain_name(name: &str) -> String {
    let name = snake(name);
    if KEPT.split(' ').any(|kept| kept == name) { name + "_" } else { name }
}

/// Field names, none twice.
fn field_names(fields: &[Field]) -> Vec<String> {
    let mut taken = Taken::default();
    fields.iter().map(|field| taken.free(plain_name(&field.name))).collect()
}

fn comment(lines: &[String], indent: &str) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = lines.iter().map(|line| line.replace("*/", "* /").replace("/*", "/ *")).collect();
    format!("{indent}/* {} */\n", lines.join(&format!("\n{indent}   ")).replace(&format!("\n{indent}   \n"), "\n\n"))
}

/// The names of a kind of access and of what makes it.
fn access_names(access: Access) -> Vec<String> {
    let name = snake(access.name);
    let limits = access.limits.iter().map(|(limit, _)| format!("{name}_{limit}"));
    [name.clone(), format!("{name}_all")].into_iter().chain(limits).collect()
}

/// Writes the header and the layer.
// @spec CALLED-020, CALLED-022, CALLED-023
pub fn write(world: &World, surface: &Surface, start: &str, core: &str, consts: &[Held], version: &str) -> Written {
    let start = start.to_string();
    let mut taken = Taken::with(["text", "bytes", "error", "error_kind", "free", "text_of", "version"]);
    // What access is made with keeps its names, whatever the library calls its own.
    let kept: Vec<String> = surface.access.iter().flat_map(|access| access_names(*access)).collect();
    kept.into_iter().for_each(|name| drop(taken.free(name)));
    let functions: Vec<String> = surface.functions.iter().map(|function| taken.free(snake(&function.name))).collect();
    let consts_named: Vec<String> = surface.consts.iter().map(|id| taken.free(snake(&world.consts[*id].name))).collect();
    let mut writer = Writer { world, surface, big: start.to_uppercase(), start, taken, taken_big: Taken::with(["BUG", "H", "API"]), named: HashMap::new(), defs: HashMap::new(), order: vec![], ways: String::new(), heads: String::new(), has_ways: HashSet::new(), cases: HashMap::new(), errors: vec![] };
    for id in &surface.errors {
        let name = &world.errors[*id].name;
        let big = writer.taken_big.free(snake(name).to_uppercase());
        writer.errors.push((format!("{}_{big}", writer.big), plain_name(&snake(name))));
    }
    // Those with a name take it before what is made for a list of them.
    for of in &surface.types {
        writer.name(of);
    }
    for of in &surface.types {
        writer.ways_of(of);
    }
    let errors = writer.error_type();
    let mut declared = String::new();
    let mut bodies = String::new();
    for (at, (function, name)) in surface.functions.iter().zip(&functions).enumerate() {
        let (head, body) = writer.function(at, function, name);
        declared += &(comment(&writer.about(function), "") + &head + ";\n\n");
        bodies += &format!("{head} {{\n{body}}}\n\n");
    }
    let mut data = String::new();
    for ((id, name), held) in surface.consts.iter().zip(&consts_named).zip(consts) {
        let info = &world.consts[*id];
        let of = writer.of(&info.of);
        let written = writer.literal(&info.of, held, true);
        declared += &format!("extern {}_API {}{}_{name};\n\n", writer.big, constant(&of), writer.start);
        data += &format!("{}{}_{name} = {written};\n", constant(&of), writer.start);
    }
    let running = writer.running(core);
    let trial = writer.trial();
    let Writer { start, big, .. } = &writer;
    let guard = format!("{big}_H");
    let mut header = comment(&writer.top(version), "");
    let _ = write!(header, "#ifndef {guard}\n#define {guard}\n\n#include <stdbool.h>\n#include <stdint.h>\n#include <string.h>\n\n#if defined _WIN32 && defined {big}_LOADED\n#define {big}_API __declspec(dllimport)\n#elif defined __GNUC__\n#define {big}_API __attribute__((visibility(\"default\")))\n#else\n#define {big}_API\n#endif\n\n#ifdef __cplusplus\nextern \"C\" {{\n#endif\n\n");
    let _ = write!(header, "/* UTF-8 letters, and how many bytes they are. What a call gives has a zero after them. */\ntypedef struct {start}_text {{ const char *at; int64_t size; }} {start}_text;\nstatic inline {start}_text {start}_text_of(const char *letters) {{\n  {start}_text it = {{letters, (int64_t)strlen(letters)}};\n  return it;\n}}\n\ntypedef struct {start}_bytes {{ const uint8_t *at; int64_t count; }} {start}_bytes;\n\n");
    header += &writer.access();
    header += &writer.types();
    header += &errors;
    let _ = write!(header, "/* Lets go of what a call gave: a result that is a pointer, or an error. */\n{big}_API void {start}_free(const void *it);\n\n{declared}#ifdef __cplusplus\n}}\n#endif\n\n#endif\n");
    let layer = format!("#include \"{start}.h\"\n{}\n{}{}{data}{}{bodies}", include_str!("layer.c"), writer.heads, writer.ways, running);
    Written { header, layer, trial }
}

/// The start of what declares a constant of this type.
fn constant(of: &str) -> String {
    if of.ends_with('*') { format!("{of}const ") } else { format!("const {of} ") }
}

impl Writer<'_> {
    fn top(&self, version: &str) -> Vec<String> {
        let mut lines = vec![format!("{} {version}. {}", self.surface.name, self.surface.goal)];
        lines.push(String::new());
        lines.push("A call gives NULL when it worked, and otherwise an error, whose kind says which.".into());
        lines.push(format!("A result that is a pointer, and an error, last until {}_free. What a call is given is", self.start));
        lines.push("copied, so it can change or go as soon as the call is over.".into());
        for line in &self.surface.reaches {
            lines.push(line.clone());
        }
        lines
    }

    // ---- Access ----

    // @spec CALLED-050
    fn access(&self) -> String {
        let start = &self.start;
        let mut text = String::new();
        for access in &self.surface.access {
            let (all, name) = (snake(access.name), access.name);
            let own = format!("{start}_{all}");
            let mut ways = vec![format!("{own}_all()")];
            ways.extend(access.limits.iter().map(|(limit, what)| format!("{own}_{limit}({what})")));
            let last = ways.pop().unwrap_or_default();
            text += &comment(&[format!("{name} for a call to use: {}{last}.", if ways.is_empty() { String::new() } else { format!("{} or ", ways.join(", ")) })], "");
            let _ = write!(text, "typedef struct {own} {{ int how; {start}_text name; }} {own};\nstatic inline {own} {own}_all(void) {{\n  {own} it = {{1, {{\"\", 0}}}};\n  return it;\n}}\n");
            for (at, (limit, what)) in access.limits.iter().enumerate() {
                let _ = write!(text, "static inline {own} {own}_{limit}(const char *{what}) {{\n  {own} it = {{{}, {start}_text_of({what})}};\n  return it;\n}}\n", at + 2);
            }
            text += "\n";
        }
        text
    }

    // ---- Types ----

    /// The name of a record or a type with cases or a base, which is made once.
    fn name(&mut self, of: &Type) -> String {
        if let Some(name) = self.named.get(of) {
            return name.clone();
        }
        let name = format!("{}_{}", self.start, self.taken.free(snake(&self.world.name_apart(of))));
        self.named.insert(of.clone(), name.clone());
        name
    }

    /// A type as C writes it, once it is defined.
    fn of(&mut self, of: &Type) -> String {
        let world = self.world;
        let known = &world.known;
        let text = format!("{}_text", self.start);
        if world.said(of).is_some() {
            return text;
        }
        match of {
            Type::Bool => "bool".into(),
            Type::Num(num) => match num {
                Num::Int => "int64_t",
                Num::Int8 => "int8_t",
                Num::Int16 => "int16_t",
                Num::Int32 => "int32_t",
                Num::UInt8 => "uint8_t",
                Num::UInt16 => "uint16_t",
                Num::UInt32 => "uint32_t",
                Num::UInt64 => "uint64_t",
                Num::Float => "double",
                Num::Float32 => "float",
                Num::Decimal => return text,
            }
            .into(),
            Type::Text => text,
            Type::Made(id, _) if *id == known.duration => text,
            Type::Made(id, _) if *id == known.bytes => format!("{}_bytes", self.start),
            Type::Made(id, inside) if *id == known.option => format!("const {} *", self.of(&inside[0])),
            Type::Made(id, inside) if [known.list, known.map, known.set].contains(id) => {
                let (key, value) = (self.of(&inside[0]), inside.get(1).map(|of| self.of(of)));
                let word = self.word(&key);
                let Some(value) = value else {
                    let name = format!("{}_{word}_{}", self.start, if *id == known.set { "set" } else { "list" });
                    return self.define(name.clone(), |_| format!("struct {name} {{ {}at; int64_t count; }};\n", pointer(&key)), &[], std::slice::from_ref(&key));
                };
                let name = format!("{}_{word}_{}_map", self.start, self.word(&value));
                let entry = format!("{}_{word}_{}_entry", self.start, self.word(&value));
                self.define(entry.clone(), |_| format!("struct {entry} {{ {}key; {}value; }};\n", spaced(&key), spaced(&value)), &[key.clone(), value.clone()], &[]);
                self.define(name.clone(), |_| format!("struct {name} {{ const {entry} *at; int64_t count; }};\n"), &[], std::slice::from_ref(&entry))
            }
            Type::Made(..) => self.named_type(of),
            _ => "void".into(),
        }
    }

    /// What a type in C is called within the name of another.
    fn word(&self, c: &str) -> String {
        if let Some(inner) = c.strip_prefix("const ").and_then(|c| c.strip_suffix(" *")) {
            return format!("maybe_{}", self.word(inner));
        }
        match c {
            "int64_t" => "int".into(),
            "double" => "float".into(),
            "float" => "float32".into(),
            c => c.strip_prefix(&format!("{}_", self.start)).unwrap_or(c).trim_end_matches("_t").to_string(),
        }
    }

    /// Writes a struct once. It holds the first types themselves, and points to the others.
    fn define(&mut self, name: String, text: impl FnOnce(&mut Self) -> String, holds: &[String], points: &[String]) -> String {
        if !self.defs.contains_key(&name) {
            let text = text(self);
            let mut needs = Vec::new();
            for c in holds {
                self.need(c, true, &mut needs);
            }
            for c in points {
                self.need(c, false, &mut needs);
            }
            self.defs.insert(name.clone(), Def { text, needs, is_struct: true });
            self.order.push(name.clone());
        }
        name
    }

    fn need(&self, c: &str, whole: bool, needs: &mut Vec<String>) {
        match c.strip_prefix("const ").and_then(|c| c.strip_suffix(" *")) {
            Some(inner) => self.need(inner, false, needs),
            None => needs.push(if whole { c.to_string() } else { format!("*{c}") }),
        }
    }

    fn named_type(&mut self, of: &Type) -> String {
        let name = self.name(of);
        if self.defs.contains_key(&name) {
            return name;
        }
        // It may hold others of its own kind, so it is there before what it holds is.
        self.defs.insert(name.clone(), Def { text: String::new(), needs: vec![], is_struct: true });
        let world = self.world;
        let Type::Made(id, inside) = of else { return name };
        let about = comment(&world.about_type(*id), "");
        let mut needs = Vec::new();
        let mut is_struct = true;
        let text = match &world.types[*id].kind {
            TypeKind::Named(base) => {
                let base = self.of(base);
                self.need(&base, true, &mut needs);
                is_struct = false;
                format!("{about}typedef {}{name};\n", spaced(&base))
            }
            TypeKind::Record(fields) => {
                let fields = world.fill_fields(*id, inside, fields);
                let fields = self.fields(of, &fields, "  ", &mut needs);
                format!("{about}struct {name} {{\n{}}};\n", if fields.is_empty() { "  char none;\n".into() } else { fields })
            }
            TypeKind::Cases(cases) => {
                let start = name.to_uppercase()[self.big.len() + 1..].to_string();
                let mut parts = Taken::with(["kind"]);
                let names: Vec<(String, String)> = cases.iter().map(|case| (format!("{}_{}", self.big, self.taken_big.free(format!("{start}_{}", snake(&case.name).to_uppercase()))), parts.free(plain_name(&case.name)))).collect();
                self.cases.insert(of.clone(), names.clone());
                let kinds = names.iter().map(|(big, _)| big.as_str()).collect::<Vec<_>>().join(", ");
                if cases.iter().all(|case| case.fields.is_empty()) {
                    is_struct = false;
                    format!("{about}typedef enum {{ {kinds} }} {name};\n")
                } else {
                    let mut text = format!("{about}struct {name} {{\n  enum {{ {kinds} }} kind;\n  union {{\n");
                    for (at, (_, part)) in names.iter().enumerate() {
                        let fields = world.case_fields(*id, inside, at);
                        if !fields.is_empty() {
                            text += &format!("    struct {{\n{}    }} {part};\n", self.fields(of, &fields, "      ", &mut needs));
                        }
                    }
                    text + "  };\n};\n"
                }
            }
            TypeKind::Native => String::new(),
        };
        self.defs.insert(name.clone(), Def { text, needs, is_struct });
        self.order.push(name.clone());
        name
    }

    fn fields(&mut self, owner: &Type, fields: &[Field], indent: &str, needs: &mut Vec<String>) -> String {
        let names = field_names(fields);
        let mut text = String::new();
        for (field, name) in fields.iter().zip(names) {
            let mut c = self.of(&field.of);
            if self.is_boxed(owner, &field.of) {
                c = format!("const {c} *");
            }
            self.need(&c, true, needs);
            let said = self.said(&field.of).map_or(String::new(), |what| format!(" /* {what} */"));
            let _ = writeln!(text, "{indent}{}{name};{said}", spaced(&c));
        }
        text
    }

    /// What a text stands for, where it is no `Text` in Lidra.
    fn said(&self, of: &Type) -> Option<String> {
        let known = &self.world.known;
        match of {
            Type::Num(Num::Decimal) => Some("a Decimal such as 2.50".into()),
            Type::Made(id, _) if *id == known.duration => Some("a Duration in seconds, such as 90 or 0.5".into()),
            Type::Made(id, inside) if *id == known.option => self.said(&inside[0]),
            of => self.world.said(of).map(|said| said.what.to_string()),
        }
    }

    /// Whether a field would hold its owner itself, so that it has to be a pointer.
    fn is_boxed(&self, owner: &Type, of: &Type) -> bool {
        let known = &self.world.known;
        let mut seen = HashSet::new();
        let mut waiting = vec![of.clone()];
        while let Some(of) = waiting.pop() {
            if of == *owner {
                return true;
            }
            if matches!(&of, Type::Made(id, _) if ![known.option, known.list, known.map, known.set].contains(id)) && seen.insert(of.clone()) {
                waiting.extend(self.world.parts_of(&of));
            }
        }
        false
    }

    /// All types, each after what it needs.
    fn types(&self) -> String {
        let mut text = String::new();
        for name in self.order.iter().filter(|name| self.defs[*name].is_struct) {
            let _ = writeln!(text, "typedef struct {name} {name};");
        }
        let mut done = HashSet::new();
        fn write(writer: &Writer, name: &str, done: &mut HashSet<String>, text: &mut String) {
            let Some(def) = writer.defs.get(name) else { return };
            if !done.insert(name.to_string()) {
                return;
            }
            for need in &def.needs {
                match need.strip_prefix('*') {
                    Some(name) if writer.defs.get(name).is_some_and(|def| def.is_struct) => {}
                    Some(name) => write(writer, name, done, text),
                    // A name for a struct is no use to who holds one until the struct is there.
                    None => write(writer, need, done, text),
                }
            }
            *text += &format!("\n{}", def.text);
        }
        for name in &self.order {
            write(self, name, &mut done, &mut text);
        }
        text + "\n"
    }

    fn error_type(&mut self) -> String {
        let world = self.world;
        let (start, big) = (self.start.clone(), self.big.clone());
        let mut kinds = format!("  /* A fault in the library, or a value that it cannot be given. */\n  {big}_BUG");
        let mut parts = String::new();
        for (at, id) in self.surface.errors.iter().enumerate() {
            let error = &world.errors[*id];
            let (kind, part) = self.errors[at].clone();
            let _ = write!(kinds, ",\n{}  {kind}", comment(&[world.meaning(*id)], "  "));
            if !error.fields.is_empty() {
                let mut unused = Vec::new();
                let fields = self.fields(&Type::Error(*id), &error.fields, "      ", &mut unused);
                let _ = write!(parts, "    struct {{\n{fields}    }} {part};\n");
            }
        }
        if !parts.is_empty() {
            parts = format!("  /* The values of an error, under its name. */\n  union {{\n{parts}  }};\n");
        }
        format!("typedef enum {start}_error_kind {{\n{kinds}\n}} {start}_error_kind;\n\ntypedef struct {start}_error {{\n  {start}_error_kind kind;\n  const char *message;\n{parts}}} {start}_error;\n\n")
    }

    // ---- Writing and reading one type ----

    /// The type that says what a value looks like in C: what a named type is made from.
    fn base<'t>(&self, of: &'t Type) -> std::borrow::Cow<'t, Type> {
        let mut of = std::borrow::Cow::Borrowed(of);
        while let Type::Made(id, _) = of.as_ref() {
            match &self.world.types[*id].kind {
                TypeKind::Named(base) if self.world.said(of.as_ref()).is_none() => of = std::borrow::Cow::Owned(base.clone()),
                _ => break,
            }
        }
        of
    }

    /// Whether a value is a number, a `bool` or a plain `enum`.
    fn is_small(&mut self, of: &Type) -> bool {
        let of = self.base(of).into_owned();
        match &of {
            Type::Bool => true,
            Type::Num(num) => *num != Num::Decimal,
            Type::Made(id, _) => self.is_enum(*id),
            _ => false,
        }
    }

    fn is_enum(&self, id: TypeId) -> bool {
        matches!(&self.world.types[id].kind, TypeKind::Cases(cases) if id != self.world.known.option && cases.iter().all(|case| case.fields.is_empty()))
    }

    fn put(&mut self, of: &Type, place: &str) -> String {
        let of = self.base(of).into_owned();
        let known = &self.world.known;
        if self.world.said(&of).is_some() {
            return format!("lidra_put_text(to, {place}.at, {place}.size);");
        }
        match &of {
            Type::Bool => format!("lidra_put_byte(to, {place});"),
            Type::Text | Type::Num(Num::Decimal) => format!("lidra_put_text(to, {place}.at, {place}.size);"),
            Type::Num(num) if num.is_float() => format!("lidra_put_float(to, {place});"),
            Type::Num(_) => format!("lidra_put_int(to, (int64_t){place});"),
            Type::Made(id, _) if *id == known.bytes => format!("lidra_put_text(to, {place}.at, {place}.count);"),
            Type::Made(id, inside) if *id == known.option => {
                let inner = self.put(&inside[0], &format!("(*{place})"));
                format!("lidra_put_byte(to, {place} != 0);\n  if ({place}) {{ {inner} }}")
            }
            Type::Made(id, _) if self.is_enum(*id) => format!("lidra_put_count(to, (int64_t){place});"),
            of => format!("put_{}(to, &{place});", self.ways_of(of)),
        }
    }

    fn take(&mut self, of: &Type, place: &str) -> String {
        let of = self.base(of).into_owned();
        let known = &self.world.known;
        if self.world.said(&of).is_some() {
            return format!("{place}.at = lidra_take_letters(from, &{place}.size);");
        }
        match &of {
            Type::Bool => format!("{place} = lidra_take_byte(from);"),
            Type::Text | Type::Num(Num::Decimal) => format!("{place}.at = lidra_take_letters(from, &{place}.size);"),
            Type::Num(num) if num.is_float() => format!("{place} = lidra_take_float(from);"),
            Type::Num(_) => format!("{place} = lidra_take_int(from);"),
            Type::Made(id, _) if *id == known.bytes => format!("{place}.at = (uint8_t *)lidra_take_letters(from, &{place}.count);"),
            Type::Made(id, inside) if *id == known.option => {
                let own = self.of(&inside[0]);
                let inner = self.take(&inside[0], "(*it)");
                format!("{place} = 0;\n  if (lidra_take_byte(from)) {{ {}it = lidra_room(from, 1, sizeof *it); if (!it) return; {inner} {place} = it; }}", target(&own))
            }
            Type::Made(id, _) if self.is_enum(*id) => format!("{place} = lidra_take_count(from);"),
            of => format!("take_{}(from, &{place});", self.ways_of(of)),
        }
    }

    fn put_fields(&mut self, owner: &Type, fields: &[Field], from: &str) -> String {
        let mut text = String::new();
        for (field, name) in fields.iter().zip(field_names(fields)) {
            let place = if self.is_boxed(owner, &field.of) { format!("(*{from}{name})") } else { format!("{from}{name}") };
            text += &format!("  {}\n", self.put(&field.of, &place));
        }
        text
    }

    fn take_fields(&mut self, owner: &Type, fields: &[Field], to: &str) -> String {
        let mut text = String::new();
        for (field, name) in fields.iter().zip(field_names(fields)) {
            if self.is_boxed(owner, &field.of) {
                let own = self.of(&field.of);
                text += &format!("  {{ {}it = lidra_room(from, 1, sizeof *it); if (!it) return; {} {to}{name} = it; }}\n", target(&own), self.take(&field.of, "(*it)"));
            } else {
                text += &format!("  {}\n", self.take(&field.of, &format!("{to}{name}")));
            }
        }
        text
    }

    /// Makes the two functions of a type whose value has parts, and gives the end of their names.
    fn ways_of(&mut self, of: &Type) -> String {
        let of = self.base(of).into_owned();
        let c = self.of(&of);
        let small = self.is_small(&of);
        let world = self.world;
        let Type::Made(id, inside) = &of else { return c };
        if small || *id == world.known.bytes || *id == world.known.option || world.said(&of).is_some() || !self.has_ways.insert(c.clone()) {
            return c;
        }
        let known = &world.known;
        let _ = write!(self.heads, "static void put_{c}(lidra_bytes *to, const {c} *it);\nstatic void take_{c}(lidra_from *from, {c} *to);\n");
        let (put, take) = if [known.list, known.set, known.map].contains(id) {
            let (each, put, take) = match inside.get(1) {
                None => (self.of(&inside[0]), self.put(&inside[0], "it->at[i]"), self.take(&inside[0], "at[i]")),
                Some(value) => (
                    c.trim_end_matches("_map").to_string() + "_entry",
                    format!("{}\n  {}", self.put(&inside[0], "it->at[i].key"), self.put(value, "it->at[i].value")),
                    format!("{}\n  {}", self.take(&inside[0], "at[i].key"), self.take(value, "at[i].value")),
                ),
            };
            (
                format!("  lidra_put_count(to, it->count);\n  for (int64_t i = 0; !to->lost && i < it->count; i++) {{\n  {put}\n  }}\n"),
                format!("  int64_t count = lidra_take_count(from);\n  {}at = lidra_room(from, count, sizeof *at);\n  if (!at) return;\n  for (int64_t i = 0; i < count; i++) {{\n  {take}\n  }}\n  to->at = at, to->count = count;\n", target(&each)),
            )
        } else if let TypeKind::Record(fields) = &world.types[*id].kind {
            let fields = world.fill_fields(*id, inside, fields);
            (self.put_fields(&of, &fields, "it->"), self.take_fields(&of, &fields, "to->"))
        } else {
            let names = self.cases[&of].clone();
            let (mut put, mut take) = (String::from("  lidra_put_count(to, (int64_t)it->kind);\n  switch (it->kind) {\n"), String::from("  switch (to->kind = lidra_take_count(from)) {\n"));
            for (at, (big, part)) in names.iter().enumerate() {
                let fields = world.case_fields(*id, inside, at);
                if !fields.is_empty() {
                    put += &format!("  case {big}:\n{}  break;\n", self.put_fields(&of, &fields, &format!("it->{part}.")));
                    take += &format!("  case {big}:\n{}  break;\n", self.take_fields(&of, &fields, &format!("to->{part}.")));
                }
            }
            (put + "  default: break;\n  }\n", take + "  default: break;\n  }\n")
        };
        let _ = write!(self.ways, "static void put_{c}(lidra_bytes *to, const {c} *it) {{\n{put}}}\nstatic void take_{c}(lidra_from *from, {c} *to) {{\n{take}}}\n");
        c
    }

    // ---- Calls ----

    /// What every function of the package calls the library with.
    fn running(&mut self, core: &str) -> String {
        let world = self.world;
        let (start, big) = (self.start.clone(), self.big.clone());
        let mut cases = String::new();
        for (at, id) in self.surface.errors.iter().enumerate() {
            let (kind, part) = self.errors[at].clone();
            let fields = &world.errors[*id].fields;
            cases += &format!("  case {at}:\n  to->kind = {kind};\n{}  break;\n", self.take_fields(&Type::Error(*id), fields, &format!("to->{part}.")));
        }
        let mut given = String::new();
        for (at, id) in self.surface.errors.iter().enumerate() {
            let (kind, part) = self.errors[at].clone();
            let fields = &world.errors[*id].fields;
            given += &format!("  case {kind}:\n  lidra_put_count(to, {at});\n{}  return 1;\n", self.put_fields(&Type::Error(*id), fields, &format!("it->{part}.")));
        }
        let asks = if self.surface.functions.iter().flat_map(|function| &function.params).any(|param| matches!(&param.of, Type::Function(given) if !given.fails.is_empty())) {
            format!("static int put_error(lidra_bytes *to, const {start}_error *it) {{\n  switch (it->kind) {{\n{given}  default: lidra_put(to, it->message ? it->message : \"a bug\", strlen(it->message ? it->message : \"a bug\"));\n  }}\n  return 2;\n}}\n")
        } else {
            String::new()
        };
        format!(
            "int {core}call(int what, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size, int (*ask)(void *, int, const uint8_t *, int64_t, uint8_t **, int64_t *), void *with);\n\
static struct {{ lidra_block block; {start}_error it; }} no_room = {{.it = {{{big}_BUG, \"there is no memory left\"}}}};\n\
void {start}_free(const void *it) {{\n  if (it && it != &no_room.it) lidra_free((void *)it);\n}}\n\
static void take_error(lidra_from *from, {start}_error *to) {{\n  int64_t size;\n  uint32_t at = lidra_take_count(from);\n  to->message = lidra_take_letters(from, &size);\n  switch (at) {{\n{cases}  }}\n}}\n{asks}\
static {start}_error *lidra_run(int what, lidra_bytes *in, int (*ask)(void *, int, const uint8_t *, int64_t, uint8_t **, int64_t *), void *with, uint8_t **out) {{\n  int64_t size = 0;\n  *out = 0;\n  int how = in->lost ? 3 : {core}call(what, in->at, in->size, out, &size, ask, with);\n  free(in->at);\n  if (!how && *out) return 0;\n  if (how == 3 || !*out) {{\n  free(*out);\n  return &no_room.it;\n  }}\n  lidra_from from = {{*out}};\n  {start}_error *made = lidra_room(&from, 1, sizeof *made);\n  if (made && how == 1) take_error(&from, made);\n  else if (made) {{\n  static const char before[] = \"what it was given is not \";\n  size_t more = how == 4 ? sizeof before - 1 : 0;\n  char *says = lidra_room(&from, size + more + 1, 1);\n  if (says) memcpy(says, before, more), memcpy(says + more, *out, size);\n  made->message = says;\n  }}\n  free(*out);\n  if (!from.lost) return made;\n  if (from.first) lidra_free(from.first + 1);\n  return &no_room.it;\n}}\n\n"
        )
    }

    /// One value of each type goes from bytes to C, through the library, to C and to bytes.
    // @spec CALLED-010
    fn trial(&mut self) -> String {
        let (start, big) = (self.start.clone(), self.big.clone());
        let mut each = String::new();
        let surface = self.surface;
        for (at, of) in surface.crossing().enumerate() {
            let c = self.of(of);
            let (take, put) = (self.take_here(of, "held"), self.put(of, "held"));
            let take = take.replace("return;", "break;");
            each += &format!("  case {at}: {{\n  {}held;\n  memset(&held, 0, sizeof held);\n  do {{ {take} }} while (0);\n  {put}\n  break;\n  }}\n", spaced(&c));
        }
        let what = surface.functions.len();
        format!("#include \"layer.c\"\n#include <stdio.h>\n#include <stdlib.h>\nstatic void through(int at, const uint8_t *given, lidra_bytes *to) {{\n  lidra_from all = {{given}}, *from = &all;\n  switch (at) {{\n{each}  }}\n  if (from->first) lidra_free(from->first + 1);\n}}\nint main(int count, char **words) {{\n  FILE *all = fopen(words[1], \"r\");\n  int at, done = 0;\n  char *line = 0;\n  size_t room = 0;\n  while (getline(&line, &room, all) > 0) {{\n  char *hex = strchr(line, ' ') + 1;\n  at = atoi(line);\n  size_t size = strcspn(hex, \"\\n\") / 2;\n  uint8_t *given = malloc(size + 1);\n  for (size_t i = 0; i < size; i++) sscanf(hex + 2 * i, \"%2hhx\", &given[i]);\n  lidra_bytes in = {{0}}, made = {{0}};\n  through(at, given, &in);\n  uint8_t *out;\n  {start}_error *error = lidra_run({what} + at, &in, 0, 0, &out);\n  /* A value that breaks a rule of its type has no way through. */\n  if (error && error->kind != {big}_BUG) {{\n  {start}_free(error);\n  continue;\n  }}\n  if (!error) through(at, out, &made);\n  if (error || made.size != size || memcmp(made.at, given, size)) {{\n  printf(\"%s%s\\n\", line, error ? error->message : \"\");\n  for (size_t i = 0; i < made.size; i++) printf(\"%02x\", made.at[i]);\n  return 1;\n  }}\n  free(out), free(made.at), free(given);\n  done++;\n  }}\n  printf(\"%d\\n\", done);\n  return 0;\n}}\n")
    }

    fn about(&self, function: &Offered) -> Vec<String> {
        let mut lines = function.reasons.clone();
        lines.extend(function.params.iter().map(|param| (input(&param.name), &param.of)).chain([("result", &function.result)]).filter_map(|(name, of)| self.said(of).map(|what| format!("{name}: {what}"))));
        for id in &function.errors {
            let at = self.surface.errors.iter().position(|known| known == id).unwrap_or_default();
            lines.push(format!("{}: {}", self.errors[at].0, self.world.meaning(*id)));
        }
        lines
    }

    /// The first line of a function, and its body.
    fn function(&mut self, at: usize, function: &Offered, name: &str) -> (String, String) {
        let start = self.start.clone();
        let mut names = Taken::with(["result", "in", "to", "from", "in_", "out_", "from_", "error_", "made_", "asked_"]);
        let mut params = Vec::new();
        let mut body = String::from("  lidra_bytes in_ = {0}, *to = &in_;\n");
        let (mut asked, mut sets, mut asks) = (String::new(), Vec::new(), String::new());
        for param in &function.params {
            let own = names.free(plain_name(input(&param.name)));
            if let Type::Function(given) = &param.of {
                let (shape, code) = self.given(given, &own, sets.len());
                params.push(shape(&own));
                params.push(format!("void *{own}_with"));
                asked += &format!(" {}; void *{own}_with;", shape(&own));
                body += &format!("  lidra_put_count(to, {});\n", sets.len());
                sets.push(format!("{own}, {own}_with"));
                asks += &code;
                continue;
            }
            if let Some(access) = self.world.access(&param.of) {
                params.push(format!("{start}_{} {own}", snake(access.name)));
                body += &format!("  lidra_put_count(to, 1);\n  lidra_put_byte_of(to, {own}.how);\n  lidra_put_text(to, {own}.name.at, {own}.name.size);\n");
                continue;
            }
            params.push(format!("{}{own}", spaced(&self.of(&param.of))));
            if param.start.is_some() {
                body += "  lidra_put_byte(to, true);\n";
            }
            body += &format!("  {}\n", self.put(&param.of, &own));
        }
        let (mut ask, mut with) = ("0".to_string(), "0");
        if !sets.is_empty() {
            ask = format!("ask_{at}");
            with = "&asked_";
            let _ = write!(self.ways, "struct asked_{at} {{{asked} }};\nstatic int {ask}(void *with, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) {{\n  struct asked_{at} *asked = with;\n  lidra_from all = {{in}}, *from = &all;\n  lidra_bytes made = {{0}}, *to = &made;\n  int how = 0;\n  if (!lidra_room(from, 1, 1)) return 3;\n  switch (which) {{\n{asks}  }}\n  lidra_free(from->first + 1);\n  if (from->lost || to->lost) {{\n  free(to->at);\n  return 3;\n  }}\n  *out = to->at, *out_size = to->size;\n  return how;\n}}\n");
            body += &format!("  struct asked_{at} asked_ = {{{}}};\n", sets.join(", "));
        }
        body += &format!("  uint8_t *out_;\n  {start}_error *error_ = lidra_run({at}, &in_, {ask}, {with}, &out_);\n  if (error_) return error_;\n");
        if function.result == Type::Nothing {
            body += "  free(out_);\n  return 0;\n";
        } else {
            let own = self.of(&function.result);
            let is_option = matches!(self.base(&function.result).as_ref(), Type::Made(id, _) if *id == self.world.known.option);
            let small = self.is_small(&function.result);
            body += "  lidra_from from_ = {out_}, *from = &from_;\n";
            if small {
                params.push(format!("{own} *result"));
                body += &format!("  {own} made_;\n  {}\n  if (result) *result = made_;\n  free(out_);\n  return 0;\n", self.take(&function.result, "made_"));
            } else {
                let base = self.base(&function.result).into_owned();
                let (held, inner) = match &base {
                    Type::Made(_, inside) if is_option => (target(&self.of(&inside[0])), inside[0].clone()),
                    _ => (target(&own), function.result.clone()),
                };
                params.push(format!("{held}*result"));
                let take = self.take(&inner, "(*made)");
                // `take` leaves the function it is in when no room is left.
                let _ = write!(self.ways, "static void give_{at}(lidra_from *from, {held}*result) {{\n{}  {held}made = lidra_room(from, 1, sizeof *made);\n  if (!made) return;\n  *result = made;\n  {take}\n}}\n", if is_option { "  if (!lidra_take_byte(from)) return;\n" } else { "" });
                body += &format!("  {held}made_ = 0;\n  give_{at}(from, &made_);\n  free(out_);\n  if (from->lost || !result) {{\n  if (from->first) lidra_free(from->first + 1);\n  if (from->lost) return &no_room.it;\n  }}\n  if (result) *result = made_;\n  return 0;\n");
            }
        }
        let params = if params.is_empty() { "void".to_string() } else { params.join(", ") };
        (format!("{}_API {start}_error *{start}_{name}({params})", self.big), body)
    }

    /// How a function that the library is given looks, and the C that asks it.
    #[allow(clippy::type_complexity)]
    fn given(&mut self, given: &FunctionType, own: &str, at: usize) -> (Box<dyn Fn(&str) -> String>, String) {
        let start = self.start.clone();
        let mut names = Taken::with(["with", "result"]);
        let mut params = vec!["void *with".to_string()];
        let mut code = format!("  case {at}: {{\n");
        let mut args = vec![format!("asked->{own}_with")];
        for (place, (name, of)) in given.params.iter().enumerate() {
            let c = self.of(of);
            let name = if name.is_empty() { String::new() } else { names.free(plain_name(name)) };
            params.push(format!("{}{name}", spaced(&c)).trim_end().to_string());
            code += &format!("  {}a{place};\n  memset(&a{place}, 0, sizeof a{place});\n  {}\n", spaced(&c), self.take_here(of, &format!("a{place}")));
            args.push(format!("a{place}"));
        }
        code += "  if (from->lost) break;\n";
        let nothing = given.result == Type::Nothing;
        let result = if nothing { "void ".to_string() } else { spaced(&self.of(&given.result)) };
        let gives = if given.fails.is_empty() {
            code += &if nothing { format!("  asked->{own}({});\n", args.join(", ")) } else { format!("  {result}result = asked->{own}({});\n  {}\n", args.join(", "), self.put(&given.result, "result")) };
            result
        } else {
            let mut last = String::new();
            if !nothing {
                params.push(format!("{result}*result"));
                args.push("&result".into());
                code += &format!("  {result}result;\n  memset(&result, 0, sizeof result);\n");
                last = format!("  if (!error) {{\n  {}\n  }}\n", self.put(&given.result, "result"));
            }
            let head = format!("static int put_error(lidra_bytes *to, const {start}_error *it);\n");
            if !self.heads.contains(&head) {
                self.heads += &head;
            }
            code += &format!("  const {start}_error *error = asked->{own}({});\n  if (error) how = put_error(to, error);\n{last}", args.join(", "));
            format!("const {start}_error *")
        };
        code += "  break;\n  }\n";
        let params = params.join(", ");
        (Box::new(move |name| format!("{gives}(*{name})({params})")), code)
    }

    /// As `take`, where what is short of room must not leave the function.
    fn take_here(&mut self, of: &Type, place: &str) -> String {
        self.take(of, place).replace("if (!it) return;", "if (!it) break;")
    }

    // ---- Constants ----

    /// A value as C writes it where a constant starts. Within others it is `(type){...}`
    /// only behind a pointer.
    fn literal(&mut self, of: &Type, held: &Held, _first: bool) -> String {
        let own = self.of(of);
        let of = self.base(of).into_owned();
        let world = self.world;
        let quoted = |text: &[u8]| crate::shared::names::letters(text);
        match (held, &of) {
            (Held::Bool(it), _) => it.to_string(),
            (Held::Whole(it), Type::Num(Num::UInt64)) => format!("{it}ULL"),
            (Held::Whole(it), _) if *it == i64::MIN as i128 => "INT64_MIN".into(),
            (Held::Whole(it), _) => format!("{it}LL"),
            (Held::Float(it), _) if it.is_nan() => "(0.0 / 0.0)".into(),
            (Held::Float(it), _) if it.is_infinite() => if *it > 0.0 { "(1.0 / 0.0)".into() } else { "(-1.0 / 0.0)".into() },
            (Held::Float(it), _) => format!("{it:?}"),
            (Held::Text(it), Type::Made(id, _)) if *id == world.known.bytes => format!("{{(const uint8_t *){}, {}}}", quoted(it), it.len()),
            (Held::Text(it), _) => format!("{{{}, {}}}", quoted(it), it.len()),
            (Held::None, _) => "0".into(),
            (Held::Some(it), Type::Made(_, inside)) => {
                let c = self.of(&inside[0]);
                format!("&({}[]){{{}}}[0]", constant(&c).trim_end(), self.literal(&inside[0], it, false))
            }
            (Held::List(items), Type::Made(_, inside)) => {
                if items.is_empty() {
                    return "{0, 0}".into();
                }
                let c = self.of(&inside[0]);
                let all: Vec<String> = items.iter().map(|item| self.literal(&inside[0], item, false)).collect();
                format!("{{({}[]){{{}}}, {}}}", constant(&c).trim_end(), all.join(", "), items.len())
            }
            (Held::Map(items), Type::Made(_, inside)) => {
                if items.is_empty() {
                    return "{0, 0}".into();
                }
                let all: Vec<String> = items.iter().map(|(key, value)| format!("{{{}, {}}}", self.literal(&inside[0], key, false), self.literal(&inside[1], value, false))).collect();
                format!("{{(const {}_entry[]){{{}}}, {}}}", own.trim_end_matches("_map"), all.join(", "), items.len())
            }
            (Held::Fields(items), Type::Made(id, inside)) => {
                let fields = world.fields(*id, inside).unwrap_or_default();
                format!("{{{}}}", self.literal_fields(&of, &fields, items))
            }
            (Held::Case(at, items), Type::Made(id, inside)) => {
                let (big, part) = self.cases[&of][*at].clone();
                if self.is_enum(*id) {
                    return big;
                }
                let fields = world.case_fields(*id, inside, *at);
                if fields.is_empty() { format!("{{{big}}}") } else { format!("{{{big}, {{.{part} = {{{}}}}}}}", self.literal_fields(&of, &fields, items)) }
            }
            _ => "0".into(),
        }
    }

    fn literal_fields(&mut self, owner: &Type, fields: &[Field], items: &[Held]) -> String {
        let mut all = Vec::new();
        for (field, item) in fields.iter().zip(items) {
            let written = self.literal(&field.of, item, false);
            all.push(if self.is_boxed(owner, &field.of) { format!("&(const {}){written}", self.of(&field.of)) } else { written });
        }
        if all.is_empty() { "0".into() } else { all.join(", ") }
    }
}

/// A type before a name.
fn spaced(c: &str) -> String {
    if c.ends_with('*') { c.to_string() } else { format!("{c} ") }
}

/// A pointer to things of a type that nobody changes, and to those that are being made.
fn pointer(c: &str) -> String {
    if c.ends_with('*') { format!("{c}const *") } else { format!("const {c} *") }
}

fn target(c: &str) -> String {
    if c.ends_with('*') { format!("{c}*") } else { format!("{c} *") }
}
