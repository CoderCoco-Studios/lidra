//! Checks expressions: values, operators, names, errors and functions as values.

use crate::compiler::check::types::agree::{has_open, is_literal, joined};
use crate::compiler::check::checker::{About, Checker, Cover, LocalKind, Place, PlaceKind};
use crate::compiler::check::tests::claims::error_name;
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, ExprKind, Op, Role};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::rc::Rc;

mod closures;
mod failing;
mod names;
mod sums;

impl<'a> Checker<'a> {
    /// Works out a value. What its place wants helps, but is not checked here.
    pub fn expr(&mut self, tree: &'a tree::Expr, wanted: Option<&Type>) -> Value {
        let made = self.place.names_made;
        let through = matches!(tree.kind, ExprKind::Parens(_) | ExprKind::Try(_) | ExprKind::Two { op: Op::And, .. } | ExprKind::Is { .. });
        self.place.names_made = made && through;
        let value = self.expr_inside(tree, wanted);
        self.place.names_made = made;
        if let Some(wanted) = wanted.filter(|_| has_open(&self.settled(&value.of))) {
            self.lean(&value.of, wanted);
        }
        value
    }

    fn expr_inside(&mut self, tree: &'a tree::Expr, wanted: Option<&Type>) -> Value {
        let span = tree.span;
        let word = match &tree.kind {
            ExprKind::Try(_) => "try",
            ExprKind::Fail(_) => "fail",
            ExprKind::With { .. } => "with",
            ExprKind::Together(_) => "together",
            ExprKind::Return(_) => "return",
            ExprKind::Break => "break",
            ExprKind::Continue => "continue",
            _ => "",
        };
        if !word.is_empty() && self.not_in_a_view(span, word) {
            return Value::wrong(span);
        }
        match &tree.kind {
            ExprKind::Shared(value) => {
                self.report(span, "shared goes before what a call lends to a function that may change it");
                self.expr(value, None);
                Value::wrong(span)
            }
            ExprKind::Number(digits) => {
                let num = if digits.contains(['.', 'e']) { Num::Decimal } else { Num::Int };
                let value = Value::new(Kind::Number(digits.clone()), Type::Num(num), span);
                match wanted.map(|wanted| self.settled(wanted)) {
                    Some(Type::Num(wanted)) => self.retyped(value, wanted).unwrap_or_else(|value| value),
                    _ => value,
                }
            }
            ExprKind::Bool(value) => Value::new(Kind::Bool(*value), Type::Bool, span),
            ExprKind::Text(words) => self.text(words),
            ExprKind::Name(name) => self.name(span, name, wanted),
            ExprKind::List(items) => self.list(span, items, wanted),
            ExprKind::Map(pairs) => self.map(span, pairs, wanted),
            ExprKind::Call { on, args } => self.call(tree, on, args, wanted),
            ExprKind::Field { on, name } => self.field(tree, on, name, wanted),
            ExprKind::Item { on, at } => self.item(span, on, at),
            ExprKind::Negative(value) => self.negative(span, value, wanted),
            ExprKind::Not(value) => {
                let value = self.expr(value, Some(&Type::Bool));
                self.needs_bool(&value, "not");
                Value::new(Kind::Not(Box::new(value)), Type::Bool, span)
            }
            ExprKind::Two { op, left, right } => self.two(span, *op, left, right, wanted),
            ExprKind::Is { value, pattern } => self.is(span, value, pattern),
            ExprKind::Else { value, other } => self.otherwise(span, value, other, wanted),
            ExprKind::Parens(inner) => Value { span, ..self.expr(inner, wanted) },
            ExprKind::Try(inner) => self.tried(span, inner, wanted),
            ExprKind::Fail(error) => self.fail(span, error),
            ExprKind::Bug(words) => {
                let why = self.world.why(words);
                self.bugs.push((span, why));
                if words.is_empty() {
                    self.report(span, "this bug does not say why it should be impossible");
                }
                let Kind::Text(parts) = self.text(words).kind else { return Value::wrong(span) };
                Value::new(Kind::Bug(parts), Type::Never, span)
            }
            ExprKind::If { test, then, other } => self.condition(span, test, then, other.as_ref(), wanted),
            ExprKind::Match { on, branches } => self.matching(span, on, branches, wanted),
            ExprKind::Function { params, body } => self.closure(span, params, body, wanted),
            ExprKind::With { opens, body } => self.with(span, opens, body, wanted),
            ExprKind::Together(body) => self.together(span, body),
            ExprKind::Return(value) => self.returned(span, value.as_deref()),
            ExprKind::Break | ExprKind::Continue => {
                let stops = matches!(tree.kind, ExprKind::Break);
                if self.place.loops == 0 {
                    let what = if stops { "break leaves a loop" } else { "continue starts a loop's next turn" };
                    if self.place.task {
                        let word = if stops { "break" } else { "continue" };
                        self.report(span, format!("{word} cannot leave a together. A line gives its value, or an error"));
                    } else {
                        self.report(span, format!("{what}, and there is none here"));
                    }
                }
                Value::new(if stops { Kind::Break } else { Kind::Continue }, Type::Never, span)
            }
        }
    }

    // ---- Values ----

    // @spec EXPR-004, LANG-031
    pub fn text(&mut self, words: &'a tree::Words) -> Value {
        let mut parts = Vec::new();
        for part in &words.parts {
            let expr = match part {
                tree::Part::Plain(text) => {
                    parts.push(TextPart::Plain(text.clone()));
                    continue;
                }
                tree::Part::Insert(expr) => expr,
            };
            // Nothing outside the braces can deal with an error from inside.
            let cover = std::mem::replace(&mut self.place.cover, Cover::Match);
            let around = std::mem::take(&mut self.place.caught);
            let value = self.expr(expr, None);
            self.place.cover = cover;
            let caught = std::mem::replace(&mut self.place.caught, around);
            let what = self.written(expr.span);
            for error in self.world.fail_names(&caught) {
                let words = self.place.kind == crate::compiler::check::checker::PlaceKind::Words;
                let why = if words { "an error's words cannot" } else { "braces cannot. Work it out on a line before" };
                self.report(expr.span, format!("{what} can fail with {error}, and {why}"));
            }
            let of = self.settled(&value.of);
            if !matches!(of, Type::Text | Type::Num(_) | Type::Wrong | Type::Never) {
                let mut problem = Problem::new(expr.span, format!("only a Text or a number can go in braces, and {what} is {}", self.world.a(&of)));
                // @spec TOOL-019
                if matches!(of, Type::Error(_) | Type::AnyError) {
                    problem = problem.note(format!("try: {{{what}.message}}"));
                } else if self.library(&of, "to_text").is_some() {
                    problem = problem.note(format!("try: {{{what}.to_text()}}"));
                } else if self.library(&of, "join").is_some() {
                    problem = problem.note(format!("try: a const on a line before, with {what}.join(\", \")"));
                }
                self.problems.push(problem);
            }
            parts.push(TextPart::Insert(value));
        }
        Value::new(Kind::Text(parts), Type::Text, words.span)
    }

    /// The types inside the one wanted, if it is of this kind and they are known.
    fn wanted_inside(&self, wanted: Option<&Type>, kind: TypeId) -> Option<Vec<Type>> {
        let wanted = self.settled(wanted?);
        self.world.inside(&wanted, kind).map(<[Type]>::to_vec)
    }

    // @spec EXPR-005
    fn list(&mut self, span: Span, items: &'a [tree::Expr], wanted: Option<&Type>) -> Value {
        let inner = self.wanted_inside(wanted, self.world.known.list).map(|inside| inside[0].clone());
        if items.is_empty() {
            let inner = inner.unwrap_or_else(|| self.new_open());
            let of = self.world.list(inner);
            self.unsettled.push((span, of.clone(), "nothing here says what this list holds. Give the name a type, such as const names: List<Text> = []".into()));
            return Value::new(Kind::List(vec![]), of, span);
        }
        let (items, inner) = self.items(items.iter().collect(), inner, "list");
        let value = Value::new(Kind::List(items), self.world.list(inner.clone()), span);
        if self.file > 0 && self.settled(&inner) == self.core_type("Trait") {
            self.look(&value);
        }
        value
    }

    fn map(&mut self, span: Span, pairs: &'a [(tree::Expr, tree::Expr)], wanted: Option<&Type>) -> Value {
        let map = self.world.known.map;
        let inside = self.wanted_inside(wanted, map);
        if pairs.is_empty() {
            let inside = inside.unwrap_or_else(|| vec![self.new_open(), self.new_open()]);
            let of = Type::Made(map, inside);
            self.unsettled.push((span, of.clone(), "nothing here says what this map holds. Give the name a type, such as const ages: Map<Text, Int> = [:]".into()));
            return Value::new(Kind::Map(vec![]), of, span);
        }
        let inner = |at: usize| inside.as_ref().map(|inside| inside[at].clone());
        let (keys, key) = self.items(pairs.iter().map(|(key, _)| key).collect(), inner(0), "map's keys");
        let (values, value) = self.items(pairs.iter().map(|(_, value)| value).collect(), inner(1), "map");
        if let Some(why) = self.world.broken(&self.settled(&key), Promise::Equal) {
            self.report(span, format!("a Map's key needs ==, and {why}"));
        }
        Value::new(Kind::Map(keys.into_iter().zip(values).collect()), Type::Made(map, vec![key, value]), span)
    }

    /// Checks values that must share a type: the one wanted, or else the first
    /// one's, widened to hold them all.
    fn items(&mut self, trees: Vec<&'a tree::Expr>, wanted: Option<Type>, what: &str) -> (Vec<Value>, Type) {
        let mut of = wanted.map(|wanted| self.settled(&wanted)).unwrap_or_else(|| self.new_open());
        let mut free = !matches!(of, Type::Num(_));
        let mut values: Vec<Value> = Vec::new();
        for tree in trees {
            let value = self.expr(tree, Some(&of));
            let next = self.settled(&value.of);
            of = self.settled(&of);
            if let (true, Type::Num(before), Type::Num(next)) = (free, &of, &next) {
                of = joined(*before, *next).map_or(of, Type::Num);
            } else if let Type::Open(id) = of {
                // Its numbers may still be widened by the ones after them.
                if next.num().is_none() {
                    self.open[id] = Some(next);
                    free = false;
                } else {
                    of = next;
                }
            }
            values.push(value);
        }
        let fitted = values.into_iter().map(|value| {
            self.fit(value, &of).unwrap_or_else(|value| {
                let (wants, given) = (self.a(&of), self.a(&value.of));
                let problem = Problem::new(value.span, format!("this {what} holds {wants}, but this gives {given}"));
                self.mismatch(problem, &of, &value);
                value
            })
        });
        (fitted.collect(), of)
    }

    /// A position in a list, or a key in a map.
    pub fn key(&mut self, tree: &'a tree::Expr, wanted: &Type, owner: &Type) -> Value {
        let value = self.expr(tree, Some(wanted));
        self.fit(value, wanted).unwrap_or_else(|value| {
            let (owner, wants, given) = (self.a(owner), self.a(wanted), self.a(&value.of));
            let problem = Problem::new(value.span, format!("{owner} is looked up by {wants}, but this gives {given}"));
            self.mismatch(problem, wanted, &value);
            value
        })
    }

    // @spec DATA-023
    fn item(&mut self, span: Span, on: &'a tree::Expr, at: &'a tree::Expr) -> Value {
        let on = self.expr(on, None);
        let owner = self.settled(&on.of);
        let bytes = Some((Type::INT, Type::Num(Num::UInt8))).filter(|_| self.world.inside(&owner, self.world.known.bytes).is_some());
        let Some((wanted, inner)) = self.looked_up(&owner).or(bytes) else {
            self.expr(at, None);
            if owner.is_value() {
                let owner = self.world.a(&owner);
                self.report(span, format!("[ ] looks something up in a list or a map, and this is {owner}"));
            }
            return Value::wrong(span);
        };
        let at = self.key(at, &wanted, &owner);
        Value::new(Kind::Item(Box::new(on), Box::new(at)), self.world.option(inner), span)
    }

    // ---- Operators ----

    // ---- Names ----

    // ---- Errors ----

    // ---- Functions as values ----
}

/// Whether code is made only of numbers.
fn numeral(tree: &tree::Expr) -> bool {
    match &tree.kind {
        ExprKind::Number(_) => true,
        ExprKind::Negative(inner) | ExprKind::Parens(inner) => numeral(inner),
        ExprKind::Two { op: Op::Plus | Op::Minus | Op::Times | Op::Over, left, right } => numeral(left) && numeral(right),
        _ => false,
    }
}
