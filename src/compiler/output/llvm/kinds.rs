//! How the types of the program and of its runtime stand in memory, as LLVM writes them.

use super::heads::{self, Heads, Ty, Variable};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use crate::compiler::steps::code::{Base, Item, Of};
use crate::compiler::steps::shapes::{Layout, Shapes};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

/// The parts of a whole, by name and in order.
pub type Parts = Rc<Vec<(String, Ty)>>;

/// The name of a part that is only there to keep others apart.
pub const SPACE: &str = "";

pub struct Kinds<'s, 'w> {
    pub shapes: &'s mut Shapes<'w>,
    pub heads: Heads,
    /// The runtime's C: what every program has, and then each part.
    runtime: Vec<String>,
    parts: HashMap<String, Option<Parts>>,
    lidra: HashMap<String, Ty>,
    /// Each whole that the program names, in LLVM's form.
    pub written: BTreeMap<String, String>,
}

impl<'s, 'w> Kinds<'s, 'w> {
    pub fn new(shapes: &'s mut Shapes<'w>, runtime: Vec<String>, word: u32) -> Kinds<'s, 'w> {
        let mut heads = Heads::new(word);
        runtime.iter().for_each(|code| heads.read(code));
        Kinds { shapes, heads, runtime, parts: HashMap::new(), lidra: HashMap::new(), written: BTreeMap::new() }
    }

    /// The type that a name stands for: a type of the program's starts with `T_`.
    pub fn known(&mut self, of: Ty) -> Ty {
        match of {
            Ty::Whole(name) => match name.strip_prefix("T_") {
                Some(own) if self.shapes.named.contains_key(own) => self.lidra(own),
                _ => Ty::Whole(name),
            },
            Ty::At(of) => self.known(*of).at(),
            Ty::Row(of, count) => Ty::Row(self.known(*of).into(), count),
            of => of,
        }
    }

    pub fn of(&mut self, of: &Of) -> Ty {
        match of {
            Of::Type(name) => self.lidra(name),
            Of::Whole(name) => Ty::whole(name),
            Of::Native(name) => Ty::whole(*name),
            Of::Bool => Ty::Bool,
            Of::Byte => Ty::BYTE,
            Of::Small => Ty::SMALL,
            Of::Count => Ty::Int(32, false),
            Of::Int => Ty::INT,
            Of::UInt => Ty::Int(64, false),
            Of::Wide => Ty::Int(128, true),
            Of::Float => Ty::Double,
            Of::At(of) | Of::Fixed(of) => self.of(of).at(),
            Of::Row(of, count) => Ty::Row(self.of(of).into(), *count),
            Of::Function | Of::Any => Ty::any(),
        }
    }

    /// One of the program's types, by its name.
    pub fn lidra(&mut self, name: &str) -> Ty {
        if let Some(of) = self.lidra.get(name) {
            return of.clone();
        }
        let types = self.shapes.named.get(name).unwrap_or_else(|| panic!("no type has the name {name}"));
        let of = self.shapes.plain(&types[0]);
        let made = match self.shapes.layout(&of) {
            Layout::Lent(inner) => {
                let inner = self.shapes.name(&inner);
                self.lidra(&inner).at()
            }
            Layout::Bool => Ty::Bool,
            Layout::Number(num) => match num {
                Num::Int => Ty::INT,
                Num::Int8 => Ty::Int(8, true),
                Num::Int16 => Ty::Int(16, true),
                Num::Int32 => Ty::Int(32, true),
                Num::UInt8 => Ty::Int(8, false),
                Num::UInt16 => Ty::Int(16, false),
                Num::UInt32 => Ty::Int(32, false),
                Num::UInt64 => Ty::Int(64, false),
                Num::Decimal => Ty::whole("decimal"),
                Num::Float => Ty::Double,
                Num::Float32 => Ty::Single,
            },
            Layout::Text => Ty::whole("text").at(),
            Layout::Function => Ty::whole("closure").at(),
            Layout::Error => Ty::whole("error").at(),
            Layout::Tag => Ty::SMALL,
            // These are values on their own, and the rest stand behind an address.
            Layout::Nothing | Layout::Range | Layout::Option(_) | Layout::Record { plain: true, .. } => Ty::Whole(format!("T_{name}")),
            Layout::List(_) | Layout::Map(..) | Layout::Record { .. } | Layout::Cases(_) | Layout::Native { .. } => Ty::whole(name).at(),
        };
        self.lidra.insert(name.into(), made.clone());
        made
    }

    /// The parts of a whole, if they are known.
    pub fn parts(&mut self, name: &str) -> Option<Parts> {
        if let Some(parts) = self.parts.get(name) {
            return parts.clone();
        }
        let parts = self.look_up(name).map(|parts| Rc::new(parts.into_iter().map(|(name, of)| (name, self.known(of))).collect::<Vec<_>>()));
        // One can hold the address of another of its own kind, which needs no more than this.
        self.parts.insert(name.into(), parts.clone());
        if self.heads.word == 64 {
            return parts;
        }
        let parts = parts.map(|parts| Rc::new(self.spaced(&parts)));
        self.parts.insert(name.into(), parts.clone());
        parts
    }

    /// These parts with the room between and after them that C has there. LLVM before version
    /// 20 puts a number of 128 bits at each eighth byte of WebAssembly's memory, and C and later
    /// ones at each sixteenth.
    // @spec WASM-010
    fn spaced(&mut self, parts: &[(String, Ty)]) -> Vec<(String, Ty)> {
        let (mut all, mut at, mut most) = (Vec::new(), 0usize, 1);
        let room = || (SPACE.to_string(), Ty::Int(64, false));
        for (index, (name, of)) in parts.iter().enumerate() {
            let Some((size, steps)) = self.measure(of) else {
                // Nothing reaches what is after this.
                all.extend_from_slice(&parts[index..]);
                return all;
            };
            if steps == 16 && (at + 7) / 8 % 2 == 1 {
                all.push(room());
            }
            at = at.next_multiple_of(steps) + size;
            most = most.max(steps);
            all.push((name.clone(), of.clone()));
        }
        if most == 16 && (at + 7) / 8 % 2 == 1 {
            all.push(room());
        }
        all
    }

    /// The kinds of the parts of a whole in order, and which of them a program gives.
    pub fn places(&mut self, name: &str) -> Option<(Vec<Ty>, Vec<usize>)> {
        let parts = self.parts(name)?;
        let given = parts.iter().enumerate().filter(|(_, (name, _))| name != SPACE).map(|(at, _)| at).collect();
        Some((parts.iter().map(|(_, of)| of.clone()).collect(), given))
    }

    /// How many bytes a value has in memory, and at each how many-th it can stand.
    pub fn measure(&mut self, of: &Ty) -> Option<(usize, usize)> {
        Some(match of {
            Ty::Void => return None,
            Ty::Bool => (1, 1),
            Ty::Int(bits, _) => (*bits as usize / 8, *bits as usize / 8),
            Ty::Double => (8, 8),
            Ty::Single => (4, 4),
            Ty::At(_) => (self.heads.word as usize / 8, self.heads.word as usize / 8),
            Ty::Row(of, count) => {
                let (size, steps) = self.measure(of)?;
                (size * count, steps)
            }
            Ty::Whole(name) => {
                let parts = self.parts(name)?;
                let (mut at, mut most) = (0usize, 1);
                for (_, of) in parts.iter() {
                    let (size, steps) = self.measure(of)?;
                    at = at.next_multiple_of(steps) + size;
                    most = most.max(steps);
                }
                (at.next_multiple_of(most), most)
            }
        })
    }

    /// How many bytes stand before each part of a whole, each part's type, and how many the
    /// whole has.
    pub fn offsets(&mut self, name: &str) -> Option<(Vec<(usize, Ty)>, usize)> {
        let parts = self.parts(name)?;
        let (mut all, mut at, mut most) = (Vec::new(), 0usize, 1);
        for (_, of) in parts.iter() {
            let (size, steps) = self.measure(of)?;
            at = at.next_multiple_of(steps);
            all.push((at, of.clone()));
            at += size;
            most = most.max(steps);
        }
        Some((all, at.next_multiple_of(most)))
    }

    fn look_up(&mut self, name: &str) -> Option<Vec<(String, Ty)>> {
        let head = || ("head".to_string(), Ty::whole("head"));
        if let Some(Item::Whole { base, fields }) = self.shapes.items.get(name).cloned() {
            let base = match base {
                Base::Nothing => None,
                Base::Error => Some("error"),
                Base::Closure => Some("closure"),
            };
            let base = base.map(|base| ("base".to_string(), Ty::whole(base)));
            return Some(base.into_iter().chain(fields.iter().map(|(of, name)| (name.clone(), self.of(of)))).collect());
        }
        if let Some([key, value]) = name.strip_prefix("entry_").and_then(|types| self.shapes.named.get(types)).cloned().as_deref() {
            let [key, value] = [key, value].map(|of| self.shapes.name(of));
            return Some(vec![("hash".into(), Ty::Int(64, false)), ("live".into(), Ty::Bool), ("key".into(), self.lidra(&key)), ("value".into(), self.lidra(&value))]);
        }
        let own = name.strip_prefix("T_").unwrap_or(name);
        let of = self.shapes.named.get(own).filter(|types| types.len() == 1).map(|types| self.shapes.plain(&types[0]));
        if let Some(of) = of {
            return match self.shapes.layout(&of) {
                Layout::Nothing => Some(vec![]),
                Layout::Range => Some(vec![("from".into(), Ty::INT), ("end".into(), Ty::INT), ("whole".into(), Ty::Bool)]),
                Layout::Option(inner) => Some(vec![("has".into(), Ty::Bool), ("value".into(), self.typed(&inner))]),
                Layout::List(inner) => Some(vec![head(), ("count".into(), Ty::INT), ("room".into(), Ty::INT), ("items".into(), Ty::Row(self.typed(&inner).into(), 0))]),
                Layout::Map(key, value) => {
                    self.typed(&key);
                    self.typed(&value);
                    let entry = Ty::Whole(self.shapes.entry(&key, &value)).at();
                    let counts = ["count", "used", "room", "slots"].map(|name| (name.to_string(), Ty::INT));
                    Some([head()].into_iter().chain(counts).chain([("index".to_string(), Ty::INT.at()), ("entries".to_string(), entry)]).collect())
                }
                Layout::Record { plain, fields } => Some((!plain).then(head).into_iter().chain(self.fields(&fields)).collect()),
                Layout::Cases(_) => Some(vec![head(), ("tag".into(), Ty::SMALL)]),
                Layout::Native { name: own, .. } => self.of_runtime(&own),
                _ => None,
            };
        }
        // A case with something in it stands by its type's name and its own.
        for (at, _) in name.match_indices("__") {
            let Some(of) = self.shapes.named.get(&name[..at]).map(|types| self.shapes.plain(&types[0])) else { continue };
            let Layout::Cases(cases) = self.shapes.layout(&of) else { continue };
            for (case, fields) in cases.iter().enumerate() {
                if self.shapes.case(&of, case) == name {
                    return Some([head(), ("tag".to_string(), Ty::SMALL)].into_iter().chain(self.fields(fields)).collect());
                }
            }
        }
        self.of_runtime(name)
    }

    fn typed(&mut self, of: &Type) -> Ty {
        let name = self.shapes.name(of);
        self.lidra(&name)
    }

    fn fields(&mut self, fields: &[Field]) -> Vec<(String, Ty)> {
        fields.iter().enumerate().map(|(at, field)| (format!("f{at}"), self.typed(&field.of))).collect()
    }

    fn of_runtime(&self, name: &str) -> Option<Vec<(String, Ty)>> {
        self.runtime.iter().find_map(|code| heads::parts(code, name, self.heads.word))
    }

    /// The cases of a type that hold nothing, each with its place and its name.
    pub fn cases_alone(&mut self, name: &str) -> Vec<(usize, String)> {
        let Some(of) = self.shapes.named.get(name).filter(|types| types.len() == 1).map(|types| self.shapes.plain(&types[0])) else { return vec![] };
        let Layout::Cases(cases) = self.shapes.layout(&of) else { return vec![] };
        (0..cases.len()).filter(|case| cases[*case].is_empty()).map(|case| (case, self.shapes.case(&of, case))).collect()
    }

    /// The type of the one value of a case that holds nothing.
    pub fn of_case_alone(&mut self, name: &str) -> Option<Ty> {
        name.match_indices("__").map(|(at, _)| &name[..at]).find(|of| self.cases_alone(of).iter().any(|(_, case)| case == name)).map(Ty::whole)
    }

    pub fn variable(&mut self, name: &str) -> Option<Variable> {
        let found = self.heads.variable(name)?.clone();
        Some(Variable { of: self.known(found.of), ..found })
    }

    // ---- LLVM's form ----

    /// A type as LLVM writes it for a value.
    pub fn value(&mut self, of: &Ty) -> String {
        if *of == Ty::Bool { "i1".into() } else { self.memory(of) }
    }

    /// The same for one in memory.
    pub fn memory(&mut self, of: &Ty) -> String {
        match of {
            Ty::Void => "void".into(),
            Ty::Bool => "i8".into(),
            Ty::Int(bits, _) => format!("i{bits}"),
            Ty::Double => "double".into(),
            Ty::Single => "float".into(),
            Ty::At(_) => "ptr".into(),
            Ty::Row(of, count) => format!("[{count} x {}]", self.memory(of)),
            Ty::Whole(name) => {
                self.write(name);
                format!("%{name}")
            }
        }
    }

    /// The same for one whose size matters.
    pub fn sized(&mut self, of: &Ty) -> String {
        assert!(self.is_whole(of, &mut HashSet::new()), "nothing says how big {of:?} is");
        self.memory(of)
    }

    /// Whether everything about a type is known, so that one can stand on its own.
    fn is_whole(&mut self, of: &Ty, seen: &mut HashSet<String>) -> bool {
        match of {
            Ty::Whole(name) => !seen.insert(name.clone()) || self.parts(name).is_some_and(|parts| parts.iter().all(|(_, of)| self.is_whole(of, seen))),
            Ty::Row(of, _) => self.is_whole(of, seen),
            _ => true,
        }
    }

    fn write(&mut self, name: &str) {
        if self.written.contains_key(name) {
            return;
        }
        self.written.insert(name.into(), String::new());
        let parts = self.parts(name).unwrap_or_else(|| panic!("nothing says what {name} looks like"));
        // Only the parts before one that is not known can be reached.
        let mut all = Vec::new();
        for (_, of) in parts.iter() {
            if !self.is_whole(of, &mut HashSet::new()) {
                break;
            }
            all.push(self.memory(of));
        }
        self.written.insert(name.into(), format!("%{name} = type {{ {} }}\n", all.join(", ")));
    }
}
