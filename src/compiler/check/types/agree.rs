//! Makes types agree: works out what is open, widens numbers, and says what
//! would make a value fit.

use crate::compiler::check::checker::Checker;
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

impl Checker<'_> {
    pub fn new_open(&mut self) -> Type {
        self.open.push(None);
        Type::Open(self.open.len() - 1)
    }

    /// The type with everything that has been worked out filled in.
    pub fn settled(&self, of: &Type) -> Type {
        match of {
            Type::Open(id) => self.open[*id].as_ref().map_or_else(|| of.clone(), |found| self.settled(found)),
            Type::Made(id, inside) if !inside.is_empty() => Type::Made(*id, inside.iter().map(|inner| self.settled(inner)).collect()),
            Type::Function(function) => Type::Function(
                FunctionType {
                    params: function.params.iter().map(|(name, of)| (name.clone(), self.settled(of))).collect(),
                    result: self.settled(&function.result),
                    fails: self.settled_fails(&function.fails),
                }
                .into(),
            ),
            Type::Lent(inner) => Type::Lent(self.settled(inner).into()),
            _ => of.clone(),
        }
    }

    pub fn settled_fails(&self, fails: &Fails) -> Fails {
        let mut settled = Fails::new();
        for fail in fails {
            match fail {
                Fail::Open(id) if self.open_fails[*id].is_some() => {
                    let found = self.open_fails[*id].as_ref().map(|found| self.settled_fails(found));
                    settled.extend(found.unwrap_or_default());
                }
                _ => {
                    settled.insert(*fail);
                }
            }
        }
        settled
    }

    /// Makes two types the same, working out what is open in either. A function
    /// given may fail in fewer ways than its place allows.
    pub fn unify(&mut self, given: &Type, wanted: &Type) -> bool {
        let (given, wanted) = (self.settled(given), self.settled(wanted));
        match (&given, &wanted) {
            // What a wrong value would have settled is not reported again.
            (Type::Wrong, other) | (other, Type::Wrong) => {
                self.spoil(other);
                true
            }
            (Type::Never, _) | (_, Type::Never) => true,
            (Type::Open(a), Type::Open(b)) if a == b => true,
            (Type::Open(id), other) | (other, Type::Open(id)) => {
                self.open[*id] = Some(other.clone());
                true
            }
            (Type::Made(a, inside), Type::Made(b, others)) => a == b && inside.iter().zip(others).all(|(a, b)| self.unify(a, b)),
            (Type::Function(a), Type::Function(b)) => {
                a.params.len() == b.params.len()
                    && a.params.iter().zip(&b.params).all(|((_, a), (_, b))| self.unify(a, b))
                    && self.unify(&a.result, &b.result)
                    && self.fails_fit(&a.fails, &b.fails)
            }
            // @spec PTR-012
            (Type::Lent(a), Type::Lent(b)) => self.unify(a, b),
            _ => given == wanted,
        }
    }

    fn spoil(&mut self, of: &Type) {
        match of {
            Type::Open(id) => self.open[*id] = Some(Type::Wrong),
            Type::Made(_, inside) => inside.iter().for_each(|inner| self.spoil(inner)),
            Type::Function(function) => {
                function.params.iter().for_each(|(_, of)| self.spoil(of));
                self.spoil(&function.result);
            }
            Type::Lent(inner) => self.spoil(inner),
            _ => {}
        }
    }

    /// Takes what is open in a type from what its place wants, if the two can agree.
    pub fn lean(&mut self, of: &Type, wanted: &Type) {
        let open = (self.open.clone(), self.open_fails.clone());
        if !self.unify(of, wanted) {
            (self.open, self.open_fails) = open;
        }
    }

    /// Whether every error given is one that is allowed, giving the rest to
    /// whatever is open there.
    fn fails_fit(&mut self, given: &Fails, allowed: &Fails) -> bool {
        let (given, allowed) = (self.settled_fails(given), self.settled_fails(allowed));
        let extra: Fails = given.difference(&allowed).copied().collect();
        // An open name keeps standing for whatever else turns up.
        let open = allowed.iter().find_map(|fail| if let Fail::Open(id) = fail { Some(*id) } else { None });
        if let Some(id) = open {
            self.open_fails[id] = Some(extra);
            return true;
        }
        extra.is_empty()
    }

    /// Makes a value fit a type, widening a number where that loses nothing.
    pub fn fit(&mut self, value: Value, wanted: &Type) -> Result<Value, Value> {
        let (given, wanted) = (self.settled(&value.of), self.settled(wanted));
        match (&given, &wanted) {
            (Type::Num(_), Type::Num(num)) => self.retyped(value, *num),
            (Type::Error(_), Type::AnyError) => Ok(Value { of: Type::AnyError, ..value }),
            // A mock service stands where any service may.
            (Type::Made(mock, _), Type::Made(id, _)) if mock != id && self.world.mock_of(*mock).is_some() && wanted == self.core_type("Service") => Ok(self.part_of_mock(value, 1)),
            (Type::Made(id, _), _) if *id == self.world.known.recording && wanted == self.core_type("Service") => Ok(self.service_in(value)),
            _ if self.unify(&given, &wanted) => Ok(value),
            _ => Err(value),
        }
    }

    /// Whether `fit` would work, without working out anything that is still open.
    pub fn would_fit(&mut self, value: &Value, wanted: &Type) -> bool {
        let open = (self.open.clone(), self.open_fails.clone());
        let fits = self.fit(value.clone(), wanted).is_ok();
        (self.open, self.open_fails) = open;
        fits
    }

    /// A number in another number type. One written in the code takes the type
    /// its place expects.
    // @spec TYPE-001, TYPE-002, TYPE-003, TYPE-011
    pub fn retyped(&mut self, value: Value, num: Num) -> Result<Value, Value> {
        let Type::Num(given) = self.settled(&value.of) else { return Err(value) };
        if given == num {
            return Ok(value);
        }
        if is_literal(&value) {
            let small_sum = num.is_small() && matches!(value.kind, Kind::Sum { .. });
            if (given.is_whole() || !num.is_whole()) && !small_sum {
                return Ok(literal_as(value, num));
            }
            return Err(value);
        }
        if given.widens_to(num) {
            let span = value.span;
            return Ok(Value::new(Kind::Widen(Box::new(value)), Type::Num(num), span));
        }
        Err(value)
    }

    /// Checks what had to be known by the end of a line.
    // @spec EXPR-005, EXPR-081, DATA-031, DATA-034
    pub fn line_done(&mut self) {
        for (span, of, message) in std::mem::take(&mut self.unsettled) {
            let of = self.settled(&of);
            if has_open(&of) {
                self.report(span, message);
                self.close(&of);
            }
        }
        for (span, name, of, parts) in std::mem::take(&mut self.asked_parts) {
            self.has_parts(span, &name, &of, &parts);
        }
        for (span, name, of, promise) in std::mem::take(&mut self.asked) {
            let of = self.settled(&of);
            if name == "JSON" {
                if let Some(why) = self.world.json_trouble(&of, promise) {
                    let problem = Problem::new(span, why);
                    let problem = if self.world.broken(&of, promise).is_some() { self.promise_note(problem, &of, promise) } else { problem };
                    self.problems.push(problem);
                }
                continue;
            }
            let Some(why) = self.world.broken(&of, promise) else { continue };
            let what = match promise {
                Promise::Ordered => "a type that < works on",
                Promise::Equal => "a type that == works on",
                _ => "data",
            };
            let problem = Problem::new(span, format!("{name} needs {what}, and {why}"));
            let problem = self.promise_note(problem, &of, promise);
            self.problems.push(problem);
        }
    }

    /// Says how a name in `< >` would keep a promise.
    // @spec DATA-033
    pub fn promise_note(&self, problem: Problem, of: &Type, promise: Promise) -> Problem {
        let Type::Generic(id) = of else { return problem };
        let word = match promise {
            Promise::Ordered => "Ordered",
            Promise::Equal => "Equal",
            _ => "Data",
        };
        problem.note(format!("try: <{}: {word}>", self.world.generics[*id].name))
    }

    /// Lets what is still open pass, once it has been reported.
    pub fn close(&mut self, of: &Type) {
        match of {
            Type::Open(id) => self.open[*id] = Some(Type::Wrong),
            Type::Made(_, inside) => inside.iter().for_each(|inner| self.close(inner)),
            Type::Function(function) => {
                function.params.iter().for_each(|(_, of)| self.close(of));
                self.close(&function.result);
            }
            Type::Lent(inner) => self.close(inner),
            _ => {}
        }
    }

    /// Reports a value that does not fit, with what would make it fit.
    // @spec TYPE-022, TYPE-023, TYPE-024
    pub fn mismatch(&mut self, problem: Problem, wanted: &Type, value: &Value) {
        let (wanted, given) = (self.settled(wanted), self.settled(&value.of));
        let notes = self.fitting(&wanted, &given, value);
        self.problems.push(notes.into_iter().fold(problem, Problem::note));
    }

    fn fitting(&self, wanted: &Type, given: &Type, value: &Value) -> Vec<String> {
        let what = self.written(value.span);
        let named = |of: &Type| match of {
            Type::Made(id, _) => match &self.world.types[*id].kind {
                TypeKind::Named(base) => Some((*id, base.clone())),
                _ => None,
            },
            _ => None,
        };
        let becomes = |of: &Type, base: &Type| of == base || matches!((of, base), (Type::Num(a), Type::Num(b)) if a.widens_to(*b));
        // @spec TYPING-021
        if matches!(given, Type::Made(id, _) if self.world.is_any(*id)) {
            return vec![format!("try: try Any.read({what})")];
        }
        let known = &self.world.known;
        match (named(wanted), named(given)) {
            (Some((a, _)), Some((b, _))) => {
                let why = |id: TypeId| self.world.types[id].why.map(|why| format!("{}: {}", self.world.types[id].name, self.world.why(why)));
                return [a, b].into_iter().filter_map(why).collect();
            }
            (Some((id, base)), None) if becomes(given, &base) || is_literal(value) && base.num().is_some() => {
                return vec![format!("try: {}({what})", self.world.types[id].name)];
            }
            (None, Some((_, base))) if becomes(&base, wanted) => return vec![format!("try: {what}.value")],
            _ => {}
        }
        let holds = |option: &Type, of: &Type| self.world.inside(option, known.option).is_some_and(|inside| becomes(of, &inside[0]) || becomes(&inside[0], of));
        match (wanted, given) {
            (Type::Num(num), Type::Num(_)) => vec![format!("try: {}{}({what})", if num.is_float() { "" } else { "try " }, num.name())],
            _ if holds(wanted, given) => vec![format!("try: Some({what})")],
            _ if holds(given, wanted) => vec![format!("try: {what} else ...")],
            _ => vec![],
        }
    }

    // ---- Filling in what was worked out ----

    pub fn settle_code(&mut self, code: &mut Code) {
        self.settle_locals(&mut code.locals);
        self.settle_body(&mut code.body);
        let mut known = std::mem::take(&mut self.waiting);
        known.iter_mut().for_each(|value| self.settle_value(value));
        self.known.extend(known);
        if self.file > 0 {
            self.closed_well(&mut code.body, true);
        }
    }

    fn settle_locals(&self, locals: &mut [Local]) {
        locals.iter_mut().for_each(|local| local.of = self.settled(&local.of));
    }

    fn settle_body(&mut self, body: &mut Body) {
        for line in &mut body.lines {
            match &mut line.kind {
                LineKind::Set(_, value) | LineKind::Value(value) | LineKind::Check(value) => self.settle_value(value),
                LineKind::Swap(swaps) => swaps.iter_mut().for_each(|(_, value)| self.settle_value(value)),
                LineKind::Step(_) => {}
                LineKind::Change { path, value, .. } => {
                    path.iter_mut().for_each(|step| self.settle_step(step));
                    self.settle_value(value);
                }
                LineKind::For { over, body, .. } => {
                    self.settle_value(over);
                    self.settle_body(body);
                }
                LineKind::While { test, body } => {
                    self.settle_value(test);
                    self.settle_body(body);
                }
            }
        }
    }

    fn settle_step(&mut self, step: &mut Step) {
        match step {
            Step::Field(of, _) => *of = self.settled(of),
            Step::Item(of, key) => {
                *of = self.settled(of);
                self.settle_value(key);
            }
        }
    }

    pub fn settle_value(&mut self, value: &mut Value) {
        value.of = self.settled(&value.of);
        match &mut value.kind {
            Kind::Number(digits) => self.number_fits(value.span, digits, false, value.of.num().unwrap_or(Num::Int)),
            Kind::Negative(inner) => {
                if let (Kind::Number(digits), Some(num)) = (&inner.kind, value.of.num()) {
                    inner.of = Type::Num(num);
                    self.number_fits(value.span, digits, true, num);
                    return;
                }
            }
            Kind::Lend { path, .. } => {
                path.iter_mut().for_each(|step| self.settle_step(step));
                return;
            }
            Kind::Named(_, generics) => generics.iter_mut().for_each(|of| *of = self.settled(of)),
            Kind::Call { generics, .. } => generics.iter_mut().for_each(|of| *of = self.settled(of)),
            Kind::Function(closure) => {
                let mut settled = Closure::clone(closure);
                settled.result = self.settled(&settled.result);
                self.settle_locals(&mut settled.locals);
                self.settle_body(&mut settled.body);
                *closure = settled.into();
                return;
            }
            _ => {}
        }
        value.kind.each_mut(&mut |part| match part {
            Part::Value(value) => self.settle_value(value),
            Part::Body(body) => self.settle_body(body),
        });
    }

    pub fn settle_test(&mut self, kind: &mut TestKind) {
        match kind {
            TestKind::Holds | TestKind::Exits { .. } => {}
            TestKind::Speed { gives, .. } => *gives = self.settled(gives),
            TestKind::Fails { fields, .. } => fields.iter_mut().flatten().for_each(|field| self.settle_value(field)),
            TestKind::After { actions, .. } => actions.iter_mut().for_each(|action| self.settle_value(action)),
            TestKind::Typing { lines: a, answers: b } | TestKind::Doing { steps: a, lines: b } => {
                self.settle_value(a);
                self.settle_value(b);
            }
            TestKind::Asking { calls, written: _, answers } => [calls, answers].into_iter().for_each(|value| self.settle_value(value)),
            TestKind::ForAny(names) => names.iter_mut().filter_map(|(_, from)| from.as_mut()).for_each(|from| self.settle_value(from)),
        }
    }

    /// Reports numbers written in the code that their type cannot hold.
    // @spec TYPE-002, EXPR-001
    pub fn number_fits(&mut self, span: Span, digits: &str, negative: bool, num: Num) {
        if num == Num::Decimal && digits.split('e').next().is_some_and(|digits| digits.replace('.', "").trim_start_matches('0').len() > 34) {
            self.report(span, "a Decimal holds up to 34 digits");
        }
        let Some((least, most)) = num.limits() else { return };
        // Digits that are too many for this are too many for every type.
        let value: Option<i128> = whole(digits);
        let fits = value.is_some_and(|value| if negative { -value >= least } else { value <= most });
        if !fits {
            let sign = if negative { "-" } else { "" };
            let shown = format!("{sign}{digits}");
            let what = if negative { "too far below zero" } else { "too big" };
            self.report(span, format!("{shown} is {what} for {}", a(num.name())));
        }
    }
}

/// A whole number written in the code, which may end in an exponent.
fn whole(digits: &str) -> Option<i128> {
    let Some((digits, exponent)) = digits.split_once('e') else { return digits.parse().ok() };
    digits.parse::<i128>().ok()?.checked_mul(10i128.checked_pow(exponent.parse().ok()?)?)
}

pub fn has_open(of: &Type) -> bool {
    match of {
        Type::Open(_) => true,
        Type::Made(_, inside) => inside.iter().any(has_open),
        Type::Function(function) => function.params.iter().any(|(_, of)| has_open(of)) || has_open(&function.result),
        Type::Lent(inner) => has_open(inner),
        _ => false,
    }
}

/// The type that holds the values of two number types, if there is one.
pub fn joined(a: Num, b: Num) -> Option<Num> {
    if a.widens_to(b) {
        Some(b)
    } else if b.widens_to(a) {
        Some(a)
    } else if a.is_small() && b.is_small() {
        Some(Num::Int)
    } else {
        None
    }
}

/// Whether a number is written in the code, or worked out from ones that are.
pub fn is_literal(value: &Value) -> bool {
    match &value.kind {
        Kind::Number(_) => true,
        Kind::Negative(value) => is_literal(value),
        Kind::Sum { left, right, .. } => is_literal(left) && is_literal(right),
        _ => false,
    }
}

fn literal_as(value: Value, num: Num) -> Value {
    let kind = match value.kind {
        Kind::Negative(inner) => Kind::Negative(Box::new(literal_as(*inner, num))),
        Kind::Sum { op, left, right, safe } => Kind::Sum { op, left: Box::new(literal_as(*left, num)), right: Box::new(literal_as(*right, num)), safe },
        kind => kind,
    };
    Value { kind, of: Type::Num(num), span: value.span }
}
