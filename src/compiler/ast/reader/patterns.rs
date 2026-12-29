//! Reads conditions, `match` and its patterns.

use super::*;

impl Reader<'_> {
    // @spec EXPR-034
    pub(super) fn condition(&mut self) -> Read<Expr> {
        let start = self.need("if")?;
        let test = Box::new(self.expr()?);
        self.no_change()?;
        let then = self.block()?;
        let mut other = None;
        if self.is("else") && !self.fresh() {
            self.step();
            other = Some(if self.is("if") {
                let next = self.condition()?;
                let line = Line { span: next.span, apart: false, kind: LineKind::Expr(next.clone()) };
                Block { span: next.span, lines: vec![line] }
            } else if self.is("{") {
                self.block()?
            } else {
                return Err(self.expected("{ or if"));
            });
        } else if self.is("else") {
            return Err(Problem::new(self.here(), "else goes on the line of the } before it"));
        }
        Ok(Expr { span: start.to(self.last()), kind: ExprKind::If { test, then, other } })
    }

    // @spec FLOW-019
    pub(super) fn matching(&mut self) -> Read<Expr> {
        let start = self.need("match")?;
        let on = Box::new(self.expr()?);
        if self.is("{") && self.fresh() {
            return Err(Problem::new(self.last().end_only(), "{ goes at the end of this line"));
        }
        self.need("{")?;
        let mut branches: Vec<Branch> = Vec::new();
        while !self.eat("}") {
            if !branches.is_empty() && !self.fresh() {
                return Err(self.not_ended());
            }
            let from = self.here();
            let pattern = self.pattern()?;
            let test = if self.eat_here("if") { Some(self.expr()?) } else { None };
            self.need("=>")?;
            let braces = self.is("{");
            let body = if braces {
                self.block()?
            } else {
                let line = self.line()?;
                Block { span: line.span, lines: vec![line] }
            };
            branches.push(Branch { span: from.to(pattern.span), pattern, test, body, braces });
        }
        Ok(Expr { span: start.to(self.last()), kind: ExprKind::Match { on, branches } })
    }

    // ---- Patterns ----

    pub(super) fn pattern(&mut self) -> Read<Pattern> {
        let start = self.here();
        let first = self.lone_pattern()?;
        let mut pattern = first;
        if self.is("|") {
            let mut all = vec![pattern];
            while self.eat("|") {
                all.push(self.lone_pattern()?);
            }
            pattern = Pattern { span: start.to(self.last()), kind: PatternKind::Either(all) };
        }
        if self.eat_here("as") {
            let name = self.name("a name")?;
            pattern = Pattern { span: start.to(name.span), kind: PatternKind::As { inner: Box::new(pattern), name } };
        }
        Ok(pattern)
    }

    pub(super) fn number_pattern(&mut self) -> Read<String> {
        let minus = self.eat("-");
        let Kind::Number(digits) = self.kind().clone() else { return Err(self.expected("a number")) };
        self.step();
        Ok(if minus { format!("-{digits}") } else { digits })
    }

    // @spec FLOW-003, FLOW-007, FLOW-012
    pub(super) fn lone_pattern(&mut self) -> Read<Pattern> {
        let start = self.here();
        let kind = match self.kind().clone() {
            Kind::Number(_) | Kind::Sign("-") => {
                let from = self.number_pattern()?;
                let whole = self.is("to");
                if whole || self.is("until") {
                    self.step();
                    PatternKind::Range { from, end: self.number_pattern()?, whole }
                } else {
                    PatternKind::Number(from)
                }
            }
            Kind::Text(_) => {
                let words = self.words("")?;
                for pair in words.parts.windows(2) {
                    if let [Part::Insert(a), Part::Insert(b)] = pair {
                        let written = |expr: &Expr| self.text[expr.span.start as usize..expr.span.end as usize].trim().to_string();
                        return Err(Problem::new(start, format!("{{{}}} and {{{}}} touch, so nothing says where one ends", written(a), written(b))));
                    }
                }
                let simple = |part: &Part| match part {
                    Part::Plain(_) => true,
                    Part::Insert(expr) => matches!(&expr.kind, ExprKind::Name(name) if !name.starts_with(|first: char| first.is_ascii_uppercase())),
                };
                if !words.parts.iter().all(simple) {
                    return Err(Problem::new(start, "braces in a pattern hold a new name, or _"));
                }
                PatternKind::Text { words }
            }
            Kind::Name(word) if word == "true" || word == "false" => {
                self.step();
                PatternKind::Bool(word == "true")
            }
            Kind::Name(word) if word == "_" => {
                self.step();
                PatternKind::Any
            }
            Kind::Sign("(") => {
                self.step();
                let inner = self.pattern()?;
                self.need(")")?;
                return Ok(inner);
            }
            Kind::Sign("[") => {
                self.step();
                let (mut items, mut rest) = (Vec::new(), None);
                while !self.is("]") {
                    if self.is("..") {
                        let dots = self.step();
                        rest = Some(self.name("a name for the others, or _")?);
                        self.eat(",");
                        if !self.is("]") {
                            return Err(Problem::new(dots, ".. comes last in a list"));
                        }
                        break;
                    }
                    items.push(self.pattern()?);
                    if !self.eat(",") && !self.is("]") {
                        return Err(self.expected(", or ]"));
                    }
                }
                self.step();
                PatternKind::List { items, rest }
            }
            Kind::Name(word) if word.starts_with(|first: char| first.is_ascii_uppercase()) => {
                let name = self.dotted_name("a pattern")?.text;
                let mut fields = Vec::new();
                if self.is("(") && !self.fresh() {
                    self.step();
                    while !self.is(")") {
                        let named = matches!(self.kind(), Kind::Name(_)) && matches!(self.ahead(1), Kind::Sign(":"));
                        let field = if named { Some(self.name("a field's name")?) } else { None };
                        if named {
                            self.need(":")?;
                        }
                        fields.push((field, self.pattern()?));
                        if !self.eat(",") && !self.is(")") {
                            return Err(self.expected(", or )"));
                        }
                    }
                    self.step();
                }
                PatternKind::Case { name, fields }
            }
            Kind::Name(_) => PatternKind::Name(self.name("a pattern")?.text),
            _ => return Err(self.expected("a pattern, such as a value, a case, a name or _")),
        };
        Ok(Pattern { span: start.to(self.last()), kind })
    }
}
