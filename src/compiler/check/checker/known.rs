//! Data, states, and the values that are known before a program starts.

use super::*;

impl<'a> Checker<'a> {
    /// Checks that what must be data is, and that keys can be compared.
    // @spec DATA-025, DATA-051
    pub(super) fn data(&mut self) {
        for (span, id, of) in std::mem::take(&mut self.key_types) {
            if let Some(why) = self.world.broken(&of, Promise::Equal) {
                let what = if id == self.world.known.map { "a Map's key" } else { "a Set's item" };
                self.report(span, format!("{what} needs ==, and {why}"));
            }
        }
        for id in 0..self.world.errors.len() {
            let info = &self.world.errors[id];
            let (fields, span) = (info.fields.clone(), info.span);
            fields.iter().for_each(|field| self.only_data(span, "an error", &field.of));
        }
        for info in 0..self.world.types.len() {
            let info = &self.world.types[info];
            let (name, span, kind) = (info.name.clone(), info.span, info.kind.clone());
            let fields = match kind {
                TypeKind::Record(fields) => fields,
                TypeKind::Cases(cases) => cases.into_iter().flat_map(|case| case.fields).collect(),
                _ => vec![],
            };
            let open: Vec<&Field> = fields.iter().filter(|field| self.world.closing(&field.of).is_some()).collect();
            for field in open {
                self.report(span, format!("{name}'s {} must be closed, and only a with can hold that", field.name));
            }
        }
        for id in 0..self.world.functions.len() {
            let info = &self.world.functions[id];
            let tree = info.tree;
            if tree.role == Role::Action {
                for (param, tree) in info.params.clone().iter().zip(&tree.params) {
                    self.only_data(tree.name.span, "an action", &param.of);
                }
            }
        }
    }

    pub fn only_data(&mut self, span: Span, what: &str, of: &Type) {
        if let Some(why) = self.world.broken(of, Promise::Data) {
            self.report(span, format!("{what} holds only data, and {why}"));
        }
    }

    // @spec APP-002, APP-005
    pub(super) fn states(&mut self) {
        let Some(app) = self.world.app else { return };
        let Some(module) = &self.world.trees[app.file].module else { return };
        self.file = app.file;
        if module.states.is_empty() {
            self.report(module.span, "an app remembers something, so it needs a state. Without one, use module");
        }
        let fields = self.world.fields(app.state, &[]).unwrap_or_default();
        let mut start = Vec::new();
        for (at, (state, field)) in module.states.iter().zip(&fields).enumerate() {
            self.case_of("a state", &state.name, false);
            if module.states[..at].iter().any(|earlier| earlier.name.text == state.name.text) {
                self.report(state.name.span, format!("there is already a state called {}", state.name.text));
            }
            self.only_data(state.name.span, "a state", &field.of);
            start.push(self.start_value(&state.name, &state.start, &field.of, vec![]));
        }
        self.world.start = start;
    }

    /// The values that parameters have when none are given.
    // @spec EXPR-075, EXPR-076
    pub(super) fn starts(&mut self) {
        for id in 0..self.world.functions.len() {
            let tree = self.world.functions[id].tree;
            (0..tree.params.len()).for_each(|at| self.param_start(id, at));
        }
    }

    /// Works out what a parameter is when it is not given, if that has not been done.
    /// A value known while building may call the function before its turn comes.
    pub fn param_start(&mut self, id: FunctionId, at: usize) {
        let info = &self.world.functions[id];
        let (tree, file) = (info.tree, info.file);
        let place = at + usize::from(tree.on.is_some());
        let param = &info.params[place];
        let (Some(start), None) = (&tree.params[at].start, &param.start) else { return };
        let of = param.of.clone();
        self.world.functions[id].params[place].start = Some(Value::wrong(start.span));
        let around = (self.file, std::mem::take(&mut self.scope), std::mem::take(&mut self.unsettled), std::mem::take(&mut self.asked));
        let outside = std::mem::take(&mut self.place);
        self.file = file;
        self.scope = self.scopes.get(&id).cloned().unwrap_or_default();
        let others = tree.params.iter().map(|other| other.name.text.clone()).collect();
        let value = self.start_value(&tree.params[at].name, start, &of, others);
        self.world.functions[id].params[place].start = Some(value);
        self.place = outside;
        (self.file, self.scope, self.unsettled, self.asked) = around;
    }

    /// Whether this code is in a view or in one of its actions.
    pub fn in_a_view(&self) -> bool {
        let mut place = Some(&self.place);
        while let Some(here) = place {
            if here.view.is_some() {
                return true;
            }
            place = here.outer.as_deref();
        }
        false
    }

    /// A value known before the program starts. The other names cannot be used in it.
    // @spec APP-002
    pub fn start_value(&mut self, name: &Name, start: &'a tree::Expr, of: &Type, others: Vec<String>) -> Value {
        self.enter(PlaceKind::Start, &name.text);
        self.place.defining = others;
        let value = self.expr(start, Some(of));
        let mut value = self.fit(value, of).unwrap_or_else(|value| {
            let (wanted, given) = (self.a(of), self.a(&value.of));
            let problem = Problem::new(start.span, format!("{} should start as {wanted}, but this gives {given}", name.text));
            self.mismatch(problem, of, &value);
            value
        });
        self.line_done();
        self.settle_value(&mut value);
        self.leave();
        value
    }

    /// Works out the type and code of a const, if that has not been done.
    // @spec LANG-054, STR-031, DATA-051
    pub fn constant(&mut self, id: ConstId) -> Type {
        let info = &mut self.world.consts[id];
        let (tree, file) = (info.tree, info.file);
        match info.state {
            ConstState::Done => return info.of.clone(),
            ConstState::Checking => {
                info.state = ConstState::Done;
                let message = format!("{} is worked out from itself, so it could never be known", info.name);
                self.report(tree.name.span, message);
                return Type::Wrong;
            }
            ConstState::Waiting => info.state = ConstState::Checking,
        }
        // Another place may be in the middle of using this.
        let place = std::mem::take(&mut self.place);
        let around = (self.file, std::mem::take(&mut self.scope), std::mem::take(&mut self.unsettled), std::mem::take(&mut self.asked));
        self.file = file;
        let wanted = tree.kind.as_ref().map(|kind| self.type_of(kind));
        self.enter(PlaceKind::Const, &tree.name.text);
        let value = self.named_value(&tree.name, wanted.as_ref(), &tree.value);
        self.line_done();
        let of = self.settled(&wanted.unwrap_or_else(|| value.of.clone()));
        let calls = self.place.calls.iter().copied().collect();
        let mut code = self.leave();
        code.body.lines.push(Line { span: value.span, kind: LineKind::Value(value) });
        self.settle_code(&mut code);
        if file > 0 {
            self.only_data(tree.name.span, "a const outside a function", &of);
        }
        self.place = place;
        (self.file, self.scope, self.unsettled, self.asked) = around;
        let info = &mut self.world.consts[id];
        (info.of, info.code, info.calls, info.state) = (of.clone(), code, calls, ConstState::Done);
        of
    }

    // @spec LANG-030
    pub(super) fn error_words(&mut self) {
        for id in 0..self.world.errors.len() {
            let info = &self.world.errors[id];
            let (name, words, fields) = (info.name.clone(), info.words, info.fields.clone());
            self.file = info.file;
            // The words of a type's rule are its reason, which is checked with it.
            if words.is_empty() && !name.contains('.') {
                self.report(words.span, format!("error {name} does not say what went wrong"));
            }
            self.enter(PlaceKind::Words, &name);
            let params = self.given_names(&fields, words.span);
            let value = self.text(words);
            self.line_done();
            let mut code = self.leave();
            code.params = params;
            code.body.lines.push(Line { span: value.span, kind: LineKind::Value(value) });
            self.settle_code(&mut code);
            self.world.errors[id].code = code;
        }
    }

    // @spec TYPE-025, DATA-007
    pub(super) fn type_rules(&mut self) {
        for id in 0..self.world.types.len() {
            for at in 0..self.world.types[id].rules.len() {
                let info = &self.world.types[id];
                if info.rules[at].from.is_some() {
                    continue;
                }
                let tree = info.rules[at].tree;
                let fields = match &info.kind {
                    TypeKind::Record(fields) => fields.clone(),
                    TypeKind::Named(base) => vec![Field { name: "value".into(), of: base.clone() }],
                    _ => vec![],
                };
                self.file = info.file;
                self.scope = Rc::new(info.generics.iter().map(|id| (self.world.generics[*id].name.clone(), *id)).collect());
                self.enter(PlaceKind::Rule, &tree.name.text);
                self.place.result = Type::Bool;
                let params = self.given_names(&fields, tree.name.span);
                let (body, of) = self.body(&tree.body, Some(&Type::Bool));
                if !self.unify(&of, &Type::Bool) {
                    let given = self.a(&of);
                    self.report(tree.body.span, format!("a rule holds or not, so it gives a Bool, but this gives {given}"));
                }
                let mut code = self.leave();
                (code.params, code.body) = (params, body);
                self.settle_code(&mut code);
                self.world.types[id].rules[at].code = code;
            }
        }
        self.scope = Rc::default();
    }

    /// Names that the code of an error or rule may use, or not.
    pub(super) fn given_names(&mut self, fields: &[Field], span: Span) -> Vec<LocalId> {
        let names = fields.iter().map(|field| self.local(&field.name, span, field.of.clone(), LocalKind::Param)).collect();
        self.place.about.iter_mut().for_each(|about| about.used = true);
        names
    }
}
