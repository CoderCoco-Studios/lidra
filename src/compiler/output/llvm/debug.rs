//! What a debugger is told of a program: its lines, its functions, and its values by name.

use super::kinds::Kinds;
use super::print::{quoted, Shows};
use crate::compiler::check::typed::{Num, Type};
use crate::compiler::check::world::Field;
use crate::compiler::steps::code::{NamedValue, Origin, Place};
use crate::compiler::steps::shapes::Layout;
use std::collections::HashMap;

/// The notes start at this number, since those of the runtime start at 0.
const FIRST: usize = 1_000_000;

/// Where a text has its size and its letters, in bytes from its start.
const TEXT: [usize; 2] = [16, 32];

/// The notes of one program.
pub struct Debug {
    pub shows: Shows,
    notes: Vec<String>,
    known: HashMap<String, usize>,
}

/// The notes with which a value is shown: the number of each, and the way from the value to
/// what it is on.
pub type Shown = Vec<(usize, String)>;

impl Debug {
    pub fn new(shows: Shows) -> Debug {
        Debug { shows, notes: vec![], known: HashMap::new() }
    }

    fn note(&mut self, text: String) -> usize {
        self.notes.push(text);
        FIRST + self.notes.len() - 1
    }

    /// The number of a note that may be there already.
    fn shared(&mut self, text: String) -> usize {
        if let Some(at) = self.known.get(&text) {
            return *at;
        }
        let at = self.note(text.clone());
        self.known.insert(text, at);
        at
    }

    fn file(&mut self, at: usize) -> usize {
        let whole = std::path::absolute(&self.shows.files[at]).unwrap_or_else(|_| self.shows.files[at].clone().into());
        let part = |part: Option<&std::ffi::OsStr>| quoted(part.unwrap_or_default().to_string_lossy().as_bytes());
        let (name, folder) = (part(whole.file_name()), part(whole.parent().map(|folder| folder.as_os_str())));
        self.shared(format!("!DIFile(filename: \"{name}\", directory: \"{folder}\")"))
    }

    fn unit(&mut self) -> usize {
        let file = self.file(1);
        self.shared(format!("distinct !DICompileUnit(language: DW_LANG_C11, file: !{file}, producer: \"Lidra\", isOptimized: {}, runtimeVersion: 0, emissionKind: FullDebug)", !self.shows.all))
    }

    /// The note on a function.
    pub fn function(&mut self, origin: &Origin) -> usize {
        let (file, unit) = (self.file(origin.place.file), self.unit());
        let takes = self.shared("!{null}".into());
        let of = self.shared(format!("!DISubroutineType(types: !{takes})"));
        let (name, line) = (quoted(origin.name.as_bytes()), origin.place.line);
        let quick = if self.shows.all { "" } else { " | DISPFlagOptimized" };
        self.note(format!("distinct !DISubprogram(name: \"{name}\", scope: !{file}, file: !{file}, line: {line}, type: !{of}, scopeLine: {line}, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition{quick}, unit: !{unit})"))
    }

    /// The note on a line of a function.
    pub fn line(&mut self, function: usize, place: Place) -> usize {
        self.shared(format!("!DILocation(line: {}, scope: !{function})", place.line))
    }

    /// The notes on a value with a name, if a debugger can show its type. `given` is its place
    /// among what the function takes, from 1.
    // @spec LLVM-031
    pub fn value(&mut self, kinds: &mut Kinds, function: usize, place: Place, value: &NamedValue, given: Option<usize>) -> Option<Shown> {
        let of = kinds.shapes.named.get(&value.of)?[0].clone();
        let layout = kinds.shapes.layout(&of);
        if !self.shows.all && !matches!(layout, Layout::Bool | Layout::Number(_) | Layout::Tag) {
            // LLVM moves what fills a larger value to other lines, so it would be shown half made.
            return None;
        }
        let file = self.file(place.file);
        let line = place.line;
        let about = format!("scope: !{function}, file: !{file}, line: {line}");
        let name = quoted(value.name.as_bytes());
        let given = given.map_or(String::new(), |at| format!("arg: {at}, "));
        if !matches!(layout, Layout::Text) {
            let of = self.of(kinds, &of)?;
            return Some(vec![(self.note(format!("!DILocalVariable(name: \"{name}\", {given}{about}, type: !{of})")), String::new())]);
        }
        // A text is a row of letters, whose count is a value that has no name. It is `distinct`,
        // or two texts of a line would share it.
        let type_name = quoted(kinds.shapes.world.name(&of).as_bytes());
        let int = self.whole_number("Int", 64, true);
        let size = self.note(format!("distinct !DILocalVariable({about}, type: !{int}, flags: DIFlagArtificial)"));
        let letter = self.letter();
        let row = self.row(letter, &format!("!{size}"));
        let text = self.note(format!("!DIDerivedType(tag: DW_TAG_typedef, name: \"{type_name}\", file: !{file}, baseType: !{row})"));
        let shown = self.note(format!("!DILocalVariable(name: \"{name}\", {given}{about}, type: !{text})"));
        Some(vec![(size, format!("DW_OP_plus_uconst, {}", TEXT[0])), (shown, format!("DW_OP_plus_uconst, {}", TEXT[1]))])
    }

    fn whole_number(&mut self, name: &str, size: u32, signed: bool) -> usize {
        self.shared(format!("!DIBasicType(name: \"{name}\", size: {size}, encoding: DW_ATE_{})", if signed { "signed" } else { "unsigned" }))
    }

    /// So many of one type side by side, where -1 is as many as there are.
    fn row(&mut self, of: usize, count: &str) -> usize {
        let count = self.shared(format!("!DISubrange(count: {count})"));
        let counts = self.shared(format!("!{{!{count}}}"));
        self.shared(format!("!DICompositeType(tag: DW_TAG_array_type, baseType: !{of}, elements: !{counts})"))
    }

    fn letter(&mut self) -> usize {
        self.shared("!DIBasicType(name: \"char\", size: 8, encoding: DW_ATE_signed_char)".into())
    }

    fn bool(&mut self) -> usize {
        self.shared("!DIBasicType(name: \"Bool\", size: 8, encoding: DW_ATE_boolean)".into())
    }

    fn address(&mut self, of: Option<usize>, name: &str) -> usize {
        let of = of.map_or("null".into(), |of| format!("!{of}"));
        self.shared(format!("!DIDerivedType(tag: DW_TAG_pointer_type, name: \"{name}\", baseType: {of}, size: 64)"))
    }

    /// A type made of parts: the name of each, its type, how many bytes it takes and how many
    /// stand before it.
    fn parts(&mut self, tag: &str, name: &str, size: usize, parts: &[(&str, usize, usize, usize)]) -> String {
        let parts: Vec<String> = parts.iter().map(|(name, of, size, at)| {
            format!("!{}", self.shared(format!("!DIDerivedType(tag: DW_TAG_member, name: \"{}\", baseType: !{of}, size: {}, offset: {})", quoted(name.as_bytes()), size * 8, at * 8)))
        }).collect();
        let parts = self.shared(format!("!{{{}}}", parts.join(", ")));
        format!("!DICompositeType(tag: DW_TAG_{tag}, name: \"{name}\", size: {}, elements: !{parts})", size * 8)
    }

    /// What stands in memory under this name, made once, since a type can hold others of its
    /// own kind.
    fn whole(&mut self, own: &str, make: impl FnOnce(&mut Debug) -> Option<String>) -> Option<usize> {
        let key = format!("whole {own}");
        if let Some(at) = self.known.get(&key) {
            return Some(*at);
        }
        let at = self.note("!{}".into());
        self.known.insert(key, at);
        self.notes[at - FIRST] = make(self)?;
        Some(at)
    }

    /// The parts of a record or a case, after `before` others that a person did not write.
    fn fields(&mut self, kinds: &mut Kinds, own: &str, fields: &[Field], before: usize) -> Option<(Vec<(String, usize, usize, usize)>, usize)> {
        let (places, size) = kinds.offsets(own)?;
        let parts = fields.iter().zip(places.into_iter().skip(before)).map(|(field, (at, of))| Some((field.name.clone(), self.of(kinds, &field.of)?, kinds.measure(&of)?.0, at)));
        Some((parts.collect::<Option<_>>()?, size))
    }

    /// The note on a type, as a value of it stands in a variable. What is larger is an address,
    /// and `views.py` tells the types behind those apart by their names and parts.
    // @spec LLVM-031
    fn of(&mut self, kinds: &mut Kinds, of: &Type) -> Option<usize> {
        let own = kinds.shapes.name(of);
        let name = quoted(kinds.shapes.world.name(of).as_bytes());
        let int = |debug: &mut Debug| debug.whole_number("Int", 64, true);
        let layout = kinds.shapes.layout(of);
        Some(match layout {
            Layout::Bool => self.shared(format!("!DIBasicType(name: \"{name}\", size: 8, encoding: DW_ATE_boolean)")),
            Layout::Number(Num::Decimal) => {
                // Its value is `digits` times ten to the power of `power`.
                let [digits, power] = [self.whole_number("digits", 128, false), self.whole_number("power", 32, true)];
                let minus = self.shared("!DIBasicType(name: \"minus\", size: 32, encoding: DW_ATE_boolean)".into());
                let whole = self.parts("structure_type", &name, 32, &[("digits", digits, 16, 0), ("power", power, 4, 16), ("minus", minus, 4, 20)]);
                self.shared(whole)
            }
            Layout::Number(num) => match kinds.lidra(&own) {
                super::heads::Ty::Int(bits, signed) => self.whole_number(&name, bits, signed),
                _ => self.shared(format!("!DIBasicType(name: \"{name}\", size: {}, encoding: DW_ATE_float)", if num == Num::Float32 { 32 } else { 64 })),
            },
            Layout::Tag => self.cases_by_name(kinds, of, &name)?,
            Layout::Text => {
                let (int, letter) = (int(self), self.letter());
                let letters = self.row(letter, "-1");
                let whole = self.parts("structure_type", &name, TEXT[1], &[("size", int, 8, TEXT[0]), ("letters", letters, 0, TEXT[1])]);
                let whole = self.shared(whole);
                self.address(Some(whole), &name)
            }
            Layout::Error => {
                let letter = self.letter();
                let letters = self.address(Some(letter), "");
                let kind = self.parts("structure_type", "ErrorKind", 8, &[("name", letters, 8, 0)]);
                let kind = self.shared(kind);
                let kind = self.address(Some(kind), "");
                let whole = self.parts("structure_type", "Error", 24, &[("kind", kind, 8, 16)]);
                let whole = self.shared(whole);
                self.address(Some(whole), &name)
            }
            Layout::Range => {
                let (int, bool) = (int(self), self.bool());
                let whole = self.parts("structure_type", &name, 24, &[("from", int, 8, 0), ("end", int, 8, 8), ("whole", bool, 1, 16)]);
                self.shared(whole)
            }
            Layout::Lent(inner) => {
                let inner = self.of(kinds, &inner)?;
                self.address(Some(inner), &name)
            }
            Layout::Option(inner) => self.whole(&own, |debug| {
                let (places, size) = kinds.offsets(&format!("T_{own}"))?;
                let bool = debug.bool();
                let value = debug.of(kinds, &inner)?;
                let (at, of) = places.get(1)?;
                let taken = kinds.measure(of)?.0;
                Some(debug.parts("structure_type", &name, size, &[("has", bool, 1, 0), ("value", value, taken, *at)]))
            })?,
            Layout::List(inner) => {
                let whole = self.whole(&own, |debug| {
                    let (places, size) = kinds.offsets(&own)?;
                    let (int, inner) = (int(debug), debug.of(kinds, &inner)?);
                    let items = debug.row(inner, "-1");
                    Some(debug.parts("structure_type", &name, size, &[("count", int, 8, places.get(1)?.0), ("items", items, 0, places.get(3)?.0)]))
                })?;
                self.address(Some(whole), &name)
            }
            Layout::Map(key, value) => {
                let entry = kinds.shapes.entry(&key, &value);
                let whole = self.whole(&own, |debug| {
                    let (places, size) = kinds.offsets(&entry)?;
                    let bool = debug.bool();
                    let mut parts = vec![("live", bool, 1, places.get(1)?.0)];
                    for (part, of, (at, ty)) in [("key", &key, places.get(2)?), ("value", &value, places.get(3)?)] {
                        // The value of a set's entry is nothing.
                        if *of != Type::Nothing {
                            parts.push((part, debug.of(kinds, of)?, kinds.measure(ty)?.0, *at));
                        }
                    }
                    let entry = debug.parts("structure_type", "Entry", size, &parts);
                    let entry = debug.shared(entry);
                    let entries = debug.address(Some(entry), "");
                    let (places, size) = kinds.offsets(&own)?;
                    let int = int(debug);
                    Some(debug.parts("structure_type", &name, size, &[("count", int, 8, places.get(1)?.0), ("used", int, 8, places.get(2)?.0), ("entries", entries, 8, places.last()?.0)]))
                })?;
                self.address(Some(whole), &name)
            }
            Layout::Record { plain, fields } => {
                let whole = self.whole(&own, |debug| {
                    let (parts, size) = debug.fields(kinds, &if plain { format!("T_{own}") } else { own.clone() }, &fields, usize::from(!plain))?;
                    let parts: Vec<_> = parts.iter().map(|(name, of, size, at)| (name.as_str(), *of, *size, *at)).collect();
                    Some(debug.parts("structure_type", &name, size, &parts))
                })?;
                if plain { whole } else { self.address(Some(whole), &name) }
            }
            Layout::Cases(cases) => {
                let whole = self.whole(&own, |debug| {
                    let which = debug.cases_by_name(kinds, of, "")?;
                    let (mut all, mut most) = (Vec::new(), 0);
                    let Type::Made(id, _) = kinds.shapes.plain(of) else { return None };
                    for (case, fields) in cases.iter().enumerate() {
                        let called = kinds.shapes.world.cases(id)[case].name.clone();
                        let in_memory = if fields.is_empty() { own.clone() } else { kinds.shapes.case(of, case) };
                        let at = kinds.offsets(&own)?.0.get(1)?.0;
                        let (parts, size) = debug.fields(kinds, &in_memory, fields, 2)?;
                        let parts: Vec<_> = [("case", which, 4, at)].into_iter().chain(parts.iter().map(|(name, of, size, at)| (name.as_str(), *of, *size, *at))).collect();
                        let one = debug.parts("structure_type", &quoted(called.as_bytes()), size, &parts);
                        all.push((called, debug.shared(one), size));
                        most = most.max(size);
                    }
                    let all: Vec<_> = all.iter().map(|(name, of, size)| (name.as_str(), *of, *size, 0)).collect();
                    Some(debug.parts("union_type", &name, most, &all))
                })?;
                self.address(Some(whole), &name)
            }
            Layout::Function | Layout::Native { .. } => self.address(None, &name),
            Layout::Nothing => {
                let whole = self.parts("structure_type", &name, 0, &[]);
                self.shared(whole)
            }
        })
    }

    /// Which case a value is, by the names of the cases.
    fn cases_by_name(&mut self, kinds: &mut Kinds, of: &Type, name: &str) -> Option<usize> {
        let Type::Made(id, _) = kinds.shapes.plain(of) else { return None };
        let names: Vec<String> = kinds.shapes.world.cases(id).iter().enumerate().map(|(case, info)| format!("!{}", self.shared(format!("!DIEnumerator(name: \"{}\", value: {case})", quoted(info.name.as_bytes()))))).collect();
        let int = self.whole_number("Int32", 32, true);
        let names = self.shared(format!("!{{{}}}", names.join(", ")));
        Some(self.shared(format!("!DICompositeType(tag: DW_TAG_enumeration_type, name: \"{name}\", baseType: !{int}, size: 32, elements: !{names})")))
    }

    /// All notes, as the program holds them.
    pub fn text(&mut self) -> String {
        if self.notes.is_empty() {
            return String::new();
        }
        let unit = self.unit();
        let flags = [("Debug Info Version", 2, 3), ("Dwarf Version", 7, 4)].map(|(name, how, number)| format!("!{}", self.shared(format!("!{{i32 {how}, !\"{name}\", i32 {number}}}"))));
        let notes: String = self.notes.iter().enumerate().map(|(at, note)| format!("!{} = {note}\n", FIRST + at)).collect();
        format!("!llvm.dbg.cu = !{{!{unit}}}\n!llvm.module.flags = !{{{}}}\n{notes}", flags.join(", "))
    }
}
