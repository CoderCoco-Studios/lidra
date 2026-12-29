//! Checks `if` and `match`, and keeps what each way through the code makes known.

use crate::compiler::check::types::agree::joined;
use crate::compiler::check::checker::{Checker, Cover};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree;
use crate::compiler::check::typed::*;
use std::collections::HashSet;

impl<'a> Checker<'a> {
    /// The condition of an `if` or `while`, in which `is` may make names.
    // @spec EXPR-015, EXPR-041
    pub fn test(&mut self, tree: &'a tree::Expr, word: &str) -> Value {
        self.place.names_made = true;
        let value = self.expr(tree, Some(&Type::Bool));
        self.place.names_made = false;
        self.needs_bool(&value, word);
        value
    }

    pub fn needs_bool(&mut self, value: &Value, word: &str) {
        if self.settled(&value.of) == Type::Nothing || !self.unify(&value.of, &Type::Bool) {
            let given = self.a(&value.of);
            self.report(value.span, format!("{word} needs a Bool, but got {given}"));
        }
    }

    // @spec APP-056, APP-057, FLOW-001, FLOW-019
    pub fn condition(&mut self, span: Span, test: &'a tree::Expr, then: &'a tree::Block, other: Option<&'a tree::Block>, wanted: Option<&Type>) -> Value {
        let visible = self.place.scope.len();
        let showing = std::mem::replace(&mut self.place.showing, false);
        let test = Box::new(self.test(test, "if"));
        self.place.showing = showing;
        if then.lines.is_empty() {
            self.report(span, "this if does nothing");
        }
        if other.is_some_and(|other| other.lines.is_empty()) {
            self.report(span, "this else does nothing");
        }
        let before = self.place.not_zero.clone();
        self.learn(&test, true);
        let (mut then, given) = self.body(then, wanted.filter(|_| other.is_some()));
        let after_then = std::mem::replace(&mut self.place.not_zero, before);
        self.place.scope.truncate(visible);
        self.learn(&test, false);
        let Some(other) = other else {
            if let Some(last) = then.lines.last_mut() {
                self.unused_value(last, &given);
            }
            let after = self.place.not_zero.clone();
            self.meet(vec![(given, after_then), (Type::Nothing, after)]);
            return Value::new(Kind::If { test, then, other: None }, Type::Nothing, span);
        };
        let given = self.settled(&given);
        let hint = wanted.cloned().or_else(|| Some(given.clone()).filter(Type::is_value));
        let (other, other_given) = self.body(other, hint.as_ref());
        let after = self.place.not_zero.clone();
        self.meet(vec![(given.clone(), after_then), (other_given.clone(), after)]);
        let mut bodies = [then, other];
        let types = [given, other_given];
        let of = self.join(&mut bodies, &types, wanted).unwrap_or_else(|_| {
            let [given, other] = types.map(|of| self.a(&of));
            self.report(span, format!("this if gives {given}, but its else gives {other}"));
            Type::Wrong
        });
        let [then, other] = bodies;
        Value::new(Kind::If { test, then, other: Some(other) }, of, span)
    }

    /// Makes several bodies give one type. Otherwise gives the number of one that cannot.
    // @spec APP-055, FLOW-002
    fn join(&mut self, bodies: &mut [Body], given: &[Type], wanted: Option<&Type>) -> Result<Type, usize> {
        let mut of = Type::Never;
        for (at, next) in given.iter().enumerate() {
            let next = self.settled(next);
            of = match (&of, &next) {
                (_, Type::Never) => of,
                (Type::Never, _) => next,
                (Type::Num(a), Type::Num(b)) => Type::Num(joined(*a, *b).ok_or(at)?),
                (Type::Error(a), Type::Error(b)) if a != b => Type::AnyError,
                (Type::Error(_), Type::AnyError) | (Type::AnyError, Type::Error(_)) => Type::AnyError,
                _ if self.unify(&of, &next) => self.settled(&of),
                _ => return Err(at),
            };
        }
        if !of.is_value() {
            return Ok(of);
        }
        if let Some(wanted) = wanted.map(|wanted| self.settled(wanted)).filter(Type::is_value) {
            if bodies.iter().all(|body| last_value(body).is_none_or(|value| self.would_fit(value, &wanted))) {
                of = wanted;
            }
        }
        for body in bodies {
            let Some(Line { kind: LineKind::Value(value), .. }) = body.lines.last_mut() else { continue };
            if self.settled(&value.of) != Type::Never {
                let taken = std::mem::replace(value, Value::wrong(value.span));
                *value = self.fit(taken, &of).unwrap_or_else(|value| value);
            }
        }
        Ok(of)
    }

    // @spec ERR-006, FLOW-002, FLOW-016, FLOW-019, FLOW-020, FLOW-021
    pub fn matching(&mut self, span: Span, on: &'a tree::Expr, branches: &'a [tree::Branch], wanted: Option<&Type>) -> Value {
        let showing = std::mem::replace(&mut self.place.showing, false);
        let cover = std::mem::replace(&mut self.place.cover, Cover::Match);
        let around = std::mem::take(&mut self.place.caught);
        let unsure = std::mem::replace(&mut self.place.unsure, false);
        let value = self.expr(on, None);
        self.place.cover = cover;
        let caught = std::mem::replace(&mut self.place.caught, around);
        let of = self.settled(&value.of);
        let known = !self.place.unsure && of != Type::Wrong;
        self.place.unsure |= unsure;
        let what = self.written(on.span);
        if branches.is_empty() {
            self.report(span, "this match has no branches");
        }
        let mut checked = Vec::new();
        let mut given: Vec<Type> = Vec::new();
        let mut bodies: Vec<Body> = Vec::new();
        let mut ways = Vec::new();
        let mut hint = wanted.cloned();
        let before = self.place.not_zero.clone();
        for branch in branches {
            let visible = self.place.scope.len();
            let error = self.is_error(&branch.pattern, &of);
            let pattern = if error {
                self.error_pattern(&branch.pattern, &caught, &what, known)
            } else if of == Type::Nothing {
                let problem = crate::compiler::ast::problem::Problem::new(branch.span, format!("{what} gives nothing, so its branches are only errors"));
                self.problems.push(problem.note("try: take this branch out. What follows the match runs when nothing went wrong"));
                Pattern::Any
            } else {
                self.pattern(&branch.pattern, &of)
            };
            self.place.not_zero.clone_from(&before);
            let test = branch.test.as_ref().map(|test| self.test(test, "if"));
            if let Some(test) = &test {
                self.learn(test, true);
            }
            if branch.body.lines.is_empty() && !branch.braces {
                self.report(branch.span, "this branch does nothing");
            }
            self.place.showing = showing;
            let (body, gives) = self.body(&branch.body, hint.as_ref());
            self.place.showing = false;
            self.place.scope.truncate(visible);
            let gives = self.settled(&gives);
            hint = hint.or_else(|| Some(gives.clone()).filter(Type::is_value));
            ways.push((gives.clone(), self.place.not_zero.clone()));
            given.push(gives);
            bodies.push(body);
            checked.push(Branch { span: branch.span, error, pattern, test, body: Body::default() });
        }
        // When there is nothing to fit, the lines after this one carry on.
        if of == Type::Nothing || !known {
            ways.push((Type::Nothing, before));
        }
        self.meet(ways);
        if known {
            self.coverage(span, &of, &caught, &checked, &what);
        }
        let mut result = if of == Type::Nothing && given.iter().all(|of| *of == Type::Never) {
            Ok(Type::Nothing)
        } else if of == Type::Nothing {
            // The value of a branch would be missing when nothing goes wrong.
            for (body, gives) in bodies.iter_mut().zip(&given) {
                if let Some(last) = body.lines.last_mut() {
                    self.unused_value(last, gives);
                }
            }
            Ok(Type::Nothing)
        } else {
            self.join(&mut bodies, &given, wanted)
        };
        if let Err(at) = result {
            let first = given.iter().find(|given| **given != Type::Never).cloned().unwrap_or_default();
            let (gives, earlier) = (self.a(&given[at]), self.a(&first));
            let span = bodies[at].lines.last().map_or(branches[at].span, |last| last.span);
            self.report(span, format!("this branch gives {gives}, but an earlier one gives {earlier}"));
            result = Ok(Type::Wrong);
        }
        for (branch, body) in checked.iter_mut().zip(bodies) {
            branch.body = body;
        }
        Value::new(Kind::Match(Box::new(Match { on: value, branches: checked })), result.unwrap_or_default(), span)
    }

    // ---- What is not zero ----

    // @spec ERR-020
    pub fn not_zero(&self, value: &Value) -> bool {
        match &value.kind {
            Kind::Number(digits) => digits.split('e').next().is_some_and(|digits| digits.contains(|digit: char| ('1'..='9').contains(&digit))),
            Kind::Negative(value) | Kind::Widen(value) => self.not_zero(value),
            Kind::Local(id) => self.place.not_zero.contains(id),
            Kind::Const(id) => last_value(&self.world.consts[*id].code.body).is_some_and(|value| !matches!(value.kind, Kind::Local(_)) && self.not_zero(value)),
            Kind::Field(record, at) => {
                let Kind::Const(id) = &record.kind else { return false };
                let Some(Kind::Record { fields, .. }) = last_value(&self.world.consts[*id].code.body).map(|value| &value.kind) else { return false };
                !matches!(fields[*at].kind, Kind::Local(_)) && self.not_zero(&fields[*at])
            }
            _ => false,
        }
    }

    /// Remembers which names are not zero when a condition holds, or does not.
    pub fn learn(&mut self, test: &Value, holds: bool) {
        match (&test.kind, holds) {
            (Kind::Both(left, right), true) | (Kind::Either(left, right), false) => {
                self.learn(left, holds);
                self.learn(right, holds);
            }
            (Kind::Not(value), _) => self.learn(value, !holds),
            (Kind::Compare { op, left, right }, _) => {
                for (name, op, other) in [(left, *op, right), (right, flipped(op), left)] {
                    let (Some(id), Some(sign)) = (bare(name), self.sign(other)) else { continue };
                    let not_zero = match (op, holds) {
                        ("==", true) | ("!=", false) => sign != 0,
                        ("==", false) | ("!=", true) => sign == 0,
                        ("<", true) | (">=", false) => sign <= 0,
                        (">", true) | ("<=", false) => sign >= 0,
                        ("<=", true) | (">", false) => sign < 0,
                        (">=", true) | ("<", false) => sign > 0,
                        _ => false,
                    };
                    if not_zero {
                        self.place.not_zero.insert(id);
                    }
                }
            }
            _ => {}
        }
    }

    /// Whether a number written in the code is below, at or above zero.
    fn sign(&self, value: &Value) -> Option<i32> {
        match &value.kind {
            Kind::Number(_) => Some(i32::from(self.not_zero(value))),
            Kind::Negative(value) => self.sign(value).map(|sign| -sign),
            Kind::Widen(value) => self.sign(value),
            _ => None,
        }
    }

    /// Keeps what is known after every way through the code that carries on.
    fn meet(&mut self, ways: Vec<(Type, HashSet<LocalId>)>) {
        let mut ways = ways.into_iter().filter(|(given, _)| self.settled(given) != Type::Never).map(|(_, known)| known);
        let first = ways.next().unwrap_or_default();
        let known = ways.fold(first, |known, other| known.intersection(&other).copied().collect());
        self.place.not_zero = known;
    }
}

fn flipped(op: &str) -> &'static str {
    match op {
        "<" => ">",
        "<=" => ">=",
        ">" => "<",
        ">=" => "<=",
        "!=" => "!=",
        _ => "==",
    }
}

/// The name that a value is, whatever number type it is widened to.
fn bare(value: &Value) -> Option<LocalId> {
    match &value.kind {
        Kind::Local(id) => Some(*id),
        Kind::Widen(value) => bare(value),
        _ => None,
    }
}

fn last_value(body: &Body) -> Option<&Value> {
    match body.lines.last() {
        Some(Line { kind: LineKind::Value(value), .. }) => Some(value),
        _ => None,
    }
}
