//! Reads blocks and their lines.

use super::*;

impl Reader<'_> {
    // @spec EXPR-092
    pub(super) fn block(&mut self) -> Read<Block> {
        if self.is("{") && self.token().breaks > 0 {
            return Err(Problem::new(self.last().end_only(), "{ goes at the end of this line"));
        }
        let open = self.need("{")?;
        self.block_after(open)
    }

    // @spec EXPR-090
    pub(super) fn block_after(&mut self, open: Span) -> Read<Block> {
        let mut lines = Vec::new();
        let straight = std::mem::take(&mut self.straight);
        loop {
            if self.is("}") {
                let close = self.step();
                return Ok(Block { span: open.to(close), lines });
            }
            if !lines.is_empty() && !self.fresh() {
                return Err(self.not_ended());
            }
            if let Kind::Sign(sign @ ("+" | "*" | "/" | "==" | "!=" | "<" | ">" | "<=" | ">=")) = self.kind() {
                return Err(Problem::new(self.here(), format!("a line does not start with {sign}. Put it at the end of the line before, inside parentheses")));
            }
            self.straight = straight;
            lines.push(self.line()?);
        }
    }

    pub(super) fn not_ended(&self) -> Problem {
        // @spec TOOL-019
        if self.is("fails") {
            let start = self.tokens[..self.at].iter().rposition(|token| token.breaks > 0).map_or(self.here().start, |at| self.tokens[at].span.start);
            let claim = self.text[start as usize..].lines().next().unwrap_or("").trim_end();
            return Problem::new(self.here(), "fails stands only in a test of one line").note(format!("try: test {claim}"));
        }
        self.expected("a line break or }")
    }

    pub(super) fn line(&mut self) -> Read<Line> {
        let apart = self.token().breaks > 1;
        let start = self.here();
        let kind = self.line_kind()?;
        Ok(Line { span: start.to(self.last()), apart, kind })
    }

    // @spec EXPR-060, EXPR-061
    pub(super) fn line_kind(&mut self) -> Read<LineKind> {
        let straight = std::mem::take(&mut self.straight);
        // @spec VIEW-101
        if self.view && matches!(self.ahead(1), Kind::Name(_)) {
            if self.is("state") {
                return Err(Problem::new(self.here(), "a view's state goes at the top of the view, before what it shows"));
            } else if self.is("action") {
                return Err(Problem::new(self.here(), "a view's action goes at the top of the view, after its states"));
            }
        }
        if self.is("const") || self.is("var") {
            let var = self.is("var");
            self.step();
            let name = self.name_here(if var { "the var's name" } else { "the const's name" })?;
            let kind = if self.eat_here(":") { Some(self.type_ref()?) } else { None };
            self.need_here("=")?;
            let value = self.value()?;
            self.choices(if var { "var" } else { "const" }, &name)?;
            return Ok(LineKind::Name { var, name, kind, value });
        }
        if self.is("for") {
            self.step();
            let mut names = vec![self.name("a name for each item")?];
            if self.eat(",") {
                names.push(self.name("a name for each item")?);
            }
            self.need("in")?;
            let tried = if self.is("try") { Some(self.step()) } else { None };
            let over = self.expr()?;
            let keyed = if self.eat_here("keyed") { Some(self.expr()?) } else { None };
            return Ok(LineKind::For { names, tried, over, keyed, body: self.block()? });
        }
        if self.is("while") {
            self.step();
            let test = self.expr()?;
            self.no_change()?;
            return Ok(LineKind::While { test, body: self.block()? });
        }
        if self.is("step") && matches!(self.ahead(1), Kind::Text(_)) && self.tokens[self.at + 1].breaks == 0 {
            return self.step_of_test(straight);
        }
        if self.is("swap") && matches!(self.ahead(1), Kind::Name(_)) && self.tokens[self.at + 1].breaks == 0 {
            return self.swap();
        }
        let value = self.expr()?;
        if self.view {
            let keyed = if self.eat_here("keyed") { Some(self.expr()?) } else { None };
            let children = if self.is("{") && !self.fresh() { Some(self.block()?) } else { None };
            if keyed.is_some() || children.is_some() {
                return Ok(LineKind::View { view: value, keyed, children });
            }
        }
        if let (false, Kind::Sign(sign @ ("=" | "+=" | "-=" | "*=" | "/="))) = (self.fresh(), self.kind().clone()) {
            self.step();
            let sign = Some(sign).filter(|sign| *sign != "=").and_then(|sign| sign.chars().next());
            return Ok(LineKind::Change { to: value, sign, value: self.value()? });
        }
        Ok(LineKind::Expr(value))
    }

    /// The value after `=`.
    pub(super) fn value(&mut self) -> Read<Expr> {
        for word in ["for", "while"] {
            if self.is(word) {
                return Err(Problem::new(self.here(), format!("{word} gives no value, so it stands on a line of its own")));
            }
        }
        self.expr()
    }

    pub(super) fn no_change(&self) -> Read<()> {
        if !self.fresh() && matches!(self.kind(), Kind::Sign("=" | "+=" | "-=" | "*=" | "/=")) {
            return Err(Problem::new(self.here(), format!("{} changes a value on a line of its own. To compare, use ==", if self.is("=") { "=" } else { "this" })));
        }
        Ok(())
    }
}
