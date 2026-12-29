//! Tries a package: awkward values of each type go through it and back, and have to come
//! out equal.

use crate::compiler::check::held::Held;
use super::surface::Surface;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

/// How deep the values go of a type that holds others of its own kind.
const DEPTH: usize = 3;

/// A value for one type, by the type's place among those that cross.
pub struct Trial {
    pub at: usize,
    pub bytes: Vec<u8>,
}

/// The numbers that a language can hold.
pub struct Numbers {
    /// The largest `Int`.
    pub int: i128,
    /// The largest `UInt64`.
    pub natural: i128,
    /// Whether a number within `Json` is one of the language's own, which may have fewer digits.
    pub own_json: bool,
    /// Whether a `Duration` has nine digits after the point.
    pub own_duration: bool,
}

impl Default for Numbers {
    fn default() -> Numbers {
        Numbers { int: i64::MAX.into(), natural: u64::MAX.into(), own_json: false, own_duration: false }
    }
}

/// The values for every type.
// @spec CALLED-010
pub fn trials(world: &World, surface: &Surface, most: Numbers) -> Vec<Trial> {
    let writer = Awkward { world, most };
    let mut all = Vec::new();
    for (at, of) in surface.crossing().enumerate() {
        for held in writer.values(of, &mut Vec::new()) {
            let mut bytes = Vec::new();
            writer.write(of, &held, &mut bytes);
            all.push(Trial { at, bytes });
        }
    }
    all
}

/// A value as the library reads it.
pub fn bytes(world: &World, of: &Type, held: &Held) -> Vec<u8> {
    let mut bytes = Vec::new();
    Awkward { world, most: Numbers::default() }.write(of, held, &mut bytes);
    bytes
}

struct Awkward<'w> {
    world: &'w World<'w>,
    most: Numbers,
}

impl Awkward<'_> {
    /// What a named type is made from, unless it crosses as text.
    fn base(&self, of: &Type) -> Type {
        match of {
            Type::Made(id, _) if self.world.said(of).is_none() => match &self.world.types[*id].kind {
                TypeKind::Named(base) => self.base(base),
                _ => of.clone(),
            },
            of => of.clone(),
        }
    }

    fn values(&self, of: &Type, within: &mut Vec<Type>) -> Vec<Held> {
        let world = self.world;
        let known = &world.known;
        let texts = |all: &[&str]| all.iter().map(|text| Held::Text(text.as_bytes().to_vec())).collect::<Vec<_>>();
        if let Some(said) = world.said(of) {
            let such = said.what.split_once("such as ").map_or("", |(_, such)| such);
            return texts(&[such]);
        }
        if self.most.own_duration && matches!(of, Type::Made(id, _) if *id == known.duration) {
            return texts(&["0", "-0.1", "0.000000001", "123456789012"]);
        }
        let of = &self.base(of);
        match of {
            Type::Bool => vec![Held::Bool(true), Held::Bool(false)],
            Type::Text => texts(&["", "Zoë 👍🏽 \"\\\n", "\u{feff}a\0b\u{2028}", "\u{10ffff}e\u{301}"]),
            Type::Num(Num::Decimal) if self.most.own_json && within.iter().any(|outer| matches!(outer, Type::Made(id, _) if *id == known.json)) => texts(&["0", "-0.1", "123456789012345", "0.0000000001"]),
            Type::Num(Num::Decimal) => texts(&["0", "-0.1", "1234567890123456789012345678901234", "0.0000000001"]),
            Type::Num(Num::Float) => [0.1, -0.0, 1.0 / 3.0, f64::MAX, 5e-324, f64::NAN, f64::NEG_INFINITY].map(Held::Float).into(),
            Type::Num(Num::Float32) => [0.1f32, -0.0, f32::MAX, 1e-45, f32::NAN, f32::INFINITY].map(|n| Held::Float(n.into())).into(),
            Type::Num(num) => {
                let (least, most) = num.limits().unwrap_or_default();
                let most = most.min(if *num == Num::UInt64 { self.most.natural } else { self.most.int });
                [0, 1, least.max(-self.most.int - i128::from(self.most.int == i64::MAX.into())), most].map(Held::Whole).into()
            }
            Type::Made(id, _) if *id == known.bytes => vec![Held::Text(vec![]), Held::Text((0..=255).collect())],
            Type::Made(..) if within.iter().filter(|outer| *outer == of).count() >= DEPTH => vec![],
            Type::Made(id, inside) => {
                within.push(of.clone());
                let made = self.values_made(*id, inside, within);
                within.pop();
                made
            }
            _ => vec![],
        }
    }

    fn values_made(&self, id: TypeId, inside: &[Type], within: &mut Vec<Type>) -> Vec<Held> {
        let world = self.world;
        let known = &world.known;
        if id == known.option {
            return [Held::None].into_iter().chain(self.values(&inside[0], within).into_iter().map(|held| Held::Some(held.into()))).collect();
        }
        if id == known.list {
            return vec![Held::List(vec![]), Held::List(self.values(&inside[0], within))];
        }
        // A key is there once, and languages differ on whether 0 is -0 there.
        let keys = |within: &mut Vec<Type>| {
            let mut keys: Vec<Held> = Vec::new();
            for held in self.values(&inside[0], within) {
                if held.is_a_key() && !keys.contains(&held) {
                    keys.push(held);
                }
            }
            keys
        };
        if id == known.set {
            return vec![Held::List(vec![]), Held::List(keys(within))];
        }
        if id == known.map {
            let (keys, values) = (keys(within), self.values(&inside[1], within));
            let all = if values.is_empty() { vec![] } else { keys.into_iter().zip(values.into_iter().cycle()).collect() };
            return vec![Held::Map(vec![]), Held::Map(all)];
        }
        match &world.types[id].kind {
            TypeKind::Record(_) => self.fields(&world.fields(id, inside).unwrap_or_default(), within).into_iter().map(Held::Fields).collect(),
            TypeKind::Cases(cases) => (0..cases.len()).flat_map(|at| self.fields(&world.case_fields(id, inside, at), within).into_iter().map(move |fields| Held::Case(at, fields))).collect(),
            _ => vec![],
        }
    }

    /// Fields together, so many times that each value of each was there.
    fn fields(&self, fields: &[Field], within: &mut Vec<Type>) -> Vec<Vec<Held>> {
        let each: Vec<Vec<Held>> = fields.iter().map(|field| self.values(&field.of, within)).collect();
        if each.iter().any(Vec::is_empty) {
            return vec![];
        }
        let count = each.iter().map(Vec::len).max().unwrap_or(1);
        (0..count).map(|at| each.iter().map(|values| values[at % values.len()].clone()).collect()).collect()
    }

    fn write(&self, of: &Type, held: &Held, to: &mut Vec<u8>) {
        let world = self.world;
        let of = &self.base(of);
        let count = |to: &mut Vec<u8>, count: usize| to.extend((count as u32).to_le_bytes());
        match (held, of) {
            (Held::Bool(it), _) => to.push(u8::from(*it)),
            (Held::Whole(it), _) => to.extend((*it as u64).to_le_bytes()),
            (Held::Float(it), _) => to.extend(it.to_le_bytes()),
            (Held::Text(it), _) => {
                count(to, it.len());
                to.extend(it);
            }
            (Held::None, _) => to.push(0),
            (Held::Some(it), Type::Made(_, inside)) => {
                to.push(1);
                self.write(&inside[0], it, to);
            }
            // Not every language keeps the order of a set, so its values go in that of their bytes.
            (Held::List(items), Type::Made(id, inside)) if *id == world.known.set => {
                count(to, items.len());
                let mut each: Vec<Vec<u8>> = items.iter().map(|item| bytes(world, &inside[0], item)).collect();
                each.sort();
                to.extend(each.concat());
            }
            (Held::List(items), Type::Made(_, inside)) => {
                count(to, items.len());
                items.iter().for_each(|item| self.write(&inside[0], item, to));
            }
            (Held::Map(items), Type::Made(_, inside)) => {
                count(to, items.len());
                for (key, value) in items {
                    self.write(&inside[0], key, to);
                    self.write(&inside[1], value, to);
                }
            }
            (Held::Fields(items), Type::Made(id, inside)) => world.fields(*id, inside).unwrap_or_default().iter().zip(items).for_each(|(field, item)| self.write(&field.of, item, to)),
            (Held::Case(at, items), Type::Made(id, inside)) => {
                count(to, *at);
                world.case_fields(*id, inside, *at).iter().zip(items).for_each(|(field, item)| self.write(&field.of, item, to));
            }
            _ => {}
        }
    }
}

impl Held {
    /// Whether every language takes it as the same key again.
    fn is_a_key(&self) -> bool {
        match self {
            Held::Float(it) => !it.is_nan() && (*it != 0.0 || it.is_sign_positive()),
            Held::Some(it) => it.is_a_key(),
            Held::List(items) | Held::Fields(items) | Held::Case(_, items) => items.iter().all(Held::is_a_key),
            Held::Map(items) => items.iter().all(|(key, value)| key.is_a_key() && value.is_a_key()),
            _ => true,
        }
    }
}
