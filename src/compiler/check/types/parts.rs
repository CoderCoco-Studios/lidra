//! Types built out of parts: the fields and rules that a record gets from the records
//! it includes, and what a function can ask of whatever has a part.

use std::collections::HashMap;

use crate::compiler::check::checker::{Checked, Checker};
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, ItemKind, Name, TypeDefKind};
use crate::compiler::check::typed::{Code, Fail, Fails, Type, TypeId};
use crate::compiler::check::world::{ErrorInfo, Field, Meaning, RuleInfo, TypeKind};

/// Warns of records that write the same fields again.
// @spec REUSE-020
pub fn alike(checked: &Checked) -> Vec<Problem> {
    let world = &checked.world;
    let mut records: Vec<(&Name, Vec<Field>)> = Vec::new();
    for (file, tree) in world.trees.iter().enumerate().skip(1).filter(|(_, tree)| tree.library.is_none() && tree.package == 0) {
        for item in &tree.items {
            let ItemKind::Type(def) = &item.kind else { continue };
            let TypeDefKind::Record(own) = &def.kind else { continue };
            let chosen = |name: &Name| crate::compiler::check::checker::promise(world.trees, file, &name.text).is_some_and(|(_, promise)| promise.kind == "choice");
            if def.keeps.iter().any(chosen) {
                continue;
            }
            let Some(id) = world.types.iter().position(|info| info.span == def.name.span) else { continue };
            // Those that a part gives are written once already.
            let fields = world.fields(id, &[]).unwrap_or_default().into_iter().filter(|field| own.iter().any(|own| own.name.text == field.name));
            records.push((&def.name, fields.collect()));
        }
    }
    let mut problems = Vec::new();
    for (at, (one, fields)) in records.iter().enumerate() {
        for (other, others) in &records[at + 1..] {
            let same: Vec<&str> = fields.iter().filter(|field| others.iter().any(|other| other.name == field.name && other.of == field.of)).map(|field| field.name.as_str()).collect();
            if let [first @ .., last] = &same[..] {
                if same.len() > 2 {
                    let what = format!("warning: {} and {} both have {} and {last}. Put them in a type and include it", one.text, other.text, first.join(", "));
                    problems.push(Problem::new(other.span, what).note("or, if they only look alike, say so with a choice under the module line, and keeps with its name after the type's name"));
                }
            }
        }
    }
    problems
}

/// A record that includes others, and where it is.
type Built<'a> = HashMap<TypeId, (usize, &'a tree::TypeDef)>;

impl<'a> Checker<'a> {
    /// Gives each record what it gets from its parts.
    pub fn parts(&mut self) {
        let mut built = Built::new();
        for (file, tree) in self.world.trees.iter().enumerate() {
            for item in &tree.items {
                let ItemKind::Type(def) = &item.kind else { continue };
                if def.includes.is_empty() {
                    continue;
                }
                if let Some(id) = self.world.types.iter().position(|info| info.span == def.name.span && info.name == def.name.text) {
                    built.insert(id, (file, def));
                }
            }
        }
        let mut waiting: Vec<TypeId> = built.keys().copied().collect();
        waiting.sort_unstable();
        for id in waiting {
            self.built(id, &mut built, &mut Vec::new());
        }
    }

    // @spec REUSE-001, REUSE-002, REUSE-004
    fn built(&mut self, id: TypeId, waiting: &mut Built<'a>, way: &mut Vec<TypeId>) {
        let Some((file, def)) = waiting.remove(&id) else { return };
        way.push(id);
        let mut parts: Vec<(usize, Span, TypeId)> = Vec::new();
        for (before, name) in &def.includes {
            self.file = file;
            let Some(part) = self.part(name) else { continue };
            if let Some(from) = way.iter().position(|earlier| *earlier == part) {
                let of = &self.world.types;
                let through: Vec<&str> = way[from + 1..].iter().map(|id| of[*id].name.as_str()).collect();
                let through = if through.is_empty() { String::new() } else { format!(", through {}", through.join(" and ")) };
                self.report(name.span, format!("{} includes itself{through}", of[part].name));
                continue;
            }
            self.built(part, waiting, way);
            parts.push((*before, name.span, part));
        }
        way.pop();
        self.file = file;
        self.put_together(id, def, &parts);
    }

    /// The record that a name stands for as a part.
    // @spec REUSE-004
    pub fn part(&mut self, name: &Name) -> Option<TypeId> {
        let Some(Meaning::Type(id)) = self.meaning(&name.text) else {
            if crate::compiler::check::declare::is_basic(&name.text) || self.meaning(&name.text).is_some() {
                self.report(name.span, format!("only a record can be included, and {} is not one", name.text));
            } else {
                self.unknown_type(name.span, &name.text);
            }
            return None;
        };
        self.uses(&name.text);
        let info = &self.world.types[id];
        let why = match &info.kind {
            TypeKind::Record(_) if self.world.is_app(id) || self.world.mock_of(id).is_some() || self.is_sealed(name.span, id) || self.world.is_held(id) => "is not one",
            TypeKind::Record(_) if !info.generics.is_empty() => {
                self.report(name.span, format!("{} holds a type of its own, so it cannot be included", name.text));
                return None;
            }
            TypeKind::Record(_) => return Some(id),
            TypeKind::Cases(_) => "is a type with cases",
            _ => "is not one",
        };
        self.report(name.span, format!("only a record can be included, and {} {why}", name.text));
        None
    }

    // @spec REUSE-001, REUSE-003, REUSE-005, REUSE-006
    fn put_together(&mut self, id: TypeId, def: &'a tree::TypeDef, parts: &[(usize, Span, TypeId)]) {
        let TypeDefKind::Record(trees) = &def.kind else { return };
        let mut own = self.world.fields(id, &[]).unwrap_or_default();
        // Its own type names stay as they are.
        if let TypeKind::Record(fields) = &self.world.types[id].kind {
            own.clone_from(fields);
        }
        let whole = &def.name.text;
        // Each field with the part it is from, or nothing for the record's own.
        let mut fields: Vec<(Field, Option<TypeId>)> = Vec::new();
        let mut firsts = Vec::new();
        let mut twice = Vec::new();
        for at in 0..=trees.len() {
            for (_, span, part) in parts.iter().filter(|(before, _, _)| *before == at) {
                firsts.push(fields.len());
                for field in self.world.fields(*part, &[]).unwrap_or_default() {
                    match fields.iter().find(|(earlier, _)| earlier.name == field.name) {
                        Some((_, from)) => twice.push((*span, "fields", field.name.clone(), *from, Some(*part))),
                        None => fields.push((field, Some(*part))),
                    }
                }
            }
            let Some(tree) = trees.get(at) else { continue };
            let Some(field) = own.iter().position(|field| field.name == tree.name.text).map(|at| own.remove(at)) else { continue };
            match fields.iter().find(|(earlier, _)| earlier.name == field.name) {
                Some((_, from)) => twice.push((tree.name.span, "fields", field.name.clone(), *from, None)),
                None => fields.push((field, None)),
            }
        }
        let mut rules: Vec<(RuleInfo<'a>, Option<TypeId>)> = Vec::new();
        let mut named: Vec<&(usize, Span, TypeId)> = parts.iter().collect();
        named.sort_by_key(|(before, _, _)| *before);
        for ((_, span, part), first) in named.into_iter().zip(firsts) {
            for at in 0..self.world.types[*part].rules.len() {
                let rule = &self.world.types[*part].rules[at];
                let (name, tree) = (rule.name.clone(), rule.tree);
                if let Some((_, from)) = rules.iter().find(|(earlier, _)| earlier.name == name) {
                    twice.push((*span, "rules", name, *from, Some(*part)));
                    continue;
                }
                let error = self.world.errors.len();
                self.copied.push((error, rule.error));
                self.world.errors.push(ErrorInfo { name: format!("{whole}.{name}"), file: self.file, span: *span, fields: vec![], words: &tree.why, code: Code::default() });
                rules.push((RuleInfo { name, tree, error, code: Code::default(), from: Some((*part, at, first)) }, Some(*part)));
            }
        }
        for rule in std::mem::take(&mut self.world.types[id].rules) {
            if let Some((_, from)) = rules.iter().find(|(earlier, _)| earlier.name == rule.name) {
                twice.push((rule.tree.name.span, "rules", rule.name.clone(), *from, None));
                continue;
            }
            rules.push((rule, None));
        }
        for (span, what, name, one, other) in twice {
            let from = |part: Option<TypeId>| part.map(|part| format!("from {}", self.world.types[part].name));
            let (one, other) = match (from(one), from(other)) {
                (None, Some(part)) | (Some(part), None) => (part, "its own".to_string()),
                (one, other) => (one.unwrap_or_default(), other.unwrap_or_default()),
            };
            self.report(span, format!("{whole} has two {what} called {name}, {one} and {other}"));
        }
        let info = &mut self.world.types[id];
        info.kind = TypeKind::Record(fields.into_iter().map(|(field, _)| field).collect());
        info.rules = rules.into_iter().map(|(rule, _)| rule).collect();
        info.parts = parts.iter().map(|(_, _, part)| *part).collect();
    }

    /// What making or copying a value of a type can fail with: the rules it can break.
    // @spec REUSE-013
    pub fn rule_fails(&self, of: &Type) -> Fails {
        match self.settled(of) {
            Type::Made(id, _) => self.world.types[id].rules.iter().map(|rule| Fail::Known(rule.error)).collect(),
            Type::Generic(id) if !self.world.generics[id].parts.is_empty() => Fails::from([Fail::Generic(id)]),
            _ => Fails::new(),
        }
    }

    /// Checks that a type has the parts that a function asks for.
    // @spec REUSE-011
    pub fn has_parts(&mut self, span: Span, name: &str, of: &Type, parts: &[TypeId]) {
        let of = self.settled(of);
        if matches!(of, Type::Wrong | Type::Never | Type::Open(_)) {
            return;
        }
        for part in parts.iter().filter(|part| !self.world.has_part(&of, **part)) {
            let (part, given) = (&self.world.types[*part].name, self.world.name(&of));
            let problem = Problem::new(span, format!("{name} needs a type that includes {part}, and {given} does not"));
            let problem = match &of {
                Type::Generic(id) if !self.world.generics[*id].errors => problem.note(format!("try: <{given}: {part}>")),
                Type::Made(id, _) if self.world.types[*id].file > 0 && matches!(self.world.types[*id].kind, TypeKind::Record(_)) => problem.note(format!("try: include {part} in type {given}")),
                _ => problem,
            };
            self.problems.push(problem);
        }
    }
}
