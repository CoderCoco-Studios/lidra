//! Checks a function, `main`, and what a function gives back.

use super::*;

impl<'a> Checker<'a> {
    // @spec LANG-024, LANG-027, ERR-003, ERR-007, APP-013, APP-014
    pub fn function(&mut self, id: FunctionId) {
        let info = &self.world.functions[id];
        let tree = info.tree;
        if tree.native.is_some() {
            return;
        }
        let (mut params, result, fails, view, mock) = (info.params.clone(), info.result.clone(), info.fails.clone(), info.view, info.mock);
        self.file = info.file;
        self.scope = self.scopes.get(&id).cloned().unwrap_or_default();
        let before = self.problems.len();
        let name = &tree.name.text;
        let main = name == "main" && tree.role == Role::Function && self.file > 0;
        self.enter(
            match tree.role {
                Role::Action => PlaceKind::Action,
                Role::View => PlaceKind::View,
                Role::Function if mock.is_some() => PlaceKind::Mock,
                Role::Function if main => PlaceKind::Main,
                Role::Function if tree.test => PlaceKind::Test,
                Role::Function => PlaceKind::Function,
            },
            name,
        );
        self.place.view = if tree.role == Role::View { Some(id) } else { view };
        let mut locals = Vec::new();
        if tree.role == Role::Action {
            let owner = view.and_then(|view| self.world.functions[view].memory.as_ref().map(|memory| memory.state));
            let owner = owner.or(self.world.app.filter(|app| app.file == self.file).map(|app| app.state));
            let Some(state) = owner else {
                self.report(tree.name.span, "an action changes an app's state, and this file has a module, not an app");
                return;
            };
            locals.push(self.hidden_state(state));
            if let (Some(result), None) = (&tree.result, view) {
                self.report(result.span, "an action changes state and gives nothing back");
            }
            for input in view.map_or(vec![], |view| self.world.functions[view].params.clone()) {
                let span = tree.name.span;
                locals.push(self.local(&input.name, span, input.of, LocalKind::Param));
            }
            self.place.about.iter_mut().for_each(|about| about.used = true);
        }
        let kept = mock.map(|mock| {
            let kept = params.remove(0);
            let kept = self.hidden(HIDDEN, kept.of, tree.name.span);
            locals.push(kept);
            (kept, self.hidden_state(self.world.mocks[mock].state))
        });
        if main {
            self.main(id, tree, &params);
        } else if name == "main" && self.file > 0 {
            self.report(tree.name.span, "main is a function, so it starts with fn");
        }
        if let (true, Some(error)) = (tree.test, tree.fails.first()) {
            self.report(error.span, format!("{} lists no errors, since one that turns up ends the test", if mock.is_some() { "an action of a mock" } else { "a test fn" }));
        }
        let spans = tree.on.iter().map(|(on, _)| on.span).chain(tree.params.iter().map(|param| param.name.span)).chain(tree.brought.as_ref().map(|_| tree.name.span));
        for (param, span) in params.iter().zip(spans) {
            locals.push(self.param(&param.name, span, &param.of));
        }
        if let Some(ends) = tree.ends.as_ref().filter(|ends| ends.is_empty()) {
            self.report(ends.span, format!("ends does not say where {name} stops"));
        }
        if let Some(untested) = &tree.untested {
            self.is_untested(tree, untested, mock.is_some());
        }
        self.exits_of(tree, mock.is_some());
        self.doing = Some(id);
        self.place.listed.clone_from(&fails);
        self.place.result = result.clone();
        let body = if let Some(brought) = &tree.brought {
            self.brought_view(tree.name.span, brought, &params, &locals)
        } else if tree.role == Role::View {
            self.view(id, tree)
        } else {
            if tree.body.lines.is_empty() {
                self.report(tree.name.span, format!("{name} does nothing"));
            }
            let (mut body, given) = self.body(&tree.body, Some(&result).filter(|result| **result != Type::Nothing));
            self.result(&mut body, &given, &result, tree);
            self.needless_return(&tree.body);
            body
        };
        let mut body = body;
        if let Some((kept, state)) = kept {
            body.lines.insert(0, self.starts_with(kept, state, tree.name.span));
        }
        for fail in fails.iter().filter(|_| !tree.test) {
            if !self.place.given.contains(fail) && !self.place.unsure {
                let error = self.world.fail_names(&Fails::from([*fail])).join("");
                let span = tree.fails.iter().find(|listed| listed.text == error).map_or(tree.name.span, |listed| listed.span);
                self.report(span, format!("{name} lists {error}, but never gives it back"));
            }
        }
        self.exits_never(tree);
        self.doing = None;
        let calls = self.place.calls.iter().copied().collect();
        let meets = std::mem::take(&mut self.place.meets);
        let mut code = self.leave();
        (code.params, code.body) = (locals, body);
        self.settle_code(&mut code);
        let info = &mut self.world.functions[id];
        (info.code, info.calls, info.meets) = (code, calls, meets);
        if self.file > 0 {
            let reasons = self.kept(&tree.name, &tree.keeps);
            self.because(before, &reasons);
        }
        self.scope = Rc::default();
    }

    /// The name that holds the state, which code cannot write.
    pub fn hidden_state(&mut self, state: TypeId) -> LocalId {
        self.place.locals.push(Local { name: "_".into(), of: Type::Made(state, vec![]), lent: false });
        self.place.about.push(About { span: Span::default(), kind: LocalKind::State, used: true, changed: true, errors: None });
        let id = self.place.locals.len() - 1;
        self.place.state = Some((id, state));
        id
    }

    // @spec LANG-040, STR-011
    // @spec ACCESS-004
    pub(super) fn main(&mut self, id: FunctionId, tree: &'a tree::Function, params: &[ParamInfo]) {
        if let Some(result) = &tree.result {
            self.report(result.span, "main gives nothing back. system.exit(2) ends the program with an exit code");
        }
        // @spec ACCESS-006
        if let Some(error) = tree.fails.first() {
            self.report(error.span, "main is the last function, so it lists no errors and handles each one");
        }
        for (at, (param, tree)) in params.iter().zip(&tree.params).enumerate() {
            let access = matches!(&param.of, Type::Made(id, _) if self.is_access(*id));
            let span = tree.kind.as_ref().map_or(tree.name.span, |kind| kind.span);
            if !access && param.of != Type::Wrong {
                let of = self.a(&param.of);
                let problem = Problem::new(span, format!("main asks for what the program may touch, and {of} is not that"));
                self.problems.push(problem.note(format!("{SYSTEM} has {}", all_access())));
            } else if access && params[..at].iter().any(|earlier| earlier.of == param.of) {
                let of = self.world.name(&param.of);
                self.report(span, format!("main already asks for a {of}"));
            }
        }
        let earlier = self.world.functions[..id].iter().find(|other| other.file > 0 && other.name == "main" && other.tree.role == Role::Function);
        if let Some(earlier) = earlier.map(|earlier| earlier.file).filter(|earlier| *earlier != self.file) {
            let file = &self.world.files.0[earlier].name;
            self.report(tree.name.span, format!("a program has one main, and {file} already holds it"));
        }
    }

    /// Whether a type lets a program reach something outside itself.
    pub fn is_access(&self, id: TypeId) -> bool {
        self.world.is_access(id)
    }

    /// Checks the value of a function's last line against what it gives.
    pub(super) fn result(&mut self, body: &mut Body, given: &Type, wanted: &Type, tree: &'a tree::Function) {
        let name = &tree.name.text;
        let Some(last) = tree.body.lines.last() else { return };
        let given = self.settled(given);
        if *wanted == Type::Nothing {
            if body.lines.last_mut().is_some_and(|last| self.checks(last, &given)) {
                return;
            }
            if given.is_value() && !self.lost(body.lines.last()) {
                let given = self.world.a(&given);
                let but = if tree.role == Role::Action { "an action gives nothing back" } else { "does not say so" };
                self.report(last.span, format!("{name} gives {given}, but {but}"));
            }
            return;
        }
        let Some(Line { kind: LineKind::Value(value), .. }) = body.lines.last_mut().filter(|_| given != Type::Nothing) else {
            if given != Type::Never {
                let wanted = self.a(wanted);
                self.report(last.span, format!("{name} should give {wanted}, but its last line gives nothing"));
            }
            return;
        };
        let taken = std::mem::replace(value, Value::wrong(last.span));
        *value = self.fit(taken, wanted).unwrap_or_else(|taken| {
            let (of, given) = (self.a(wanted), self.a(&taken.of));
            let problem = Problem::new(taken.span, format!("{name} should give {of}, but its last line gives {given}"));
            self.mismatch(problem, wanted, &taken);
            taken
        });
    }

    /// Reports a `return` where its value would be the result anyway.
    // @spec FLOW-041
    pub fn needless_return(&mut self, block: &'a tree::Block) {
        if let Some(tree::Line { kind: tree::LineKind::Expr(last), .. }) = block.lines.last() {
            self.needless_in(last);
        }
    }

    pub(super) fn needless_in(&mut self, last: &'a tree::Expr) {
        match &last.kind {
            ExprKind::Return(_) => self.report(last.span, "return is for leaving early, and this is the result anyway"),
            ExprKind::If { then, other: Some(other), .. } => {
                self.needless_return(then);
                self.needless_return(other);
            }
            ExprKind::Match { branches, .. } => branches.iter().for_each(|branch| self.needless_return(&branch.body)),
            ExprKind::With { body, .. } => self.needless_return(body),
            ExprKind::Try(inner) | ExprKind::Parens(inner) => self.needless_in(inner),
            _ => {}
        }
    }
}
