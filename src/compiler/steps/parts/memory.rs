//! What keeps, drops and shares what a type holds.

use super::*;

impl Shapes<'_> {
    /// A function that works on a value of a type, small enough to be put where it is called.
    pub(super) fn small(&mut self, gives: Option<Of>, of: &Type, takes: &[&str], body: Vec<Line>) -> Item {
        let own = self.of(of);
        let takes = takes.iter().map(|name| (if *name == "to" { native("text") } else { own.clone() }, name.to_string())).collect();
        Item::Function(Function { small: true, ..Function::new(gives, takes, body) })
    }

    pub(super) fn keep(&mut self, of: &Type) -> Item {
        let body = self.counting(of, "keep");
        self.small(None, of, &["it"], body)
    }

    pub(super) fn drop(&mut self, of: &Type) -> Item {
        let body = self.counting(of, "drop");
        self.small(None, of, &["it"], body)
    }

    fn counting(&mut self, of: &Type, what: &str) -> Vec<Line> {
        match of {
            _ if self.is_plain(of) => vec![],
            Type::Made(id, inside) if *id == self.world.known.option => {
                let one = call!(format!("{what}_{}", self.name(&inside[0])), name("it").part("value"));
                vec![when(name("it").part("has"), vec![Line::Do(one)])]
            }
            _ => vec![Line::Do(call!(what, "it"))],
        }
    }

    /// Lets go of everything inside a record or case, and of its memory.
    pub(super) fn end(&mut self, of: &Type) -> Item {
        let it = name("it").cast(self.of(of));
        let parts = self.parts(of);
        let is_record = matches!(of, Type::Made(id, _) if matches!(self.world.types[*id].kind, TypeKind::Record(_)));
        let drops = |shapes: &mut Self, fields: &[Field], from: Code| -> Vec<Line> {
            let held = fields.iter().enumerate().filter(|(_, field)| !shapes.is_plain(&field.of)).collect::<Vec<_>>();
            held.into_iter().map(|(at, field)| Line::Do(call!(format!("drop_{}", shapes.name(&field.of)), from.clone().through(format!("f{at}"))))).collect()
        };
        let mut body = if is_record {
            drops(self, &parts[0], it)
        } else {
            let mut arms = Vec::new();
            for (case, fields) in parts.iter().enumerate() {
                let from = name("it").cast(whole(self.case(of, case)));
                arms.push((case, drops(self, fields, from)));
            }
            arms.retain(|(_, arm)| !arm.is_empty());
            vec![Line::Switch { on: it.through("tag"), arms, other: None }]
        };
        body.push(Line::Do(call!("free", "it")));
        Item::Function(Function::new(None, vec![(native("head"), "it".into())], body))
    }

    /// Marks a value, and what it holds, as held by several threads.
    // @spec MEM-020
    pub(super) fn share(&mut self, of: &Type) -> Item {
        let it = || name("it");
        let body = match of {
            _ if self.is_plain(of) => vec![],
            Type::Function(_) => vec![when(it(), vec![Line::Do(call!("share", it(), it().through("share")))])],
            Type::Error(_) | Type::AnyError => vec![when(it(), vec![Line::Do(call!("share", it(), it().through("kind").through("share")))])],
            Type::Made(id, inside) if *id == self.world.known.option => {
                let one = call!(format!("share_{}", self.name(&inside[0])), it().part("value"));
                vec![when(it().part("has"), vec![Line::Do(one)])]
            }
            // What access, a queue or a `Locked` holds is marked as it goes in.
            Type::Made(id, inside) => {
                let known = &self.world.known;
                let holds = [known.list, known.map, known.set].contains(id) && inside.iter().any(|inner| !self.is_plain(inner));
                let native = matches!(self.world.types[*id].kind, TypeKind::Native);
                let counts = |fields: Vec<Field>| fields.iter().any(|field| !self.is_plain(&field.of));
                let inside = if native && !holds || !native && !counts(self.parts(of).concat()) { Code::None } else { name(format!("inside_{}", self.name(of))) };
                vec![Line::Do(call!("share", it(), inside))]
            }
            _ => vec![Line::Do(call!("share", it(), Code::None))],
        };
        self.small(None, of, &["it"], body)
    }

    /// Marks what a list, a map, a record or a case holds.
    pub(super) fn inside(&mut self, of: &Type) -> Item {
        let own = self.of(of);
        let it = name("it").cast(own.clone());
        let known = self.world.known;
        let Type::Made(id, held) = of else { return Item::Function(Function::new(None, vec![], vec![])) };
        let share = |shapes: &mut Self, of: &Type, what: Code| Line::Do(call!(format!("share_{}", shapes.name(of)), what));
        let mut body = Vec::new();
        if *id == known.list {
            let one = share(self, &held[0], it.clone().through("items").item("i"));
            body.push(count("i", it.through("count"), vec![one]));
        } else if *id == known.map || *id == known.set {
            let entry = || name("map").through("entries").item("i");
            let mut shares = vec![share(self, &held[0], entry().part("key"))];
            shares.extend(held.get(1).map(|value| share(self, value, entry().part("value"))));
            body.push(let_("map", own, it));
            body.push(count("i", name("map").through("used"), vec![when(entry().part("live"), shares)]));
        } else {
            let is_record = matches!(self.world.types[*id].kind, TypeKind::Record(_));
            for (case, fields) in self.parts(of).iter().enumerate() {
                let from = if is_record { it.clone() } else { name("it").cast(whole(self.case(of, case))) };
                let counted: Vec<usize> = (0..fields.len()).filter(|at| !self.is_plain(&fields[*at].of)).collect();
                let shares: Vec<Line> = counted.iter().map(|at| share(self, &fields[*at].of, from.clone().through(format!("f{at}")))).collect();
                if is_record {
                    body.extend(shares);
                } else if !shares.is_empty() {
                    body.push(when(it.clone().through("tag").is(case), shares));
                }
            }
        }
        Item::Function(Function::new(None, vec![(native("head"), "it".into())], body))
    }

    /// The type of one field of a record.
    pub fn field(&self, of: &Type, index: usize) -> Type {
        self.parts(of).into_iter().next().and_then(|fields| fields.into_iter().nth(index)).map_or(Type::Nothing, |field| field.of)
    }

    /// The record itself if nothing else holds it, or a copy.
    // @spec MEM-011, MEM-013
    pub(super) fn open(&mut self, of: &Type) -> Item {
        let own = self.of(of);
        let mut body = vec![when(call!("alone", "it"), vec![give("it")])];
        body.push(let_("copy", own.clone(), self.room(of)));
        for (at, field) in self.parts(of).concat().iter().enumerate() {
            let part = || name("copy").through(format!("f{at}"));
            body.push(set(part(), name("it").through(format!("f{at}"))));
            body.push(Line::Do(call!(format!("keep_{}", self.name(&field.of)), part())));
        }
        body.extend([Line::Do(call!("drop", "it")), give("copy")]);
        Item::Function(Function::new(Some(own.clone()), vec![(own, "it".into())], body))
    }

    /// New memory for a record.
    pub fn room(&mut self, of: &Type) -> Code {
        let name = self.name(of);
        call!("make", Code::Size(Of::Whole(name.clone())), format!("end_{name}"))
    }

    /// New memory for a case, which has `made` as its variable, and its tag.
    pub fn case_room(&mut self, of: &Type, case: usize) -> Vec<Line> {
        let (whole_name, own) = (self.name(of), self.case(of, case));
        vec![let_("made", whole(&own), call!("make", Code::Size(Of::Whole(own)), format!("end_{whole_name}"))), set(name("made").through("tag"), case)]
    }

    /// Lines that make a record of its fields and give it to whoever wants it.
    pub fn record_of(&mut self, of: &Type, given: Vec<Code>, then: impl FnOnce(Code) -> Vec<Line>) -> Vec<Line> {
        if self.is_plain(of) {
            return then(made(self.of(of), given));
        }
        let mut lines = vec![let_("made", self.of(of), self.room(of))];
        lines.extend(set_fields("made", given));
        lines.extend(then(name("made")));
        lines
    }
}

/// Fills the fields of what stands behind an address.
pub fn set_fields(to: &str, given: Vec<Code>) -> Vec<Line> {
    given.into_iter().enumerate().map(|(at, value)| set(name(to).through(format!("f{at}")), value)).collect()
}

/// `f0`, `f1` and so on.
pub fn numbered(start: &str, count: usize) -> Vec<Code> {
    (0..count).map(|at| name(format!("{start}{at}"))).collect()
}
