//! Finds what a library offers to other languages, and why something in it cannot be offered.

use crate::compiler::check::checker::{self, Checked};
use crate::languages::imports::libraries::Libraries;
use crate::languages::imports::packages;
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{From, ItemKind, Name, SaysKind};
pub use crate::compiler::check::surface::{Access, Offered, Surface};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::collections::{BTreeSet, HashSet};

/// What is in the way, and what to write instead.
type Bar = (String, &'static str);

const DATA: &str = "data, such as a record or a list";

impl Surface {
    // @spec CALLED-009, CALLED-020, CALLED-022
    pub fn of(checked: &Checked, libraries: &Libraries) -> Result<Surface, Vec<Problem>> {
        let world = &checked.world;
        let tree = &world.trees[1];
        let start = tree.module.as_ref().map_or(Span::new(1, 0, 0), |module| module.span);
        if world.app.is_some() {
            return Err(vec![Problem::new(start, "an app cannot be exported").note("try: a module with its types and functions, which the app imports")]);
        }
        let goal = tree.module.as_ref().and_then(|module| tree.goals.iter().find(|goal| goal.name.text == module.goal.text));
        let mut surface = Surface { name: tree.module.as_ref().map_or(String::new(), |module| module.name.text.clone()), goal: goal.map_or(String::new(), |goal| world.why(&goal.why)), ..Surface::default() };
        surface.reaches = reaches(world);
        let mut problems = Vec::new();
        let mut errors = BTreeSet::new();
        for item in tree.items.iter().filter(|item| item.export.is_some()) {
            let named = |name: &Name| world.names[1].get(&name.text).copied();
            match &item.kind {
                ItemKind::Function(function) => {
                    let Some(id) = world.functions.iter().position(|info| std::ptr::eq(info.tree, function)) else { continue };
                    match surface.offer(world, id, libraries) {
                        Ok(offered) => surface.functions.push(offered),
                        Err(problem) => problems.push(problem),
                    }
                }
                ItemKind::Type(def) => {
                    let Some(Meaning::Type(id)) = named(&def.name) else { continue };
                    // One with names in `< >` comes along where a function fills them in.
                    if !def.generics.is_empty() {
                        continue;
                    }
                    let of = Type::Made(id, vec![]);
                    match world.not_offered(&of) {
                        Some((what, instead)) => problems.push(Problem::new(def.name.span, format!("{} cannot be exported, because {what}", def.name.text)).note(format!("instead: {instead}"))),
                        None => surface.add(world, &of),
                    }
                }
                ItemKind::Error(def) => {
                    let Some(Meaning::Error(id)) = named(&def.name) else { continue };
                    errors.insert(id);
                }
                ItemKind::Const(def) => {
                    let Some(Meaning::Const(id)) = named(&def.name) else { continue };
                    let of = &world.consts[id].of;
                    match world.not_offered(of) {
                        Some((what, instead)) => problems.push(Problem::new(def.name.span, format!("{} cannot be exported, because {what}", def.name.text)).note(format!("instead: {instead}"))),
                        None => {
                            surface.add(world, of);
                            surface.consts.push(id);
                        }
                    }
                }
                _ => {}
            }
        }
        errors.extend(surface.functions.iter().flat_map(|function| &function.errors));
        errors.extend(surface.types.iter().flat_map(|of| rules_in(world, of)));
        for id in errors {
            let error = &world.errors[id];
            for field in &error.fields {
                match world.not_offered(&field.of) {
                    Some((what, instead)) => problems.push(Problem::new(error.span, format!("{} cannot be exported, because its {} is no data: {what}", error.name, field.name)).note(format!("instead: {instead}"))),
                    None => surface.add(world, &field.of),
                }
            }
            surface.errors.push(id);
        }
        if problems.is_empty() && surface.functions.is_empty() && surface.types.is_empty() && surface.consts.is_empty() {
            problems.push(Problem::new(start, "this file exports nothing, so there is nothing for another language").note("try: export fn ..."));
        }
        if problems.is_empty() { Ok(surface) } else { Err(problems) }
    }

    /// The first function that has to run outside WebAssembly, and why.
    // @spec CALLED-003, CALLED-004
    pub fn native(&self) -> Option<(&Offered, &str)> {
        self.functions.iter().find_map(|function| Some((function, function.outside.as_deref()?)))
    }

    /// What each package that the program promises will be.
    // @spec CALLED-005
    pub fn summary(&self, world: &World, exports: &[(String, Option<String>)]) -> String {
        let js = match self.native() {
            Some((function, why)) => {
                let span = world.functions[function.id].tree.name.span;
                format!(", for Node only, because {} {why} ({}:{})", function.name, world.files.of(span).name, world.files.line(span))
            }
            None => ", for Node and browsers".into(),
        };
        exports.iter().map(|(language, _)| format!("\nexports {language}: yes{}.", if language == "js" { &js } else { "" })).collect()
    }

    fn offer(&mut self, world: &World, id: FunctionId, libraries: &Libraries) -> Result<Offered, Problem> {
        let info = &world.functions[id];
        let refuse = |span: Span, what: String, instead: &str| Err(Problem::new(span, format!("{} cannot be exported, because {what}", info.name)).note(format!("instead: {instead}")));
        if let Some(open) = info.tree.generics.first() {
            return refuse(open.name.span, format!("its {} is left open", open.name.text), "a function for each type that is wanted");
        }
        // @spec ACCESS-017
        if let Some(exits) = info.tree.exits.first() {
            let problem = Problem::new(exits.span, format!("{} can end the whole program, and a library must not end the one that calls it", info.name));
            return Err(problem.note("instead: an error after fails, which the caller can handle"));
        }
        let mut errors: BTreeSet<ErrorId> = known(&info.fails).collect();
        let mut given = Vec::new();
        for (param, written) in info.params.iter().zip(&info.tree.params) {
            let span = written.name.span;
            if let Type::Lent(_) = param.of {
                return refuse(span, format!("its {} is lent", param.name), "an input, and the new value as the result");
            }
            if let Type::Function(function) = &param.of {
                for of in function.params.iter().map(|(_, of)| of).chain([&function.result]).filter(|of| **of != Type::Nothing) {
                    if let Some((what, instead)) = world.not_offered(of) {
                        return refuse(span, format!("its {} works with what is no data: {what}", param.name), instead);
                    }
                    self.add(world, of);
                }
                errors.extend(known(&function.fails));
                continue;
            }
            if let Some((what, instead)) = world.not_offered(&param.of).filter(|_| world.access(&param.of).is_none()) {
                return refuse(span, format!("for its {}, {what}", param.name), instead);
            }
            if let Some(access) = world.access(&param.of) {
                if !self.access.contains(&access) {
                    self.access.push(access);
                }
                continue;
            }
            self.add(world, &param.of);
            given.push(&param.of);
        }
        if info.result != Type::Nothing {
            if let Some((what, instead)) = world.not_offered(&info.result) {
                return refuse(info.tree.name.span, format!("for its result, {what}"), instead);
            }
            self.add(world, &info.result);
        }
        if let Some(span) = serves(world, id) {
            return refuse(span, "it can call Network.serve here, which has no end".into(), "a program of its own");
        }
        let given_access = info.params.iter().find_map(|param| world.access(&param.of)).map(|access| format!("is given system.{}", access.name));
        let outside = given_access.or_else(|| used(world, id).into_iter().find_map(|library| Some(format!("uses {}, {}", library.name, libraries.outside(library)?))));
        errors.extend(given.into_iter().flat_map(|of| rules_in(world, of)));
        Ok(Offered { id, name: info.name.clone(), params: info.params.clone(), result: info.result.clone(), errors: errors.into_iter().collect(), outside, deep: goes_deep(world, id), reasons: reasons(world, id) })
    }

    /// Notes a type and all that it is made from.
    fn add(&mut self, world: &World, of: &Type) {
        self.add_inside(world, of, &mut Vec::new());
        if !world.is_offered_by_name(of) && !self.others.contains(of) {
            self.others.push(of.clone());
        }
    }

    fn add_inside(&mut self, world: &World, of: &Type, within: &mut Vec<Type>) {
        if within.contains(of) || self.types.contains(of) {
            return;
        }
        within.push(of.clone());
        world.parts_of(of).iter().for_each(|part| self.add_inside(world, part, within));
        within.pop();
        if world.is_offered_by_name(of) {
            self.types.push(of.clone());
        }
    }
}

/// What each import of a library in another language lets it reach, and needs to run.
// @spec CALLED-024
fn reaches(world: &World) -> Vec<String> {
    let mut lines = Vec::new();
    for import in world.trees[1..].iter().filter(|tree| tree.library.is_none()).flat_map(|tree| &tree.imports) {
        let From::Library { library, says, .. } = &import.from else { continue };
        let reach = says.iter().find_map(|says| match &says.kind {
            SaysKind::Access(names) => Some(names.iter().map(|name| name.text.as_str()).collect::<Vec<_>>().join(", ")),
            SaysKind::AccessEverything(why) => Some(format!("everything: {}", world.why(why))),
            _ => None,
        });
        let mut line = format!("It uses {} for {}, which may reach {}.", library.name, packages::language_name(&library.language), reach.unwrap_or("nothing outside it".into()));
        if let Some(runtime) = packages::runtime_of(&library.language) {
            line += &format!(" The machine that runs it needs {}.", packages::runtime_name(runtime));
        }
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines
}

fn known(fails: &Fails) -> impl Iterator<Item = ErrorId> + '_ {
    fails.iter().filter_map(|fail| if let Fail::Known(id) = fail { Some(*id) } else { None })
}

/// The errors of every rule that a value of this type must keep.
pub fn rules_in(world: &World, of: &Type) -> Vec<ErrorId> {
    let mut seen = HashSet::new();
    let mut waiting = vec![of.clone()];
    let mut errors = Vec::new();
    while let Some(of) = waiting.pop() {
        if !seen.insert(of.clone()) {
            continue;
        }
        if let (Type::Made(id, _), None) = (&of, world.said(&of)) {
            errors.extend(world.types[*id].rules.iter().map(|rule| rule.error));
        }
        waiting.extend(world.parts_of(&of));
    }
    errors
}

/// A function and all that it can reach.
fn reached(world: &World, id: FunctionId) -> Vec<FunctionId> {
    let mut seen = HashSet::from([id]);
    let mut reached = vec![id];
    let mut at = 0;
    while at < reached.len() {
        reached.extend(world.functions[reached[at]].calls.iter().filter(|next| seen.insert(**next)));
        at += 1;
    }
    reached
}

/// The libraries of other languages that a function can reach.
fn used<'t>(world: &World<'t>, id: FunctionId) -> Vec<&'t crate::compiler::ast::tree::Library> {
    let mut used = Vec::new();
    for library in reached(world, id).iter().filter_map(|id| world.trees[world.functions[*id].file].library.as_ref()) {
        if !used.contains(&library) {
            used.push(library);
        }
    }
    used
}

/// Whether a function or one that it can reach calls itself, or a library of another
/// language, whose calls take room that nobody has counted.
fn goes_deep(world: &World, id: FunctionId) -> bool {
    reached(world, id).iter().any(|id| world.functions[*id].tree.recursive.is_some()) || !used(world, id).is_empty()
}

/// Where a function or one that it can reach serves the network.
fn serves(world: &World, id: FunctionId) -> Option<Span> {
    reached(world, id).iter().filter(|id| world.functions[**id].file > 0).flat_map(|id| &world.functions[*id].meets).find(|(_, met)| world.functions[*met].calls.iter().any(|id| world.functions[*id].name == "network_serve")).map(|(span, _)| *span)
}

fn reasons(world: &World, id: FunctionId) -> Vec<String> {
    let info = &world.functions[id];
    let own = world.trees[info.file].reasons_on(&info.tree.name);
    let tree = &world.trees[info.file];
    let of_file = tree.module.as_ref().and_then(|module| tree.goals.iter().find(|goal| goal.name.text == module.goal.text)).map(|goal| &goal.why);
    let mut reasons: Vec<String> = own.and_then(|own| own.goal.as_ref()).or(of_file).map(|goal| world.why(goal)).into_iter().collect();
    let rules = own.into_iter().flat_map(|own| &own.promises).filter(|promise| promise.kind == "rule");
    let kept = info.tree.keeps.iter().filter_map(|name| checker::promise(world.trees, info.file, &name.text)).map(|(_, promise)| promise);
    for promise in rules.chain(kept) {
        let line = world.promise(promise);
        if !reasons.contains(&line) {
            reasons.push(line);
        }
    }
    reasons
}

impl World<'_> {
    /// What an error means, for the documentation. One that passes on the words of another
    /// library has none of its own.
    pub fn meaning(&self, error: ErrorId) -> String {
        match self.why(self.errors[error].words) {
            words if words == "{said}" => "A library that this one uses failed, and said why.".into(),
            words => words,
        }
    }

    /// What a type is for, and its rules, in the words of its file.
    // @spec CALLED-022
    pub fn about_type(&self, id: TypeId) -> Vec<String> {
        let info = &self.types[id];
        let written = self.trees[info.file].items.iter().find_map(|item| match &item.kind {
            ItemKind::Type(def) if def.name.span == info.span || def.name.text == info.name => Some(def),
            _ => None,
        });
        let goal = written.and_then(|def| self.trees[info.file].reasons_on(&def.name)).and_then(|own| own.goal.as_ref());
        let rules = info.rules.iter().map(|rule| format!("rule {}: {}", rule.name, self.why(&rule.tree.why)));
        info.why.into_iter().chain(goal).map(|why| self.why(why)).chain(rules).collect()
    }

    /// Why a type cannot go to another language or come from one, or nothing if it can.
    fn not_offered(&self, of: &Type) -> Option<Bar> {
        self.not_offered_inside(of, &mut Vec::new())
    }

    fn not_offered_inside(&self, of: &Type, seen: &mut Vec<Type>) -> Option<Bar> {
        if seen.contains(of) {
            return None;
        }
        seen.push(of.clone());
        let bar = |what: String, instead| Some((what, instead));
        match of {
            Type::Function(_) => bar("a function is not data".into(), DATA),
            Type::Error(_) | Type::AnyError => bar(format!("{} is an error, which is not data", self.name(of)), "a type with the error's fields"),
            Type::Range(_) => bar("a range is not data".into(), "where it starts and ends, as two numbers"),
            Type::Lent(_) => bar("what is lent is not data".into(), DATA),
            Type::Generic(_) => bar(format!("{} is left open", self.name(of)), "a type for each that is wanted"),
            Type::Made(id, inside) => {
                let known = &self.known;
                let info = &self.types[*id];
                if self.is_held(*id) {
                    return bar(format!("{} stays in the library that it comes from", self.a(of)), DATA);
                }
                if [known.screen, known.view].contains(id) || info.file == 0 && info.name == "Agents" {
                    return bar(format!("{} belongs to a program", self.a(of)), "a program of its own");
                }
                if self.said(of).is_some() {
                    return None;
                }
                if info.kind_is_native() && ![known.list, known.map, known.set, known.bytes].contains(id) || *id == known.pool || *id == known.reference {
                    return bar(format!("{} is not data", self.a(of)), DATA);
                }
                // Another language says that nothing is there in one way only.
                if *id == known.option && self.plainly_optional(&inside[0]) {
                    return bar(format!("{} cannot say which of the two holds nothing", self.a(of)), "a type with cases");
                }
                self.parts_of(of).iter().find_map(|part| self.not_offered_inside(part, seen))
            }
            _ => None,
        }
    }

    fn plainly_optional(&self, of: &Type) -> bool {
        match of {
            Type::Made(id, _) if *id == self.known.option || *id == self.known.json => true,
            Type::Made(id, _) => matches!(&self.types[*id].kind, TypeKind::Named(base) if self.plainly_optional(base)),
            _ => false,
        }
    }
}

impl TypeInfo<'_> {
    fn kind_is_native(&self) -> bool {
        matches!(self.kind, TypeKind::Native)
    }
}
