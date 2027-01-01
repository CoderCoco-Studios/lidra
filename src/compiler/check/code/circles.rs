//! Finds functions that call themselves, and checks that they say so and can stop.

use crate::compiler::check::checker::Checker;
use crate::compiler::ast::tree::Role;
use crate::compiler::check::typed::*;
use std::collections::{HashSet, VecDeque};

impl Checker<'_> {
    // @spec FLOW-043, FLOW-044
    pub fn circles(&mut self) {
        let mut seen: HashSet<FunctionId> = HashSet::new();
        for id in 0..self.world.functions.len() {
            let info = &self.world.functions[id];
            let (tree, name) = (info.tree, info.name.clone());
            if info.file == 0 || tree.role == Role::Action || seen.contains(&id) {
                continue;
            }
            self.file = info.file;
            let Some(way) = self.way(id, id) else {
                if let Some(marked) = tree.recursive {
                    self.report(marked, format!("{name} is marked recursive, but never calls itself"));
                }
                continue;
            };
            // @spec VIEW-011
            if tree.role == Role::View {
                let names: Vec<&str> = [vec![id], way, vec![id]].iter().flatten().map(|id| self.world.functions[*id].name.as_str()).collect();
                self.report(tree.name.span, format!("a view cannot show itself: {}", names.join(", ")));
                seen.extend((0..self.world.functions.len()).filter(|other| self.way(id, *other).is_some() && self.way(*other, id).is_some()));
                continue;
            }
            let circle: Vec<FunctionId> = (0..self.world.functions.len()).filter(|other| *other == id || self.way(id, *other).is_some() && self.way(*other, id).is_some()).collect();
            seen.extend(&circle);
            let unmarked = |other: &&FunctionId| self.world.functions[**other].tree.recursive.is_none();
            if let Some(unmarked) = circle.iter().find(unmarked).copied() {
                let way = if unmarked == id { way } else { self.way(unmarked, unmarked).unwrap_or_default() };
                let through: Vec<&str> = way.iter().map(|id| self.world.functions[*id].name.as_str()).collect();
                let name = &self.world.functions[unmarked].name;
                let message = if through.is_empty() {
                    format!("{name} calls itself. Use a loop, or mark it recursive if its data is nested")
                } else {
                    format!("{name} calls itself through {}. Use a loop, or mark each of them recursive if their data is nested", through.join(", then "))
                };
                self.report(self.world.functions[unmarked].tree.name.span, message);
                continue;
            }
            if circle.iter().all(|other| self.world.functions[*other].tree.ends.is_none()) {
                self.report(tree.name.span, format!("nothing says where {name} stops calling itself. Add a line such as ends \"At zero.\""));
            }
            for other in &circle {
                let info = &self.world.functions[*other];
                if info.tree.ends.as_ref().is_some_and(|ends| !ends.is_empty()) {
                    let ways = Ways::START.body(&mut info.code.body.clone(), &circle);
                    if !ways.on && !ways.out {
                        let (span, name) = (info.tree.name.span, info.name.clone());
                        self.report(span, format!("{name} says where it ends, but every way through it calls itself again"));
                    }
                }
            }
        }
    }

    /// Whether a function calls another, itself or through others.
    pub fn reaches(&self, from: FunctionId, to: FunctionId) -> bool {
        self.way(from, to).is_some()
    }

    /// The functions between one call and another, on the shortest way.
    fn way(&self, from: FunctionId, to: FunctionId) -> Option<Vec<FunctionId>> {
        let mut waiting = VecDeque::from([(from, vec![])]);
        let mut seen = HashSet::new();
        while let Some((at, way)) = waiting.pop_front() {
            for next in &self.world.functions[at].calls {
                if *next == to {
                    return Some(way);
                }
                if seen.insert(*next) {
                    waiting.push_back((*next, [way.as_slice(), &[*next]].concat()));
                }
            }
        }
        None
    }
}

/// Whether code can be left without a call back into its circle: by going on after
/// it, or out of the function.
#[derive(Clone, Copy)]
struct Ways {
    on: bool,
    out: bool,
}

impl Ways {
    const START: Ways = Ways { on: true, out: false };

    fn body(self, body: &mut Body, circle: &[FunctionId]) -> Ways {
        body.lines.iter_mut().fold(self, |ways, line| match &mut line.kind {
            LineKind::Set(_, value) | LineKind::Value(value) | LineKind::Check(value) => ways.value(value, circle),
            LineKind::Swap(swaps) => swaps.iter_mut().fold(ways, |ways, (_, value)| ways.value(value, circle)),
            LineKind::Step(_) => ways,
            LineKind::Change { path, value, .. } => {
                let keys = path.iter_mut().filter_map(|step| if let Step::Item(_, key) = step { Some(key) } else { None });
                keys.fold(ways, |ways, key| ways.value(key, circle)).value(value, circle)
            }
            // A loop may take no turn at all.
            LineKind::For { over, body, .. } => {
                let before = ways.value(over, circle);
                before.maybe(before.body(body, circle))
            }
            LineKind::While { test, body } => {
                let before = ways.value(test, circle);
                before.maybe(before.body(body, circle))
            }
        })
    }

    /// After code that may not run.
    fn maybe(self, after: Ways) -> Ways {
        Ways { on: self.on || after.on, out: self.out || after.out }
    }

    fn value(self, value: &mut Value, circle: &[FunctionId]) -> Ways {
        match &mut value.kind {
            Kind::Both(first, second) | Kind::Either(first, second) | Kind::Else(first, second) => {
                let before = self.value(first, circle);
                before.maybe(before.value(second, circle))
            }
            Kind::If { test, then, other } => {
                let before = self.value(test, circle);
                let then = before.body(then, circle);
                then.maybe(other.as_mut().map_or(before, |other| before.body(other, circle)))
            }
            Kind::Match(found) => {
                let before = self.value(&mut found.on, circle);
                let none = Ways { on: false, out: before.out };
                found.branches.iter_mut().map(|branch| before.body(&mut branch.body, circle)).fold(none, Ways::maybe)
            }
            kind => {
                let mut ways = self;
                kind.each_mut(&mut |part| {
                    ways = match part {
                        Part::Value(value) => ways.value(value, circle),
                        Part::Body(body) => ways.body(body, circle),
                    }
                });
                match kind {
                    Kind::Call { function, .. } if circle.contains(function) => Ways { on: false, ..ways },
                    Kind::Return(_) | Kind::Fail(_) => Ways { on: false, out: ways.out || ways.on },
                    Kind::Try(_) => Ways { out: ways.out || ways.on, ..ways },
                    Kind::Bug(_) | Kind::Exit { .. } | Kind::Break | Kind::Continue => Ways { on: false, ..ways },
                    _ => ways,
                }
            }
        }
    }
}
