//! A value of a library, read from the bytes in which it crosses.

use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

#[derive(Debug, Clone, PartialEq)]
pub enum Held {
    Bool(bool),
    Whole(i128),
    Float(f64),
    /// A text, bytes, or what is said as a text, such as a `Decimal`.
    Text(Vec<u8>),
    None,
    Some(Box<Held>),
    /// A list or a set.
    List(Vec<Held>),
    Map(Vec<(Held, Held)>),
    Fields(Vec<Held>),
    Case(usize, Vec<Held>),
}

/// Reads a value of this type from the front of some bytes.
pub fn read(world: &World, of: &Type, from: &mut &[u8]) -> Option<Held> {
    fn part<const N: usize>(from: &mut &[u8]) -> Option<[u8; N]> {
        let (part, rest) = from.split_first_chunk::<N>()?;
        *from = rest;
        Some(*part)
    }
    let count = |from: &mut &[u8]| part::<4>(from).map(|part| u32::from_le_bytes(part) as usize);
    let text = |from: &mut &[u8]| {
        let size = count(from)?;
        let (text, rest) = from.split_at_checked(size)?;
        *from = rest;
        Some(Held::Text(text.to_vec()))
    };
    let fields = |fields: Vec<Field>, from: &mut &[u8]| fields.iter().map(|field| read(world, &field.of, from)).collect::<Option<Vec<_>>>();
    let known = &world.known;
    if world.said(of).is_some() {
        return text(from);
    }
    Some(match of {
        Type::Bool => Held::Bool(part::<1>(from)?[0] != 0),
        Type::Text | Type::Num(Num::Decimal) => return text(from),
        Type::Num(num) if num.is_float() => Held::Float(f64::from_le_bytes(part(from)?)),
        Type::Num(Num::UInt64) => Held::Whole(u64::from_le_bytes(part(from)?).into()),
        Type::Num(_) => Held::Whole(i64::from_le_bytes(part(from)?).into()),
        Type::Made(id, _) if *id == known.bytes => return text(from),
        Type::Made(id, inside) if *id == known.option => if part::<1>(from)?[0] == 0 { Held::None } else { Held::Some(read(world, &inside[0], from)?.into()) },
        Type::Made(id, inside) if *id == known.map => {
            let count = count(from)?;
            Held::Map((0..count).map(|_| Some((read(world, &inside[0], from)?, read(world, &inside[1], from)?))).collect::<Option<_>>()?)
        }
        Type::Made(id, inside) if *id == known.list || *id == known.set => {
            let count = count(from)?;
            Held::List((0..count).map(|_| read(world, &inside[0], from)).collect::<Option<_>>()?)
        }
        Type::Made(id, inside) => match &world.types[*id].kind {
            TypeKind::Named(base) => return read(world, base, from),
            TypeKind::Record(all) => Held::Fields(fields(world.fill_fields(*id, inside, all), from)?),
            TypeKind::Cases(_) => {
                let at = count(from)?;
                Held::Case(at, fields(world.case_fields(*id, inside, at), from)?)
            }
            TypeKind::Native => return None,
        },
        _ => return None,
    })
}
