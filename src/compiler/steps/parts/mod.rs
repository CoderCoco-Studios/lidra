//! What each type can do, as steps like any other function's: made only for the types
//! that a program uses.

use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use crate::compiler::steps::code::{self, Code, Line, *};
use crate::compiler::steps::shapes::{Layout, Shapes};

/// Consts that are worked out while building.
mod bake;
/// Values that the runtime works on where they stand, without knowing their type.
mod facts;
/// What lists, pools and maps can do.
mod holds;
/// What writes each type as JSON and reads it back.
mod json;
/// Values for tests: made up until they keep their rules, and mock data.
mod made_up;
/// What keeps, drops and shares what a type holds.
mod memory;
/// What tasks share, and work that gives a value of any type.
mod shared;
/// What compares, orders, hashes and shows values.
mod values;

pub use json::Json;
pub use memory::{numbered, set_fields};

impl Shapes<'_> {
    /// Makes the part of the program that has this name, if it is one that a type has.
    pub fn part(&mut self, word: &str) -> Option<Item> {
        if let Some(of) = self.anys.get(word).cloned() {
            return Some(self.any(&of));
        }
        if let Some((of, given)) = self.mocks.get(word).cloned() {
            return Some(self.mock(&of, &given));
        }
        if let Some((what, of)) = self.jsons.get(word).cloned() {
            return Some(self.json(what, &of));
        }
        word.match_indices('_').find_map(|(at, _)| {
            let types = self.named.get(&word[at + 1..])?.clone();
            let found = self.held(&word[..at], &types).or_else(|| self.shared(&word[..at], &types)).or_else(|| self.on_place(&word[..at], &types));
            if found.is_some() {
                return found;
            }
            let [of] = &types[..] else { return None };
            let of = self.plain(of);
            match &word[..at] {
                "keep" => Some(self.keep(&of)),
                "drop" => Some(self.drop(&of)),
                "same" => Some(self.same(&of)),
                "order" => Some(self.order(&of)),
                "hash" => Some(self.hash(&of)),
                "show" => Some(self.show(&of)),
                "end" => Some(self.end(&of)),
                "share" => Some(self.share(&of)),
                "inside" => Some(self.inside(&of)),
                "open" => Some(self.open(&of)),
                "bake" => Some(self.bake(&of)),
                _ => None,
            }
        })
    }
}

fn made_id(of: &Type) -> TypeId {
    if let Type::Made(id, _) = of { *id } else { 0 }
}

/// A rule's test on some parts of a value, each of which it takes over, and what to do
/// when the value breaks it.
pub fn unless_kept(shapes: &mut Shapes, rule: String, given: &[(Type, Code)], broken: Vec<Line>) -> Vec<Line> {
    let mut lines: Vec<Line> = given.iter().map(|(of, value)| Line::Do(call!(format!("keep_{}", shapes.name(of)), value))).collect();
    lines.push(when(Code::Call(rule, given.iter().map(|(_, value)| value.clone()).collect()).not(), broken));
    lines
}
