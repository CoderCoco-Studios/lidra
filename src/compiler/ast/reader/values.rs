//! Reads what gives a value, from `or` down to a name or a number.

use super::*;

impl Reader<'_> {
    // @spec EXPR-010, EXPR-020, EXPR-033
    pub(super) fn expr(&mut self) -> Read<Expr> {
        let start = self.here();
        let of = |reader: &Reader, kind: ExprKind| Expr { span: start.to(reader.last()), kind };
        if let Kind::Name(word) = self.kind().clone() {
            match word.as_str() {
                "try" => {
                    self.step();
                    let value = Box::new(self.expr()?);
                    return Ok(of(self, ExprKind::Try(value)));
                }
                "fail" => {
                    self.step();
                    if !matches!(self.kind(), Kind::Name(name) if !is_word(name)) || self.fresh() {
                        return Err(self.expected("the name of an error"));
                    }
                    let value = Box::new(self.postfix()?);
                    return Ok(of(self, ExprKind::Fail(value)));
                }
                "bug" => {
                    self.step();
                    let words = self.words_here("the reason in quotes")?;
                    return Ok(of(self, ExprKind::Bug(words)));
                }
                "return" => {
                    self.step();
                    let value = if self.fresh() || self.is("}") || self.is(")") || self.is(",") { None } else { Some(Box::new(self.expr()?)) };
                    return Ok(of(self, ExprKind::Return(value)));
                }
                "break" | "continue" => {
                    self.step();
                    return Ok(of(self, if word == "break" { ExprKind::Break } else { ExprKind::Continue }));
                }
                "if" => return self.condition(),
                "match" => return self.matching(),
                "with" if !self.own || matches!(self.ahead(1), Kind::Name(_)) => {
                    self.step();
                    let mut opens = Vec::new();
                    loop {
                        let name = self.name("a name")?;
                        self.need("=")?;
                        opens.push((name, self.expr()?));
                        if !self.eat(",") {
                            break;
                        }
                    }
                    let body = self.block()?;
                    return Ok(of(self, ExprKind::With { opens, body }));
                }
                "together" => {
                    self.step();
                    let body = self.block()?;
                    return Ok(of(self, ExprKind::Together(body)));
                }
                _ => {}
            }
        }
        let value = self.logic()?;
        if self.eat_here("else") {
            let other = self.expr()?;
            return Ok(of(self, ExprKind::Else { value: Box::new(value), other: Box::new(other) }));
        }
        Ok(value)
    }

    pub(super) fn two(op: Op, left: Expr, right: Expr) -> Expr {
        Expr { span: left.span.to(right.span), kind: ExprKind::Two { op, left: Box::new(left), right: Box::new(right) } }
    }

    // @spec EXPR-013
    pub(super) fn logic(&mut self) -> Read<Expr> {
        let mut left = self.not()?;
        let mut first = None;
        while !self.fresh_unless_brackets() && (self.is("and") || self.is("or")) {
            let op = if self.is("and") { Op::And } else { Op::Or };
            if first.is_some_and(|first| first != op) {
                return Err(Problem::new(self.here(), "and and or do not mix. Put parentheses around one of them"));
            }
            first = Some(op);
            self.step();
            left = Reader::two(op, left, self.not()?);
        }
        Ok(left)
    }

    /// A line break ends an expression, unless brackets are open around it.
    pub(super) fn fresh_unless_brackets(&self) -> bool {
        self.fresh() && !self.in_brackets()
    }

    pub(super) fn in_brackets(&self) -> bool {
        let mut depth = 0;
        for token in self.tokens[..self.at].iter().rev() {
            match token.kind {
                Kind::Sign(")" | "]" | "}") => depth += 1,
                Kind::Sign("(" | "[") if depth == 0 => return true,
                Kind::Sign("{") if depth == 0 => return false,
                Kind::Sign("(" | "[" | "{") => depth -= 1,
                _ => {}
            }
        }
        false
    }

    pub(super) fn not(&mut self) -> Read<Expr> {
        if self.is("not") {
            let start = self.step();
            let value = self.not()?;
            return Ok(Expr { span: start.to(value.span), kind: ExprKind::Not(Box::new(value)) });
        }
        self.comparison()
    }

    pub(super) fn comparing(&self) -> Option<Op> {
        if self.fresh_unless_brackets() {
            return None;
        }
        match self.kind() {
            Kind::Sign("==") => Some(Op::Equal),
            Kind::Sign("!=") => Some(Op::Differs),
            Kind::Sign("<") => Some(Op::Less),
            Kind::Sign("<=") => Some(Op::AtMost),
            Kind::Sign(">") => Some(Op::More),
            Kind::Sign(">=") => Some(Op::AtLeast),
            _ => None,
        }
    }

    // @spec EXPR-012, DATA-032
    pub(super) fn comparison(&mut self) -> Read<Expr> {
        let left = self.range()?;
        if self.is("is") && !self.fresh_unless_brackets() {
            self.step();
            let pattern = self.pattern()?;
            let span = left.span.to(pattern.span);
            return Ok(Expr { span, kind: ExprKind::Is { value: Box::new(left), pattern: Box::new(pattern) } });
        }
        let Some(op) = self.comparing() else { return Ok(left) };
        let sign = self.step();
        if op == Op::More && self.is(">") && self.here().start == sign.end {
            return Err(Problem::new(sign, "Lidra writes a >> b as a.shift_right(b)"));
        }
        // @spec TOOL-019
        let typed = matches!(left.kind, ExprKind::Name(_) | ExprKind::Field { .. }) && matches!(self.kind(), Kind::Name(name) if name.starts_with(|first: char| first.is_ascii_uppercase()));
        if op == Op::Less && typed && matches!(self.ahead(1), Kind::Sign(">" | "," | "<")) {
            return Err(Problem::new(sign, "a call does not write its types. Give the name that holds the result a type, such as const found: List<Text> = ..."));
        }
        let right = self.range()?;
        if let Some(next) = self.comparing() {
            let written = |span: Span| &self.text[span.start as usize..span.end as usize];
            let problem = Problem::new(self.here(), "comparisons do not chain");
            let mut rest = Reader { text: self.text, file: self.file, tokens: self.tokens.clone(), at: self.at + 1, own: self.own, view: false, tests: self.tests, straight: false, reasons: vec![], within: None };
            let Ok(last) = rest.range() else { return Err(problem) };
            let (left, right) = (written(left.span), written(right.span));
            return Err(problem.note(format!("try: {left} {} {right} and {right} {} {}", op.sign(), next.sign(), written(last.span))));
        }
        Ok(Reader::two(op, left, right))
    }

    pub(super) fn range(&mut self) -> Read<Expr> {
        let left = self.sum()?;
        let op = |reader: &Reader| if reader.fresh_unless_brackets() { None } else if reader.is("to") { Some(Op::To) } else if reader.is("until") { Some(Op::Until) } else { None };
        let Some(found) = op(self) else { return Ok(left) };
        self.step();
        let right = self.sum()?;
        if op(self).is_some() {
            return Err(Problem::new(self.here(), "a range has one start and one end"));
        }
        Ok(Reader::two(found, left, right))
    }

    // @spec EXPR-011
    pub(super) fn sum(&mut self) -> Read<Expr> {
        let mut left = self.term()?;
        while !self.fresh_unless_brackets() && (self.is("+") || self.is("-")) {
            let op = if self.is("+") { Op::Plus } else { Op::Minus };
            self.step();
            left = Reader::two(op, left, self.term()?);
        }
        Ok(left)
    }

    pub(super) fn term(&mut self) -> Read<Expr> {
        let mut left = self.negative()?;
        while !self.fresh_unless_brackets() && (self.is("*") || self.is("/")) {
            let op = if self.is("*") { Op::Times } else { Op::Over };
            self.step();
            left = Reader::two(op, left, self.negative()?);
        }
        Ok(left)
    }

    pub(super) fn negative(&mut self) -> Read<Expr> {
        if self.is("-") {
            let start = self.step();
            let value = self.negative()?;
            return Ok(Expr { span: start.to(value.span), kind: ExprKind::Negative(Box::new(value)) });
        }
        self.postfix()
    }

    pub(super) fn postfix(&mut self) -> Read<Expr> {
        let mut value = self.primary()?;
        loop {
            let start = value.span;
            if self.is(".") {
                self.step();
                let wanted = "what to use of it, such as count";
                let name = if matches!(self.kind(), Kind::Name(_)) { self.any_name()? } else { return Err(self.expected(wanted)) };
                value = Expr { span: start.to(name.span), kind: ExprKind::Field { on: Box::new(value), name } };
            } else if self.is("(") && !self.fresh() {
                value = self.call(value)?;
            } else if self.is("[") && !self.fresh() {
                self.step();
                let at = self.expr()?;
                let close = self.need("]")?;
                value = Expr { span: start.to(close), kind: ExprKind::Item { on: Box::new(value), at: Box::new(at) } };
            } else {
                return Ok(value);
            }
        }
    }

    // @spec EXPR-070
    pub(super) fn call(&mut self, on: Expr) -> Read<Expr> {
        self.need("(")?;
        let mut args = Vec::new();
        while !self.is(")") {
            let named = matches!(self.kind(), Kind::Name(_)) && matches!(self.ahead(1), Kind::Sign(":"));
            let name = if named { Some(self.any_name()?) } else { None };
            if named {
                self.need(":")?;
            }
            let here = self.here();
            // @spec PTR-003
            let value = if self.shares() {
                let value = self.expr()?;
                Expr { span: here.to(value.span), kind: ExprKind::Shared(Box::new(value)) }
            } else {
                self.expr()?
            };
            args.push(Arg { name, value });
            self.no_change()?;
            if !self.eat(",") && !self.is(")") {
                return Err(self.expected(", or )"));
            }
        }
        let close = self.step();
        Ok(Expr { span: on.span.to(close), kind: ExprKind::Call { on: Box::new(on), args } })
    }

    pub(super) fn primary(&mut self) -> Read<Expr> {
        let start = self.here();
        let of = |span: Span, kind: ExprKind| Ok(Expr { span, kind });
        match self.kind().clone() {
            Kind::Number(digits) => {
                self.step();
                of(start, ExprKind::Number(digits))
            }
            Kind::Text(_) => {
                let words = self.words("")?;
                of(start, ExprKind::Text(words))
            }
            Kind::Sign("(") => {
                self.step();
                let value = self.expr()?;
                self.no_change()?;
                let close = self.need(")")?;
                of(start.to(close), ExprKind::Parens(Box::new(value)))
            }
            Kind::Sign("[") => self.list(),
            Kind::Name(word) => match word.as_str() {
                "true" | "false" => {
                    self.step();
                    of(start, ExprKind::Bool(word == "true"))
                }
                "fn" => {
                    self.step();
                    self.need_here("(")?;
                    let mut params = Vec::new();
                    while !self.eat(")") {
                        let shared = self.shares();
                        let name = self.name("a parameter's name or )")?;
                        let kind = if self.eat(":") { Some(self.type_ref()?) } else { None };
                        params.push(Param { shared, name, kind, start: None, choices: vec![] });
                        if !self.eat(",") && !self.is(")") {
                            return Err(self.expected(", or )"));
                        }
                    }
                    // @spec TOOL-019
                    if self.is("->") {
                        let problem = Problem::new(self.here(), "a function without a name does not say what it gives. Lidra works it out");
                        return Err(problem.note("try: take -> and the type out"));
                    }
                    let was = std::mem::replace(&mut self.view, false);
                    let body = self.block()?;
                    self.view = was;
                    of(start.to(self.last()), ExprKind::Function { params, body })
                }
                word if START_WORDS.contains(&word) && !self.own => Err(Problem::new(start, format!("{word} goes at the start of a value, or in parentheses"))),
                _ => {
                    let name = self.name("a value")?;
                    of(start, ExprKind::Name(name.text))
                }
            },
            _ => Err(self.expected("a value")),
        }
    }

    pub(super) fn list(&mut self) -> Read<Expr> {
        let start = self.need("[")?;
        if self.is(":") && matches!(self.ahead(1), Kind::Sign("]")) {
            self.step();
            let close = self.step();
            return Ok(Expr { span: start.to(close), kind: ExprKind::Map(Vec::new()) });
        }
        let (mut items, mut pairs) = (Vec::new(), Vec::new());
        while !self.is("]") {
            let item = self.expr()?;
            if self.is(":") && items.is_empty() || !pairs.is_empty() {
                self.need(":")?;
                pairs.push((item, self.expr()?));
            } else {
                items.push(item);
            }
            if !self.eat(",") && !self.is("]") {
                return Err(self.expected(", or ]"));
            }
        }
        let close = self.step();
        let kind = if pairs.is_empty() { ExprKind::List(items) } else { ExprKind::Map(pairs) };
        Ok(Expr { span: start.to(close), kind })
    }
}
