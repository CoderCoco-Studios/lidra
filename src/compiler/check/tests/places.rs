//! The places of a program that its tests are counted in: each line of a function, and
//! each way that a line can go.

use crate::compiler::check::checker::{promise, Checked};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{Promise, Role};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::World;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What running a place says.
// @spec COVER-012
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum What {
    /// The function was called.
    Entry,
    Line,
    /// The test of an `if` held, or not.
    Then,
    Otherwise,
    /// This branch of a `match` was taken.
    Case,
    /// There was a value before `else`, or not.
    There,
    Missing,
    /// The first part of an `and` or `or` was enough, or the second was looked at.
    First,
    Second,
    /// What is after `try` went well, or its error was passed on.
    Well,
    Failed,
}

#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub what: What,
    /// The code whose running this is about.
    pub span: Span,
    /// For a way that has lines of its own: the first of them.
    pub first: Option<Span>,
}

/// A function whose code is counted, and its places in the order of the code.
pub struct Counted {
    pub function: FunctionId,
    /// What it is called where counts are kept.
    pub name: String,
    pub places: Vec<Place>,
    file: u32,
    numbers: HashMap<(What, Span), usize>,
}

impl Counted {
    pub fn number(&self, what: What, span: Span) -> Option<usize> {
        self.numbers.get(&(what, span)).copied()
    }

    fn add(&mut self, what: What, span: Span, first: Option<Span>) {
        // What an input is without being given stands with the function that takes it.
        if span.file == self.file && self.number(what, span).is_none() {
            self.numbers.insert((what, span), self.places.len());
            self.places.push(Place { what, span, first });
        }
    }

    fn body(&mut self, body: &mut Body) {
        for line in &mut body.lines {
            self.add(What::Line, line.span, None);
            match &mut line.kind {
                LineKind::Set(_, value) | LineKind::Value(value) | LineKind::Check(value) => self.value(value),
                LineKind::Change { path, value, .. } => {
                    for step in path {
                        if let Step::Item(_, key) = step {
                            self.value(key);
                        }
                    }
                    self.value(value);
                }
                LineKind::For { over, body, .. } => {
                    self.value(over);
                    self.body(body);
                }
                LineKind::While { test, body } => {
                    self.value(test);
                    self.body(body);
                }
                LineKind::Swap(_) | LineKind::Step(_) => {}
            }
        }
    }

    fn value(&mut self, value: &mut Value) {
        let span = value.span;
        let first = |body: &Body| body.lines.first().map(|line| line.span);
        match &mut value.kind {
            Kind::If { then, other, .. } => {
                self.add(What::Then, span, first(then));
                self.add(What::Otherwise, span, other.as_ref().and_then(first));
            }
            Kind::Match(found) => found.branches.iter().for_each(|branch| self.add(What::Case, branch.span, first(&branch.body))),
            Kind::Else(..) => {
                self.add(What::There, span, None);
                self.add(What::Missing, span, None);
            }
            Kind::Both(..) | Kind::Either(..) => {
                self.add(What::First, span, None);
                self.add(What::Second, span, None);
            }
            Kind::Try(_) => {
                self.add(What::Well, span, None);
                self.add(What::Failed, span, None);
            }
            Kind::Function(closure) => self.body(&mut closure.body.clone()),
            _ => {}
        }
        value.kind.each_mut(&mut |part| match part {
            Part::Value(value) => self.value(value),
            Part::Body(body) => self.body(body),
        });
    }
}

/// The functions that are counted. Those of tests, mocks and libraries are not.
// @spec COVER-013
pub fn counted(world: &World) -> Vec<Counted> {
    let mut taken: HashMap<String, usize> = HashMap::new();
    let own = |file: usize| file > 0 && world.trees[file].library.is_none() && world.trees[file].renamed.is_none() && world.trees[file].tests_of.is_none() && world.trees[file].package == 0;
    let functions = world.functions.iter().enumerate().filter(|(_, info)| own(info.file) && !info.tree.test && info.mock.is_none() && info.tree.native.is_none());
    functions
        .map(|(id, info)| {
            let view = info.view.map_or(String::new(), |view| format!("{}__", world.functions[view].name));
            let file = world.files.0[info.file].name.split('.').next().unwrap_or_default().replace(|letter: char| !letter.is_ascii_alphanumeric(), "_");
            let mut name = format!("{file}_{view}{}", info.name);
            let same = taken.entry(name.clone()).or_default();
            *same += 1;
            if *same > 1 {
                name += &format!("__{same}");
            }
            let mut counted = Counted { function: id, name, places: vec![], file: info.file as u32, numbers: HashMap::new() };
            counted.add(What::Entry, info.tree.name.span, None);
            counted.body(&mut info.code.body.clone());
            counted
        })
        .collect()
}

/// Places that tests came to: which of the functions that are counted, and which place.
pub type Seen = BTreeSet<(usize, usize)>;

/// Reads what a test wrote about its places: ` tea_pay:3f tea_total:1`.
pub fn read(written: &str, counted: &[Counted]) -> Seen {
    let mut seen = Seen::new();
    for part in written.split_whitespace() {
        let Some((name, fours)) = part.split_once(':') else { continue };
        let Some(function) = counted.iter().position(|counted| counted.name == name) else { continue };
        for (at, four) in fours.chars().enumerate() {
            let four = four.to_digit(16).unwrap_or_default();
            seen.extend((0..4).filter(|bit| four >> bit & 1 == 1).map(|bit| (function, at * 4 + bit)));
        }
    }
    seen
}

/// The rules that tests are named for and whose code none of these runs: where each such
/// function is, and what to say.
// @spec COVER-001, COVER-002
pub fn rules_not_reached(checked: &Checked, counted: &[Counted], seen: &BTreeMap<usize, Seen>) -> Vec<(Span, String)> {
    let said = |(of, rule): (&Counted, &Promise)| {
        let info = &checked.world.functions[of.function];
        (info.tree.name.span, format!("no test of rule {} runs {} {}, which keeps it", rule.name.text, word(info.tree.role), info.name))
    };
    missed(checked, counted, seen).into_iter().map(said).collect()
}

/// The functions that keep a rule and that no test of the rule runs, each with the rule.
pub fn missed<'c>(checked: &Checked<'c>, counted: &'c [Counted], seen: &BTreeMap<usize, Seen>) -> Vec<(&'c Counted, &'c Promise)> {
    let world = &checked.world;
    let mut missed = Vec::new();
    for (at, of) in counted.iter().enumerate() {
        let info = &world.functions[of.function];
        for (file, promise) in info.tree.keeps.iter().filter_map(|name| promise(world.trees, info.file, &name.text)).filter(|(_, promise)| promise.kind == "rule") {
            let of_rule: Vec<usize> = checked.tests.iter().enumerate().filter(|(_, test)| test.skipped.is_none() && test.proves.as_ref().is_some_and(|(of, name)| *of == file && *name == promise.name.text)).map(|(test, _)| test).collect();
            // A test that failed has said so itself.
            if !of_rule.is_empty() && of_rule.iter().all(|test| seen.get(test).is_some_and(|seen| !seen.contains(&(at, 0)))) {
                missed.push((of, promise));
            }
        }
    }
    missed
}

/// `fn`, `action` or `view`.
pub fn word(role: Role) -> &'static str {
    match role {
        Role::Function => "fn",
        Role::Action => "action",
        Role::View => "view",
    }
}
