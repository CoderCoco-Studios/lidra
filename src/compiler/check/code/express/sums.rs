//! Checks what joins two values: `or`, `is`, sums and comparisons.

use super::*;

impl<'a> Checker<'a> {
    pub(super) fn negative(&mut self, span: Span, value: &'a tree::Expr, wanted: Option<&Type>) -> Value {
        let value = self.expr(value, wanted);
        match self.settled(&value.of) {
            Type::Num(num) => {
                let num = if num.is_small() && !is_literal(&value) { Num::Int } else { num };
                let value = self.fit(value, &Type::Num(num)).unwrap_or_else(|value| value);
                Value::new(Kind::Negative(Box::new(value)), Type::Num(num), span)
            }
            Type::Wrong | Type::Never => value,
            other => {
                let given = self.world.a(&other);
                self.report(span, format!("- needs a number, but got {given}"));
                Value::wrong(span)
            }
        }
    }

    // @spec EXPR-030, EXPR-031, EXPR-032
    pub(super) fn otherwise(&mut self, span: Span, value: &'a tree::Expr, other: &'a tree::Expr, wanted: Option<&Type>) -> Value {
        let option = wanted.map(|wanted| self.world.option(wanted.clone()));
        let made = self.expr(value, option.as_ref());
        let of = self.settled(&made.of);
        let Some(inner) = self.world.inside(&of, self.world.known.option).map(|inside| inside[0].clone()) else {
            if of.is_value() {
                let (what, of) = (self.written(value.span), self.world.a(&of));
                self.report(value.span, format!("else gives what to use for None, but {what} is {of}, which is always there"));
            }
            self.expr(other, wanted);
            return Value::wrong(span);
        };
        let before = self.place.not_zero.clone();
        let other = self.expr(other, Some(&inner));
        self.place.not_zero = before;
        let other = self.fit(other, &inner).unwrap_or_else(|other| {
            let (gives, holds) = (self.a(&other.of), self.a(&inner));
            let problem = Problem::new(other.span, format!("this else gives {gives}, but the Option holds {holds}"));
            self.mismatch(problem, &inner, &other);
            other
        });
        Value::new(Kind::Else(Box::new(made), Box::new(other)), inner, span)
    }

    // @spec EXPR-040, EXPR-042
    pub(super) fn is(&mut self, span: Span, value: &'a tree::Expr, pattern: &'a tree::Pattern) -> Value {
        let made = std::mem::replace(&mut self.place.names_made, false);
        let value = self.expr(value, None);
        let of = self.settled(&value.of);
        let before = self.place.scope.len();
        let checked = self.pattern(pattern, &of);
        if !made && self.place.scope.len() > before {
            let made = self.place.scope.split_off(before);
            let (what, name) = (self.written(span), self.place.locals[made[0]].name.clone());
            self.report(span, format!("{what} may not fit, so {name} could not be used here. Use it in the condition of an if or while, joined by and"));
            made.into_iter().for_each(|id| self.place.about[id].used = true);
        }
        Value::new(Kind::Is(Box::new(value), Box::new(checked)), Type::Bool, span)
    }

    // @spec EXPR-010, EXPR-014, EXPR-015
    pub(super) fn two(&mut self, span: Span, op: Op, left: &'a tree::Expr, right: &'a tree::Expr, wanted: Option<&Type>) -> Value {
        match op {
            Op::And | Op::Or => {
                let left = self.expr(left, Some(&Type::Bool));
                self.needs_bool(&left, op.sign());
                let before = self.place.not_zero.clone();
                self.learn(&left, op == Op::And);
                let right = self.expr(right, Some(&Type::Bool));
                self.needs_bool(&right, op.sign());
                self.place.not_zero = before;
                let (left, right) = (Box::new(left), Box::new(right));
                Value::new(if op == Op::And { Kind::Both(left, right) } else { Kind::Either(left, right) }, Type::Bool, span)
            }
            Op::To | Op::Until => {
                let [from, end] = [left, right].map(|side| {
                    let side = self.expr(side, None);
                    self.fit(side, &Type::INT).unwrap_or_else(|side| {
                        let given = self.a(&side.of);
                        self.report(side.span, format!("a range goes between whole numbers, but this gives {given}"));
                        Value::wrong(side.span)
                    })
                });
                Value::new(Kind::Range { from: Box::new(from), end: Box::new(end), whole: op == Op::To }, Type::Range(Num::Int), span)
            }
            Op::Plus | Op::Minus | Op::Times | Op::Over => {
                let wanted = wanted.map(|wanted| self.settled(wanted)).filter(|wanted| wanted.num().is_some_and(|num| !num.is_small()));
                // Dividing whole numbers never gives a whole-number type.
                let wanted = wanted.filter(|wanted| op != Op::Over || !wanted.num().is_some_and(Num::is_whole));
                let [left, right] = [left, right].map(|side| self.expr(side, wanted.as_ref().filter(|_| numeral(side))));
                let sign = op.sign().chars().next().unwrap_or('+');
                let safe = self.not_zero(&right);
                self.sum(span, sign, left, right, safe)
            }
            _ => {
                let given = self.expr(left, None);
                let of = self.settled(&given.of);
                let other = self.expr(right, Some(&of).filter(|of| !is_literal(&given) && of.is_value()));
                self.compare(span, op, given, other)
            }
        }
    }

    // @spec EXPR-016, TYPE-003, TYPE-008, TYPE-010, ERR-020
    pub fn sum(&mut self, span: Span, sign: char, left: Value, right: Value, safe: bool) -> Value {
        let types = [self.settled(&left.of), self.settled(&right.of)];
        if types.iter().any(|of| matches!(of, Type::Wrong | Type::Never)) {
            return Value::wrong(span);
        }
        if let Some(made) = self.time_sum(span, sign, &left, &right, &types) {
            return made;
        }
        if let Some((side, of)) = [&left, &right].into_iter().zip(&types).find(|(_, of)| of.num().is_none()) {
            let given = self.world.a(of);
            let problem = if sign == '+' && *of == Type::Text {
                let part = |side: &Value| match &side.kind {
                    Kind::Text(_) => self.written(side.span).trim_matches('"').to_string(),
                    _ => format!("{{{}}}", self.written(side.span)),
                };
                let whole = format!("try: \"{}{}\"", part(&left), part(&right));
                Problem::new(span, format!("+ adds numbers, but got {given}. To join texts, put them in braces")).note(whole)
            } else {
                Problem::new(side.span, format!("{sign} needs numbers, but got {given}"))
            };
            self.problems.push(problem);
            return Value::wrong(span);
        }
        let other = self.written(right.span);
        let Some((left, right, num)) = self.same_number(left, right, sign == '/') else {
            let [left, right] = types.map(|of| self.world.a(&of));
            self.report(span, format!("{sign} cannot mix {left} and {right}. Convert one, such as Float({other})"));
            return Value::wrong(span);
        };
        let safe = safe || num.is_float();
        if sign == '/' && !safe {
            self.can_fail(span, &Fails::from([Fail::Known(self.world.known.divide_by_zero)]));
        }
        Value::new(Kind::Sum { op: sign, left: Box::new(left), right: Box::new(right), safe }, Type::Num(num), span)
    }

    /// A sum with lengths of time or moments, if this is one.
    // @spec TIME-003
    pub(super) fn time_sum(&mut self, span: Span, sign: char, left: &Value, right: &Value, types: &[Type; 2]) -> Option<Value> {
        #[derive(PartialEq, Clone, Copy)]
        enum Side {
            Moment,
            Length,
            Number,
            Day,
            Period,
            Other,
        }
        let known = self.world.known;
        let [a, b] = [0, 1].map(|at| match &types[at] {
            Type::Made(id, _) if *id == known.time => Side::Moment,
            Type::Made(id, _) if *id == known.duration => Side::Length,
            Type::Made(id, _) if known.is_calendar(*id) || *id == known.zoned_time => Side::Day,
            Type::Made(id, _) if *id == known.period => Side::Period,
            Type::Num(num) if !num.is_float() => Side::Number,
            _ => Side::Other,
        });
        if ![a, b].iter().any(|side| [Side::Moment, Side::Length, Side::Day, Side::Period].contains(side)) {
            return None;
        }
        // @spec TIME-060
        if let (Side::Day, '+' | '-', Side::Period, Type::Made(id, _)) = (a, sign, b, &types[0]) {
            let moves = if sign == '+' { "date_plus" } else { "date_minus" };
            if let (true, Some(Meaning::Function(function))) = (*id == known.date, self.world.names[0].get(moves).copied()) {
                self.place.calls.insert(function);
                let args = vec![left.clone(), right.clone()];
                return Some(Value::new(Kind::Call { function, generics: vec![], args, safe: true }, types[0].clone(), span));
            }
        }
        let made = match (a, sign, b) {
            (Side::Length, '+' | '-', Side::Length) | (Side::Moment, '-', Side::Moment) | (Side::Length, '*', Side::Number) | (Side::Number, '*', Side::Length) => known.duration,
            (Side::Moment, '+' | '-', Side::Length) => known.time,
            _ => {
                let [a, b] = [0, 1].map(|at| self.world.a(&types[at]));
                self.report(span, format!("{sign} cannot join {a} and {b}"));
                return Some(Value::wrong(span));
            }
        };
        let [left, right] = [left, right].map(|side| {
            if self.settled(&side.of).num().is_some() {
                return self.fit(side.clone(), &Type::DECIMAL).unwrap_or_else(|side| side);
            }
            Value::new(Kind::Unwrap(Box::new(side.clone())), Type::DECIMAL, side.span)
        });
        let sum = Value::new(Kind::Sum { op: sign, left: Box::new(left), right: Box::new(right), safe: true }, Type::DECIMAL, span);
        Some(Value::new(Kind::Wrap(Box::new(sum), Rules::None), Type::Made(made, vec![]), span))
    }

    /// Puts two numbers in the type that working with both of them uses.
    pub(super) fn same_number(&mut self, left: Value, right: Value, divides: bool) -> Option<(Value, Value, Num)> {
        let (a, b) = (self.settled(&left.of).num()?, self.settled(&right.of).num()?);
        let mut num = match [is_literal(&left), is_literal(&right)] {
            [true, false] if self.would_fit(&left, &Type::Num(b)) => b,
            [false, true] if self.would_fit(&right, &Type::Num(a)) => a,
            _ => match joined(a, b) {
                Some(num) => num,
                None if self.would_fit(&right, &Type::Num(a)) => a,
                None if self.would_fit(&left, &Type::Num(b)) => b,
                None => return None,
            },
        };
        if num.is_small() {
            num = Num::Int;
        }
        if divides && num.is_whole() {
            num = Num::Decimal;
        }
        let of = Type::Num(num);
        Some((self.fit(left, &of).ok()?, self.fit(right, &of).ok()?, num))
    }

    // @spec EXPR-050, EXPR-051, EXPR-052, APP-058
    pub(super) fn compare(&mut self, span: Span, op: Op, left: Value, right: Value) -> Value {
        let sign = op.sign();
        let wrong = Value::new(Kind::Wrong, Type::Bool, span);
        let types = [self.settled(&left.of), self.settled(&right.of)];
        if types.iter().any(|of| matches!(of, Type::Wrong | Type::Never)) {
            return wrong;
        }
        let ordering = !matches!(op, Op::Equal | Op::Differs);
        let sides = match types {
            [Type::Num(_), Type::Num(_)] => self.same_number(left.clone(), right.clone(), false).map(|(left, right, _)| (left, right)),
            _ => self.fit(right.clone(), &left.of).ok().map(|right| (left.clone(), right)),
        };
        let Some((left, right)) = sides else {
            let [a, b] = types.map(|of| self.world.a(&of));
            let problem = Problem::new(span, format!("{sign} compares two of the same type, but this one compares {a} with {b}"));
            self.mismatch(problem, &left.of, &right);
            return wrong;
        };
        let of = self.settled(&left.of);
        if let Some(problem) = self.uncomparable(span, sign, &of, ordering) {
            self.problems.push(problem);
        }
        // @spec TESTLIB-010
        let (left, right) = match if op == Op::Equal { self.as_saved(left, right, span) } else { Err((left, right)) } {
            Ok(value) => return value,
            Err(sides) => sides,
        };
        Value::new(Kind::Compare { op: sign, left: Box::new(left), right: Box::new(right) }, Type::Bool, span)
    }

    /// Why two values of a type cannot be compared, if so.
    pub(super) fn uncomparable(&self, span: Span, sign: &str, of: &Type, ordering: bool) -> Option<Problem> {
        let what = self.world.a(of);
        if ordering && of.num().is_some() {
            return None;
        }
        if let Type::Num(num) = of {
            let why = format!("{sign} cannot compare {what}, because two sums that should be equal rarely are. Use near");
            return Some(Problem::new(span, why).note("try: a.near(other: b, within: 0.001)")).filter(|_| num.is_float());
        }
        let promise = if ordering { Promise::Ordered } else { Promise::Equal };
        let why = self.world.broken(of, promise)?;
        if let Type::Generic(id) = of {
            let able = if ordering { "put in order" } else { "compared" };
            let problem = Problem::new(span, format!("{sign} needs to know that every {} can be {able}", self.world.generics[*id].name));
            return Some(self.promise_note(problem, of, promise));
        }
        if ordering {
            return Some(Problem::new(span, format!("{sign} puts numbers or texts in order, but got {what}")));
        }
        let why = why.replace(&format!("{what}'s "), "its ").replace(&what, "it");
        let why = if why.ends_with("is a function") { format!("{why}, which is not data") } else { why };
        Some(Problem::new(span, format!("{sign} cannot compare {what}, because {why}")))
    }
}
