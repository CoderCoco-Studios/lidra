//! Reads the top of a file: its first line, reasons, layers, state and imports.

use super::*;

impl Reader<'_> {
    // @spec LANG-001, LANG-002, APP-001, APP-020, STR-003
    pub(super) fn whole(&mut self, tree: &mut File) -> Read<()> {
        if self.tests {
            return self.whole_tests(tree);
        }
        if !self.is("module") && !self.is("app") {
            return Err(self.no_first_line());
        }
        tree.module = Some(self.module()?);
        tree.reasons.append(&mut self.reasons);
        while self.is("import") && !self.brings() {
            let import = self.import()?;
            tree.imports.push(import);
        }
        while *self.kind() != Kind::End {
            let item = self.item()?;
            tree.items.push(item);
            tree.reasons.append(&mut self.reasons);
        }
        Ok(())
    }

    /// Reads a tests file. Which name it should start with is for the caller to say.
    // @spec TEST-002, TEST-005
    pub(super) fn whole_tests(&mut self, tree: &mut File) -> Read<()> {
        if !self.is("tests") || !matches!(self.ahead(1), Kind::Name(word) if word == "for") || !matches!(self.ahead(2), Kind::Name(_)) {
            return Ok(());
        }
        self.step();
        self.step();
        tree.tests_of = Some(self.any_name()?);
        self.line_end()?;
        while self.is("import") {
            let import = self.import()?;
            if let From::Library { language, .. } | From::Package { language, .. } | From::Packed(Words { span: language, .. }) = &import.from {
                return Err(Problem::new(*language, "a tests file imports from Lidra files only. What its program imports is there already"));
            }
            tree.imports.push(import);
        }
        while *self.kind() != Kind::End {
            let item = self.item()?;
            tree.items.push(item);
            tree.reasons.append(&mut self.reasons);
        }
        Ok(())
    }

    /// Whether an `import view` stands here, which declares a view.
    pub(super) fn brings(&self) -> bool {
        self.is("import") && matches!(self.ahead(1), Kind::Name(word) if word == "view")
    }

    /// Reads a view that a file in JavaScript draws.
    // @spec BRING-001, BRING-010
    pub(super) fn brought(&mut self) -> Read<Function> {
        let start = self.need("import")?;
        self.need_here("view")?;
        let name = self.name_here("the view's name")?;
        let params = self.params()?;
        self.need_here("from")?;
        self.need_here("file")?;
        let file = self.words_here("the file's name in quotes")?;
        self.no_goal_named()?;
        let span = start.to(file.span);
        self.line_end()?;
        let mut devices = Vec::new();
        while self.is("device") && self.indented() {
            devices.push(self.device()?);
            self.line_end()?;
        }
        let body = Block { span: name.span, lines: vec![] };
        let brought = Some(Brought { span, file, devices, made: None });
        Ok(Function { role: Role::View, test: false, recursive: None, on: None, of: None, name, generics: vec![], params, result: None, fails: vec![], exits: vec![], keeps: vec![], ends: None, untested: None, states: vec![], actions: vec![], body, native: None, brought })
    }

    pub(super) fn device(&mut self) -> Read<Device> {
        self.need("device")?;
        let name = self.words_here("the device's name in quotes, such as \"camera\"")?;
        Ok(Device { name, why: self.words_here("the reason in quotes")? })
    }

    pub(super) fn line_end(&self) -> Read<()> {
        if self.fresh() { Ok(()) } else { Err(self.expected("a line break")) }
    }

    /// What to say of a file that does not start as one should. One that starts with a
    /// goal has its words, so the line to write is shown.
    // @spec LANG-002
    pub(super) fn no_first_line(&mut self) -> Problem {
        let start = self.here();
        let line = if self.eat("goal") { self.line_for_goal().ok().flatten() } else { None };
        let why = match &line {
            Some(_) => "a file starts with its module or app line, which holds its goal",
            None => "a file starts with its module or app line",
        };
        let problem = Problem::new(start, why);
        problem.note(line.unwrap_or_else(|| "try: module Shop \"What this file is for.\"".into()))
    }

    /// The first line that says what a goal with a name does, followed by a `module` or
    /// `app` line for it.
    fn line_for_goal(&mut self) -> Read<Option<String>> {
        let goal = self.name_here("the goal's name")?;
        let above = if self.eat_here("in") { Some(self.name_here("the name of a module")?) } else { None };
        let Some(why) = self.words_here("the goal in quotes")?.plain() else { return Ok(None) };
        while self.is("rule") || self.is("choice") {
            self.promise()?;
        }
        let mut word = "module";
        let mut name = goal;
        let mut on = String::new();
        if self.is("module") || self.is("app") {
            word = if self.is("app") { "app" } else { word };
            self.step();
            name = self.name_here("its name")?;
            if self.eat_here("for") {
                self.name_here("the name of a goal")?;
            }
            if word == "app" && self.eat_here("on") {
                let mut layers = vec![self.layer()?.text];
                while self.eat_here(",") {
                    layers.push(self.layer()?.text);
                }
                on = format!(" on {}", layers.join(", "));
            }
        }
        let above = above.map_or(String::new(), |above| format!(" in {}", above.text));
        Ok(Some(format!("try: {word} {}{above}{on} \"{}\"", name.text, why.replace('"', "\\\""))))
    }

    /// Says that an import takes no goal, where one follows it.
    // @spec IMP-049
    pub(super) fn no_goal_named(&self) -> Read<()> {
        if self.fresh() || !self.is("for") {
            return Ok(());
        }
        Err(Problem::new(self.here(), "an import names no goal. It serves the goal of its file"))
    }

    pub(super) fn name_here(&mut self, wanted: &str) -> Read<Name> {
        if self.fresh() { Err(self.expected(wanted)) } else { self.name(wanted) }
    }

    pub(super) fn words_here(&mut self, wanted: &str) -> Read<Words> {
        if self.fresh() { Err(self.expected(wanted)) } else { self.words(wanted) }
    }

    pub(super) fn promise(&mut self) -> Read<Promise> {
        let kind = if self.is("rule") { "rule" } else { "choice" };
        self.step();
        let name = self.name_here(&format!("the {kind}'s name"))?;
        let why = self.words_here(&format!("the {kind}'s reason in quotes"))?;
        self.line_end()?;
        Ok(Promise { kind, name, why })
    }

    /// Reads the reasons on a function or a type, each on a line of its own. What stands
    /// on it is kept by it.
    // @spec STR-080, STR-082, STR-088
    pub(super) fn reasons(&mut self, word: &'static str, name: &Name, keeps: &mut Vec<Name>) -> Read<bool> {
        let mut goal = None;
        let mut promises: Vec<Promise> = Vec::new();
        while self.fresh() && ["goal", "rule", "choice"].iter().any(|word| self.is(word)) {
            let start = self.here();
            if self.tests {
                return Err(Problem::new(start, "a tests file has no reasons of its own. They go in the program's file"));
            }
            if !self.is("goal") {
                promises.push(self.promise()?);
                continue;
            }
            if goal.is_some() {
                return Err(Problem::new(start, format!("{} has a goal already", name.text)));
            }
            if !promises.is_empty() {
                return Err(Problem::new(start, "goal comes before rule and choice"));
            }
            self.step();
            if matches!(self.kind(), Kind::Name(_)) {
                return Err(Problem::new(self.here(), format!("a goal on a {} has only its reason, and no name", if word == "fn" { "function" } else { word })));
            }
            goal = Some(self.words_here("the goal's reason in quotes")?);
            self.line_end()?;
        }
        if goal.is_none() && promises.is_empty() {
            return Ok(false);
        }
        keeps.extend(promises.iter().map(|promise| promise.name.clone()));
        self.reasons.push(Reasons { word, name: name.clone(), within: self.within, goal, promises });
        Ok(true)
    }

    /// Reads the choices on a value.
    // @spec STR-081, STR-088
    pub(super) fn choices(&mut self, word: &'static str, name: &Name) -> Read<()> {
        if !self.fresh() {
            return Ok(());
        }
        if self.is("goal") {
            return Err(Problem::new(self.here(), format!("a {word} takes only a choice. Its name says what it is for")));
        }
        if self.is("rule") {
            return Err(Problem::new(self.here(), format!("a {word} takes only a choice. A rule about a value goes in its type, which checks it wherever it is used")));
        }
        let mut promises = Vec::new();
        while self.fresh() && self.is("choice") {
            if self.tests {
                return Err(Problem::new(self.here(), "a tests file has no reasons of its own. They go in the program's file"));
            }
            promises.push(self.promise()?);
        }
        if !promises.is_empty() {
            self.reasons.push(Reasons { word, name: name.clone(), within: self.within, goal: None, promises });
        }
        Ok(())
    }

    /// The name of a layer, of which one is two words.
    // @spec NATIVE-040
    pub(super) fn layer(&mut self) -> Read<Name> {
        let mut name = self.name_here("the name of a layer")?;
        if name.text == "native" && !self.fresh() && self.is("window") {
            let window = self.name_here("window")?;
            name = Name { text: "native window".into(), span: name.span.to(window.span), ..name };
        }
        Ok(name)
    }

    /// Reads the `module` or `app` line, and the rules, choices and states under it.
    // @spec LANG-010, TERM-001
    pub(super) fn module(&mut self) -> Read<Module> {
        let app = self.is("app");
        let word = if app { "app" } else { "module" };
        let start = self.step();
        let name = self.name_here(if app { "the app's name" } else { "the module's name" })?;
        let above = if self.eat_here("in") { Some(self.name_here("the name of a module")?) } else { None };
        let mut layers = Vec::new();
        if app && self.eat_here("on") {
            layers.push(self.layer()?);
            while self.eat_here(",") {
                layers.push(self.layer()?);
            }
        }
        if !app && !self.fresh() && self.is("on") {
            return Err(Problem::new(self.here(), "a module has no screen, so only an app says on and its layers"));
        }
        let span = start.to(self.last());
        let has_words = !self.fresh() && matches!(self.kind(), Kind::Text(_));
        if !has_words && above.is_none() {
            let problem = Problem::new(span, format!("{} says neither what it is for nor which module it is in", name.text));
            return Err(problem.note(format!("try: {word} {} \"What it is for.\"", name.text)));
        }
        let why = if has_words { Some(self.words_here("its goal in quotes")?) } else { None };
        if app && !self.fresh() && self.is("on") {
            return Err(Problem::new(self.here(), "on and its layers come before the goal"));
        }
        self.line_end()?;
        let mut promises = Vec::new();
        while self.is("rule") || self.is("choice") {
            promises.push(self.promise()?);
        }
        let mut states = Vec::new();
        while app && self.is("state") {
            states.push(self.state()?);
        }
        Ok(Module { span, app, name, above, why, promises, layers, states })
    }

    pub(super) fn state(&mut self) -> Read<State> {
        self.need("state")?;
        let name = self.name_here("the state's name")?;
        self.need_here(":")?;
        let kind = self.type_ref()?;
        self.need_here("=")?;
        let value = self.expr()?;
        self.line_end()?;
        self.choices("state", &name)?;
        Ok(State { name, kind, start: value })
    }

    pub(super) fn import(&mut self) -> Read<Import> {
        let start = self.need("import")?;
        let mut names = Vec::new();
        loop {
            let name = self.name("the name of what to import")?;
            let other = if self.eat("as") { Some(self.name("its name in this file")?) } else { None };
            names.push((name, other));
            if !self.eat(",") {
                break;
            }
        }
        if !self.is("from") {
            return Err(self.expected("from"));
        }
        self.step();
        let source = self.name("the name of a module")?;
        let from = if source.text == "tests" {
            if !self.tests {
                return Err(Problem::new(source.span, "only a tests file imports from tests"));
            }
            From::Tests(self.name_here("the name of a module or app")?)
        } else if source.text == "file" {
            From::Packed(self.words_here("the file's name in quotes")?)
        } else if source.text.starts_with(|first: char| first.is_ascii_uppercase()) {
            From::Module(source)
        } else {
            self.library(source)?
        };
        self.line_end()?;
        Ok(Import { span: start.to(self.last()), names, from })
    }

    /// The rest of an import from a library in another language.
    // @spec IMP-009, JS-022, LIB-006
    pub(super) fn library(&mut self, language: Name) -> Read<From> {
        let words = self.words_here("the library's name in quotes")?;
        let mut named = words.span;
        let Some(mut name) = words.plain().filter(|name| !name.is_empty()) else {
            return Err(Problem::new(named, "a library's name is plain text"));
        };
        // @spec PUB-011
        let lidra = language.text == crate::shared::names::LIDRA;
        let mut module = None;
        if lidra && self.eat_here("module") {
            let words = self.words_here("the module in quotes")?;
            named = named.to(words.span);
            module = Some(words.plain().unwrap_or_default());
        }
        // @spec PY-003
        if language.text == "python" && self.eat_here("module") {
            let module = self.words_here("the module in quotes")?;
            named = named.to(module.span);
            name = format!("{name}/{}", module.plain().unwrap_or_default());
        }
        self.no_goal_named()?;
        self.line_end()?;
        let mut says = Vec::new();
        while ["access", "unsafe", "device", "together", "error", "rule", "test"].iter().any(|word| self.is(word)) && self.indented() {
            let start = self.here();
            if lidra && ["together", "error"].iter().any(|word| self.is(word)) {
                return Err(Problem::new(start, "a Lidra package is called like the program's own code, so its import takes only access, unsafe, device, rule and test real"));
            }
            if !lidra && self.is("device") {
                return Err(Problem::new(start, "only a view uses a device, so device goes under an import view, or under the import of a Lidra package that brings one"));
            }
            let kind = if self.is("rule") {
                SaysKind::Rule(self.promise()?)
            } else if self.eat("access") {
                self.access()?
            } else if self.eat("unsafe") {
                SaysKind::Unsafe(self.words_here("the reason in quotes")?)
            } else if self.is("device") {
                SaysKind::Device(self.device()?)
            } else if self.is("test") {
                self.step();
                self.need_here("real")?;
                SaysKind::TestReal(self.words_here("the reason in quotes")?)
            } else if self.eat("together") {
                SaysKind::Together
            } else {
                self.step();
                let theirs = match self.kind().clone() {
                    Kind::Text(_) if !self.fresh() => self.words("the library's error")?.plain().unwrap_or_default(),
                    _ => self.name_here("the library's name for the error")?.text,
                };
                self.need_here("as")?;
                SaysKind::Error { theirs, ours: self.name_here("the name of an error")? }
            };
            self.line_end()?;
            says.push(Says { span: start.to(self.last()), kind });
        }
        if lidra {
            return Ok(From::Package { name: name.to_ascii_lowercase(), module, language: language.span, named, says, file: None });
        }
        Ok(From::Library { library: Library { language: language.text, name }, language: language.span, named, says })
    }

    pub(super) fn access(&mut self) -> Read<SaysKind> {
        let mut kinds = Vec::new();
        loop {
            let kind = self.name_here("Files, Programs, Network, Browser, none or everything")?;
            match kind.text.as_str() {
                "none" if kinds.is_empty() => return Ok(SaysKind::AccessNone),
                "everything" if kinds.is_empty() => {
                    if self.fresh() || !matches!(self.kind(), Kind::Text(_)) {
                        return Err(Problem::new(kind.span, "access everything needs a reason in quotes"));
                    }
                    return Ok(SaysKind::AccessEverything(self.words("the reason in quotes")?));
                }
                "Files" | "Programs" | "Network" | "Browser" => kinds.push(kind),
                other => return Err(Problem::new(kind.span, format!("a library can be given Files, Programs, Network, Browser, none or everything, not {other}"))),
            }
            if !self.eat_here(",") {
                return Ok(SaysKind::Access(kinds));
            }
        }
    }
}
