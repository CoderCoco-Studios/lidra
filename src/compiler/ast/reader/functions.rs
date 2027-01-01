//! Reads the items of a file, and functions with their parameters and types.

use super::*;

impl Reader<'_> {
    /// Whether the next line stands further in than a line of its own would.
    pub(super) fn indented(&self) -> bool {
        let start = self.here().start as usize;
        self.text[..start].ends_with([' ', '\t'])
    }

    pub(super) fn item(&mut self) -> Read<Item> {
        let apart = self.token().breaks > 1;
        let start = self.here();
        let export = if self.is("export") { Some(self.step()) } else { None };
        if self.tests {
            self.item_of_tests(export)?;
        }
        let kind = match self.kind().clone() {
            Kind::Name(word) => match word.as_str() {
                "fn" | "recursive" | "action" | "view" => ItemKind::Function(self.function(false)?),
                "import" if self.brings() => ItemKind::Function(self.brought()?),
                "type" => ItemKind::Type(self.type_def()?),
                "error" => ItemKind::Error(self.error()?),
                "const" => {
                    self.step();
                    let name = self.name_here("the const's name")?;
                    let kind = if self.eat_here(":") { Some(self.type_ref()?) } else { None };
                    self.need_here("=")?;
                    let value = self.expr()?;
                    self.choices("const", &name)?;
                    ItemKind::Const(Const { name, kind, value })
                }
                "test" if matches!(self.ahead(1), Kind::Name(word) if word == "fn") => {
                    if !self.tests {
                        return Err(Problem::new(start, only_in_tests("a test fn")));
                    }
                    self.step();
                    ItemKind::Function(self.function(true)?)
                }
                "mock" if matches!(self.ahead(1), Kind::Name(_)) => ItemKind::Mock(self.mock(start)?),
                "test" => ItemKind::Test(self.test()?),
                // @spec TESTLIB-020
                "speed" if matches!(self.ahead(1), Kind::Text(_)) => {
                    self.step();
                    let words = self.words_here("what is timed, in quotes")?;
                    self.straight = true;
                    ItemKind::Test(Test { proves: None, skipped: None, claim: Claim::Speed { words, body: self.block()? } })
                }
                "var" => return Err(Problem::new(start, "a var lives inside one function. Outside, use const, or a state in an app")),
                "goal" => return Err(Problem::new(start, "a goal stands on a function or type, and the file's own on its first line")),
                "rule" | "choice" => return Err(Problem::new(start, "rules and choices go under the module or app line, or on what they are about")),
                "module" | "app" => return Err(Problem::new(start, "a file has only one module or app")),
                "state" => return Err(Problem::new(start, "state lines come straight after the app line")),
                "import" if export.is_some() => return Err(Problem::new(start, "an import is not exported. Other files import it from where it is declared")),
                "import" => return Err(Problem::new(start, "imports come straight after the module or app line")),
                _ => return Err(self.expected("fn, action, type, error, const or test")),
            },
            _ => return Err(self.expected("fn, action, type, error, const or test")),
        };
        self.line_end()?;
        Ok(Item { span: start.to(self.last()), apart, export, kind })
    }

    /// Checks what starts an item of a tests file.
    // @spec TEST-003, TEST-005
    pub(super) fn item_of_tests(&self, export: Option<Span>) -> Read<()> {
        let Kind::Name(word) = self.kind() else { return Ok(()) };
        let test_fn = word == "test" && matches!(self.ahead(1), Kind::Name(word) if word == "fn");
        if !["fn", "recursive", "type", "error", "const", "test", "mock", "import", "speed"].contains(&word.as_str()) {
            return Err(Problem::new(self.here(), "a tests file holds tests, and what they need: mock, test fn, fn, type, error and const"));
        }
        if matches!(self.ahead(1), Kind::Name(name) if word == "fn" && name == "main") {
            return Err(Problem::new(self.here(), "main belongs in the program's own file"));
        }
        match export {
            Some(export) if !test_fn && word != "test" && word != "speed" && word != "mock" && word != "import" => Err(Problem::new(export, "only a mock or a test fn is exported from a tests file")),
            _ => Ok(()),
        }
    }

    // ---- Functions and types ----

    /// Reads a function, or a `test fn` after its first word.
    // @spec LANG-028, FLOW-044
    pub(super) fn function(&mut self, test: bool) -> Read<Function> {
        let recursive = if self.is("recursive") { Some(self.step()) } else { None };
        let (role, what) = match self.kind() {
            Kind::Name(word) if word == "action" => (Role::Action, "the action's name"),
            Kind::Name(word) if word == "view" => (Role::View, "the view's name"),
            _ => (Role::Function, "the function's name"),
        };
        if role == Role::Function { self.need("fn")? } else { self.step() };
        self.function_of(role, test, recursive, what)
    }

    /// The rest of a function, from its name on.
    pub(super) fn function_of(&mut self, role: Role, test: bool, recursive: Option<Span>, what: &str) -> Read<Function> {
        let (mut on, mut of) = (None, None);
        if self.own && role == Role::Function && matches!(self.kind(), Kind::Name(name) if name.starts_with(|first: char| first.is_ascii_uppercase())) {
            if matches!(self.ahead(1), Kind::Sign("..")) {
                let owner = self.any_name()?.text;
                self.step();
                of = Some((owner, !matches!(self.ahead(1), Kind::Sign("(" | "<"))));
            } else {
                on = Some((self.type_ref()?, false));
                self.need(".")?;
            }
        }
        let name = if self.own { self.any_name()? } else { self.name_here(what)? };
        let generics = self.generics()?;
        let mut params = Vec::new();
        if let (Some((_, bare)), false) = (&mut on, self.is("(")) {
            *bare = true;
        } else if !matches!(of, Some((_, true))) {
            params = self.params()?;
        }
        let result = if self.eat_here("->") { Some(self.type_ref()?) } else { None };
        let (mut fails, mut exits) = (Vec::new(), Vec::new());
        let (mut keeps, mut ends, mut untested) = (Vec::new(), None, None);
        let mut own_reasons = Vec::new();
        let mut clause = false;
        let mut has_reasons = false;
        let word = match role {
            Role::Action => "action",
            Role::View => "view",
            Role::Function => "fn",
        };
        while ["fails", "exits", "goal", "rule", "choice", "keeps", "ends", "untested"].iter().any(|word| self.is(word)) {
            clause |= self.fresh();
            let here = self.here();
            if self.is("goal") || self.is("rule") || self.is("choice") {
                if !keeps.is_empty() || ends.is_some() || untested.is_some() {
                    return Err(Problem::new(here, "goal, rule and choice come before keeps and ends"));
                }
                if !self.fresh() {
                    return Err(Problem::new(here, "a goal, rule or choice starts a line of its own"));
                }
                has_reasons = self.reasons(word, &name, &mut own_reasons)?;
                continue;
            }
            if untested.is_some() {
                return Err(Problem::new(here, "untested comes last"));
            }
            if self.eat("fails") {
                if has_reasons || !keeps.is_empty() || ends.is_some() {
                    return Err(Problem::new(here, if has_reasons { "fails comes before goal, rule and choice" } else { "fails comes before keeps and ends" }));
                }
                if !exits.is_empty() {
                    return Err(Problem::new(here, "fails comes before exits"));
                }
                fails = self.errors()?;
            } else if self.eat("exits") {
                if has_reasons || !keeps.is_empty() || ends.is_some() {
                    let before = if has_reasons { "goal, rule and choice" } else { "keeps and ends" };
                    return Err(Problem::new(here, format!("exits comes before {before}")));
                }
                exits = self.exit_codes()?;
            } else if self.eat("keeps") {
                if ends.is_some() {
                    return Err(Problem::new(here, "keeps comes before ends"));
                }
                keeps = self.dotted_names("the name of a rule or choice")?;
            } else if self.eat("ends") {
                ends = Some(self.words_here("where it stops, in quotes")?);
            } else {
                // @spec COVER-025
                self.step();
                untested = Some(self.words_here("why no test can run it, in quotes")?);
            }
        }
        if self.fresh() && !clause && self.is("{") {
            return Err(Problem::new(self.last().end_only(), "{ goes at the end of this line"));
        }
        if self.own && self.is("native") {
            self.step();
            let words = self.words_here("a C function")?;
            let body = Block { span: words.span, lines: Vec::new() };
            let native = words.plain();
            return Ok(Function { role, test, recursive, on, of, name, generics, params, result, fails, exits, keeps, ends, untested, states: vec![], actions: vec![], body, native, brought: None });
        }
        own_reasons.append(&mut keeps);
        let keeps = own_reasons;
        let around = self.within.replace(name.span);
        let was = std::mem::replace(&mut self.view, role == Role::View);
        let open = self.need("{")?;
        let (mut states, mut actions) = (Vec::new(), Vec::new());
        if role == Role::View {
            while self.is("state") {
                states.push(self.state()?);
            }
            while self.is("action") {
                self.view = false;
                actions.push(self.function(false)?);
                self.view = true;
                self.line_end()?;
            }
        }
        self.straight = test;
        let body = self.block_after(open)?;
        self.view = was;
        self.within = around;
        Ok(Function { role, test, recursive, on, of, name, generics, params, result, fails, exits, keeps, ends, untested, states, actions, body, native: None, brought: None })
    }

    pub(super) fn any_name(&mut self) -> Read<Name> {
        let Kind::Name(name) = self.kind().clone() else { return Err(self.expected("a name")) };
        let span = self.step();
        Ok(Name { text: name, span })
    }

    pub(super) fn generics(&mut self) -> Read<Vec<Generic>> {
        let mut generics = Vec::new();
        if self.eat_here("<") {
            loop {
                let name = self.name("a name for a type")?;
                let mut promises = Vec::new();
                if self.eat(":") {
                    promises.push(self.name("Data, Equal, Ordered or a part")?);
                    while self.eat("+") {
                        promises.push(self.name("Data, Equal, Ordered or a part")?);
                    }
                }
                generics.push(Generic { name, promises });
                if !self.eat(",") {
                    break;
                }
            }
            self.need(">")?;
        }
        Ok(generics)
    }

    pub(super) fn params(&mut self) -> Read<Vec<Param>> {
        self.need_here("(")?;
        let mut params = Vec::new();
        while !self.eat(")") {
            params.push(self.param("a parameter's name or )", "a parameter's name")?);
            if !self.eat(",") && !self.is(")") {
                return Err(self.expected(", or )"));
            }
        }
        Ok(params)
    }

    pub(super) fn param(&mut self, wanted: &str, bare: &str) -> Read<Param> {
        let _ = bare;
        let shared = self.shares();
        let name = self.name(wanted)?;
        self.need(":")?;
        let kind = Some(self.type_ref()?);
        let start = if self.eat("=") { Some(self.expr()?) } else { None };
        Ok(Param { shared, name, kind, start, choices: vec![] })
    }

    /// Reads `shared` where it is right before a name. Anywhere else it is a name itself.
    // @spec PTR-013
    pub(super) fn shares(&mut self) -> bool {
        let shares = self.is("shared") && matches!(self.ahead(1), Kind::Name(name) if !is_word(name));
        if shares {
            self.step();
        }
        shares
    }

    /// The names of errors after `fails`. A name with a small letter after a comma
    /// belongs to what follows.
    pub(super) fn errors(&mut self) -> Read<Vec<Name>> {
        let mut names = vec![self.dotted_name("the name of an error")?];
        while self.is(",") && matches!(self.ahead(1), Kind::Name(name) if name.starts_with(|first: char| first.is_ascii_uppercase())) {
            self.step();
            names.push(self.dotted_name("the name of an error")?);
        }
        Ok(names)
    }

    /// The codes after `exits`, such as `2, 10 to 12`.
    // @spec ACCESS-008
    pub(super) fn exit_codes(&mut self) -> Read<Vec<Exits>> {
        let mut codes = vec![self.exit_code()?];
        while self.eat(",") {
            codes.push(self.exit_code()?);
        }
        Ok(codes)
    }

    pub(super) fn exit_code(&mut self) -> Read<Exits> {
        let start = self.here();
        let first = self.whole_code()?;
        let last = if self.eat_here("to") { self.whole_code()? } else { first };
        Ok(Exits { span: start.to(self.last()), first, last })
    }

    fn whole_code(&mut self) -> Read<i64> {
        let Kind::Number(digits) = self.kind().clone() else { return Err(self.expected("an exit code, such as 2")) };
        if digits.contains(['.', 'e']) {
            return Err(self.expected("an exit code, such as 2"));
        }
        self.step();
        // What is too long to read is too big all the same.
        Ok(digits.parse().unwrap_or(i64::MAX))
    }

    pub(super) fn dotted_names(&mut self, wanted: &str) -> Read<Vec<Name>> {
        let mut names = vec![self.dotted_name(wanted)?];
        while self.eat(",") {
            names.push(self.dotted_name(wanted)?);
        }
        Ok(names)
    }

    /// `name` or `Above.name`
    pub(super) fn dotted_name(&mut self, wanted: &str) -> Read<Name> {
        let mut name = self.name(wanted)?;
        if self.eat_here(".") {
            let more = self.name(wanted)?;
            name = Name { text: format!("{}.{}", name.text, more.text), span: name.span.to(more.span) };
        }
        Ok(name)
    }

    pub(super) fn type_ref(&mut self) -> Read<TypeRef> {
        let start = self.here();
        if self.eat("fn") {
            let mut params = Vec::new();
            self.need_here("(")?;
            while !self.eat(")") {
                let here = self.here();
                let shared = self.shares();
                let named = matches!(self.ahead(1), Kind::Sign(":"));
                let name = if named { Some(self.name("a name")?) } else { None };
                if named {
                    self.need(":")?;
                }
                let of = self.type_ref()?;
                // @spec PTR-012
                params.push((name, if shared { TypeRef { span: here.to(of.span), kind: TypeRefKind::Shared(Box::new(of)) } } else { of }));
                if !self.eat(",") && !self.is(")") {
                    return Err(self.expected(", or )"));
                }
            }
            let result = if self.eat_here("->") { Some(Box::new(self.type_ref()?)) } else { None };
            let fails = if self.eat_here("fails") { self.errors()? } else { Vec::new() };
            return Ok(TypeRef { span: start.to(self.last()), kind: TypeRefKind::Function(FunctionRef { params, result, fails }) });
        }
        let mut name = self.name_here_or("a type")?;
        // @spec ACCESS-001
        if name.text == SYSTEM && self.eat_here(".") {
            name.text = format!("{SYSTEM}.{}", self.name("a kind of access")?.text);
        }
        let mut inside = Vec::new();
        if self.eat_here("<") {
            loop {
                inside.push(self.type_ref()?);
                if !self.eat(",") {
                    break;
                }
            }
            self.need(">")?;
        }
        Ok(TypeRef { span: start.to(self.last()), kind: TypeRefKind::Named { name: name.text, inside } })
    }

    pub(super) fn name_here_or(&mut self, wanted: &str) -> Read<Name> {
        self.name(wanted)
    }
}
