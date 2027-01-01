//! Reads what only a tests file holds: tests, mocks, swaps and steps.

use super::*;

impl Reader<'_> {
    pub(super) fn test(&mut self) -> Read<Test> {
        self.need("test")?;
        let mut proves = None;
        let named = |skip: usize, reader: &Reader| matches!(reader.ahead(skip), Kind::Name(_)) && matches!(reader.ahead(skip + 1), Kind::Sign(":"));
        let is_name = matches!(self.kind(), Kind::Name(name) if !is_word(name));
        if is_name && (named(0, self) || matches!(self.ahead(1), Kind::Sign(".")) && named(2, self)) {
            proves = Some(self.dotted_name("the name of a rule or choice")?);
            self.need(":")?;
        } else if is_name && matches!(self.ahead(1), Kind::Sign("{")) {
            proves = Some(self.name("the name of a rule or choice")?);
        }
        // @spec TESTLIB-030
        let skips = |skip: usize, reader: &Reader| matches!(reader.ahead(skip), Kind::Name(word) if word == "skipped") && matches!(reader.ahead(skip + 1), Kind::Text(_) | Kind::Sign("{" | ":"));
        if proves.is_none() && is_name && (skips(1, self) || matches!(self.ahead(1), Kind::Sign(".")) && skips(3, self)) {
            proves = Some(self.dotted_name("the name of a rule or choice")?);
        }
        let mut skipped = None;
        if skips(0, self) {
            self.step();
            skipped = Some(self.words_here("why this test is skipped, in quotes")?);
            self.eat(":");
        }
        let start = self.here();
        let open = |reader: &Reader| matches!(reader.ahead(1), Kind::Sign("["));
        let claim = if self.is("after") && open(self) {
            self.step();
            let ExprKind::List(actions) = self.primary()?.kind else { unreachable!("a list follows [") };
            let holds = self.after_brackets()?;
            Claim::After { actions, span: start.to(holds.span), holds }
        } else if self.is("typing") && open(self) {
            self.step();
            let lines = self.primary()?;
            self.shows()?;
            Claim::Typing { lines, answers: self.expr()? }
        } else if self.is("asking") && open(self) {
            self.step();
            let ExprKind::List(calls) = self.primary()?.kind else { unreachable!("a list follows [") };
            self.shows()?;
            Claim::Asking { calls, answers: self.expr()? }
        } else if self.is("doing") && !matches!(self.ahead(1), Kind::Sign("==" | "(" | ".")) {
            self.step();
            let steps = self.expr()?;
            self.shows()?;
            Claim::Doing { steps, lines: self.expr()? }
        } else if self.is("{") {
            self.straight = true;
            Claim::Block(self.block()?)
        } else if self.is("for") {
            self.step();
            if !self.is("any") {
                return Err(self.expected("any"));
            }
            self.step();
            let mut names = Vec::new();
            loop {
                let name = self.name("a name")?;
                let kind = if self.eat(":") { Some(self.type_ref()?) } else { None };
                let from = if self.eat("in") { Some(self.expr()?) } else { None };
                if kind.is_none() && from.is_none() {
                    return Err(self.expected(": and a type, or in and a range"));
                }
                names.push(Any { name, kind, from });
                if !self.eat(",") {
                    break;
                }
            }
            self.straight = true;
            Claim::ForAny { names, body: self.block()? }
        } else {
            let value = self.expr()?;
            if self.eat_here("fails") {
                let name = self.dotted_name("the name of an error")?;
                let mut error = Expr { span: name.span, kind: ExprKind::Name(name.text) };
                if self.is("(") && !self.fresh() {
                    error = self.call(error)?;
                }
                Claim::Fails { call: value, error }
            } else if self.eat_here("exits") {
                Claim::Exits { call: value, code: self.exit_code()? }
            } else {
                Claim::Holds(value)
            }
        };
        Ok(Test { proves, skipped, claim })
    }

    pub(super) fn after_brackets(&mut self) -> Read<Expr> {
        if self.fresh() {
            return Err(self.expected("what holds after these actions"));
        }
        self.expr()
    }

    pub(super) fn shows(&mut self) -> Read<()> {
        if !self.is("shows") {
            return Err(self.expected("shows and the answers"));
        }
        self.step();
        Ok(())
    }

    // @spec TEST-004, TEST-030, TEST-050
    pub(super) fn mock(&mut self, start: Span) -> Read<Mock> {
        if !self.tests {
            return Err(Problem::new(start, only_in_tests("a mock")));
        }
        self.step();
        let name = self.name_here("the mock's name")?;
        let of = if self.eat_here("at") {
            let at = self.words_here("the service's address in quotes")?;
            let like = if self.eat_here("like") { Some(self.words_here("the recording's name in quotes")?) } else { None };
            Mocks::Service { at, like }
        } else if self.eat_here("for") {
            let (library, span) = self.which_library()?;
            Mocks::Library { library, span }
        } else {
            return Err(self.expected("at and a service's address, or for and a library"));
        };
        self.need_here("{")?;
        let (mut states, mut actions) = (Vec::new(), Vec::new());
        while self.is("state") {
            states.push(self.state()?);
        }
        while !self.is("}") {
            if !self.is("action") {
                return Err(self.expected(if actions.is_empty() { "state, action or }" } else { "action or }" }));
            }
            let owner = if matches!(self.ahead(2), Kind::Sign(".")) {
                self.step();
                let owner = self.name_here("the name of a library's type")?;
                self.step();
                Some(owner)
            } else {
                None
            };
            let function = if owner.is_some() { self.function_of(Role::Action, false, None, "the function's name")? } else { self.function(false)? };
            // Like a test fn, it lists no errors, and one that turns up ends the test.
            actions.push(MockAction { owner, function: Function { role: Role::Function, test: true, ..function } });
            self.line_end()?;
        }
        self.step();
        Ok(Mock { name, of, states, actions })
    }

    /// `js "nodemailer"`: a library, without what it is for.
    pub(super) fn which_library(&mut self) -> Read<(Library, Span)> {
        let language = self.name_here("a language, such as js")?;
        let words = self.words_here("the library's name in quotes")?;
        let Some(name) = words.plain().filter(|name| !name.is_empty()) else {
            return Err(Problem::new(words.span, "a library's name is plain text"));
        };
        let mut library = Library { language: language.text, name };
        let mut end = words.span;
        if library.language == "python" && self.eat_here("module") {
            let module = self.words_here("the module in quotes")?;
            library.name += &format!("/{}", module.plain().unwrap_or_default());
            end = module.span;
        }
        Ok((library, language.span.to(end)))
    }

    // @spec TEST-004, TEST-052, TEST-060
    pub(super) fn swap(&mut self) -> Read<LineKind> {
        if !self.tests {
            return Err(Problem::new(self.here(), only_in_tests("a swap")));
        }
        self.step();
        let library = matches!(self.ahead(1), Kind::Text(_));
        let what = if library {
            let (library, span) = self.which_library()?;
            Swapped::Library { library, span }
        } else {
            Swapped::Function(self.name_here("the name of a function, or a library")?)
        };
        self.need_here("with")?;
        let with = self.expr()?;
        let why = if library { None } else { Some(self.words_here("the reason in quotes")?) };
        Ok(LineKind::Swap { what, with, why })
    }

    // @spec TEST-004, TEST-013
    pub(super) fn step_of_test(&mut self, straight: bool) -> Read<LineKind> {
        if !self.tests {
            return Err(Problem::new(self.here(), only_in_tests("a step")));
        }
        if !straight {
            return Err(Problem::new(self.here(), "a step stands straight in a test, not inside something else"));
        }
        self.step();
        let words = self.words_here("what happens in the step, in quotes")?;
        Ok(LineKind::Step { words, body: self.block()? })
    }
}
