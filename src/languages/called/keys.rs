//! Keys that a language would not find again: those that can change, or that are only
//! equal to themselves.

use super::surface::Surface;
use super::Language;
use crate::compiler::check::checker::Checked;
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

/// What a language cannot be given for its keys, though others can.
// @spec CALLED-008, CALLED-009
pub fn bars(checked: &Checked, surface: &Surface, language: Language) -> Vec<Problem> {
    let world = &checked.world;
    let known = &world.known;
    let (name, loose, words) = match language {
        Language::Python => ("Python", vec![known.list, known.map, known.set, known.json], "a list, a map or a set"),
        Language::Java => ("Java", vec![known.bytes], "Bytes"),
        _ => return vec![],
    };
    let (mut bars, mut named) = (Vec::new(), Vec::new());
    let mut look = |span: Span, what: &str, of: &Type| {
        if let Some((of, is_map)) = loose_key(world, &loose, of, &mut Vec::new()).filter(|(of, _)| !named.contains(of)) {
            let what = format!("{what} cannot go to {name}, because {} of {} cannot be {words} there", if is_map { "a key" } else { "a value" }, world.a(&of));
            bars.push(Problem::new(span, what).note(if is_map { "instead: a list of records, each with the key and its value" } else { "instead: a list" }));
            named.push(of);
        }
    };
    for function in &surface.functions {
        let types = function.params.iter().map(|param| &param.of).chain([&function.result]);
        types.for_each(|of| look(world.functions[function.id].tree.name.span, &function.name, of));
    }
    surface.consts.iter().for_each(|id| look(world.consts[*id].span, &world.consts[*id].name, &world.consts[*id].of));
    surface.errors.iter().map(|id| &world.errors[*id]).for_each(|error| error.fields.iter().for_each(|field| look(error.span, &error.name, &field.of)));
    for of in &surface.types {
        if let Type::Made(id, _) = of {
            look(world.types[*id].span, &world.types[*id].name, of);
        }
    }
    bars
}

/// A map or a set in a type whose keys hold one of these, and whether it is a map.
fn loose_key(world: &World, loose: &[TypeId], of: &Type, seen: &mut Vec<Type>) -> Option<(Type, bool)> {
    let known = &world.known;
    if seen.contains(of) {
        return None;
    }
    seen.push(of.clone());
    if let Type::Function(given) = of {
        return given.params.iter().map(|(_, of)| of).chain([&given.result]).find_map(|of| loose_key(world, loose, of, seen));
    }
    if let Type::Made(id, inside) = of {
        if [known.map, known.set].contains(id) && holds(world, loose, &inside[0], &mut Vec::new()) {
            return Some((of.clone(), *id == known.map));
        }
    }
    world.parts_of(of).iter().find_map(|part| loose_key(world, loose, part, seen))
}

fn holds(world: &World, loose: &[TypeId], of: &Type, seen: &mut Vec<Type>) -> bool {
    if seen.contains(of) {
        return false;
    }
    seen.push(of.clone());
    matches!(of, Type::Made(id, _) if loose.contains(id)) || world.parts_of(of).iter().any(|part| holds(world, loose, part, seen))
}
