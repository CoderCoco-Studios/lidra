//! The functions that a program has besides its own: constants, rules, JSON, the state and actions.

use super::*;

impl<'w> Maker<'w> {
    pub fn function(&mut self, id: FunctionId, of: &[Type]) -> String {
        let info = &self.shapes.world.functions[id];
        let owner = info.tree.on.as_ref().map_or(String::new(), |(on, _)| match &on.kind {
            crate::compiler::ast::tree::TypeRefKind::Named { name, .. } => format!("{name}_"),
            _ => String::new(),
        });
        let owner = info.tree.of.as_ref().map_or(owner, |(of, _)| format!("{of}__"));
        let owner = match info.mock {
            Some(mock) => format!("{}__{}", self.shapes.world.mocks[mock].tree.name.text, self.shapes.world.mocks[mock].owner_of(id)),
            None => owner,
        };
        let owner = info.view.map_or(owner, |view| format!("{}__", self.shapes.world.functions[view].name));
        let mut name = format!("f_{}_{owner}{}", self.shapes.module(info.file), info.name);
        if !of.is_empty() {
            self.shapes.names(of);
            // What it does may differ between types that look the same to the machine.
            name = of.iter().fold(name, |name, of| format!("{name}_{}", self.shapes.apart(of)));
        } else if info.tree.on.is_some() {
            // Another of the same name may be for other items.
            name = format!("{name}_{}", self.shapes.name(&info.params[0].of));
        }
        self.ask(&name, Job::Function(name.clone(), id, of.to_vec()));
        name
    }

    /// Asks for every function of Lidra's own library that is the same in each program.
    // @spec LLVM-020
    pub fn library_functions(&mut self) -> Vec<String> {
        let world = self.shapes.world;
        let is_same = |info: &FunctionInfo| info.file == 0 && info.tree.native.is_none() && info.generics.is_empty() && info.mock.is_none() && info.view.is_none();
        (0..world.functions.len()).filter(|id| is_same(&world.functions[*id])).map(|id| self.function(id, &[])).collect()
    }

    pub fn constant_name(&self, id: ConstId) -> String {
        let info = &self.shapes.world.consts[id];
        format!("c_{}_{}", self.shapes.module(info.file), info.name)
    }

    pub fn constant(&mut self, id: ConstId) -> String {
        let name = self.constant_name(id);
        self.ask(&name, Job::Const(name.clone(), id));
        name
    }

    pub(super) fn rule(&mut self, id: TypeId, at: usize, of: &[Type]) -> String {
        let name = self.shapes.rule(id, at, of);
        let (home, rule, ..) = self.shapes.world.rule_of(id, at);
        let of = if home == id { of.to_vec() } else { vec![] };
        self.ask(&name, Job::Rule(name.clone(), home, rule, of));
        name
    }

    /// The function that makes up values of a type, whose rules they must keep.
    pub(super) fn any(&mut self, of: &Type) -> String {
        self.rules_in(of);
        self.shapes.any_name(of)
    }

    /// The function that writes a type as JSON, or reads it.
    pub(super) fn json(&mut self, what: Json, of: &Type) -> String {
        for of in self.rules_in(of) {
            let world = self.shapes.world;
            if let Type::Made(id, _) = &of {
                world.types[*id].rules.iter().for_each(|rule| {
                    self.error(rule.error);
                });
                if world.is_app(*id) {
                    self.start();
                }
            }
            for id in world.said(&of).iter().flat_map(|said| [said.say, said.scan]) {
                let name = self.function(id, &[]);
                self.shapes.said_names.insert(id, name);
            }
        }
        self.shapes.json_name(what, of)
    }

    /// A function that writes a value for the note of an app that is set aside, or reads
    /// it back. It gives nothing for a type that is not data.
    // @spec PHONE-030, PHONE-031
    pub(super) fn noted(&mut self, of: &Type, writes: bool) -> String {
        let whole = self.shapes.name(of);
        let name = format!("note_{}_{whole}", if writes { "words" } else { "value" });
        if self.shapes.items.contains_key(&name) {
            return name;
        }
        let is_data = self.shapes.world.json_trouble(of, Promise::Data).is_none();
        let own = self.shapes.of(of);
        let (gives, takes) = if writes { (Type::Text, own) } else { (of.clone(), native("text")) };
        let gives = self.shapes.world.option(gives);
        let gives = self.shapes.of(&gives);
        let given = match (is_data, writes) {
            (false, _) => Code::Empty(gives.clone()),
            (true, true) => made(gives.clone(), vec![true.into(), call!(self.json(Json::Note, of), "it")]),
            (true, false) => call!(self.json(Json::NoteBack, of), "it"),
        };
        self.shapes.items.insert(name.clone(), Item::Function(Function::new(Some(gives), vec![(takes, "it".into())], vec![give(given)])));
        name
    }

    /// Asks for every rule that a value of a type must keep, and gives each type in it.
    pub(super) fn rules_in(&mut self, of: &Type) -> HashSet<Type> {
        let world = self.shapes.world;
        let mut seen = HashSet::new();
        let mut waiting = vec![of.clone()];
        while let Some(of) = waiting.pop() {
            let Type::Made(id, inside) = &of else { continue };
            if !seen.insert(of.clone()) {
                continue;
            }
            (0..world.types[*id].rules.len()).for_each(|at| {
                self.rule(*id, at, inside);
            });
            waiting.extend(inside.iter().cloned());
            match &world.types[*id].kind {
                TypeKind::Named(base) => waiting.push(base.clone()),
                TypeKind::Record(fields) => waiting.extend(world.fill_fields(*id, inside, fields).into_iter().map(|field| field.of)),
                TypeKind::Cases(cases) => waiting.extend((0..cases.len()).flat_map(|case| world.case_fields(*id, inside, case)).map(|field| field.of)),
                TypeKind::Native => {}
            }
        }
        seen
    }

    pub fn error(&mut self, id: ErrorId) -> String {
        let name = self.shapes.error(id);
        self.ask(&name, Job::Words(name.clone(), id));
        name
    }

    /// The start of the state, as a function that makes it.
    pub fn start(&mut self) -> String {
        let world = self.shapes.world;
        let Some(app) = world.app else { return String::new() };
        let name = self.shapes.start_name();
        if self.asked.insert(name.clone()) {
            let of = Type::Made(app.state, vec![]);
            let value = Value::new(Kind::Record { fields: world.start.clone(), rules: Rules::None }, of.clone(), Span::default());
            let code = Written { params: vec![], locals: vec![], body: Body { lines: vec![Lined { span: Span::default(), kind: LineKind::Value(value) }] } };
            let owner = Owner { file: app.file, purpose: self.purposes[app.file].clone(), counted: None };
            self.plain_function(&name, "state", &code, &Fill::default(), &of, owner);
        }
        name
    }

    /// The function that does what an action asks, on the state.
    pub(super) fn act(&mut self) -> String {
        let world = self.shapes.world;
        let Some(app) = world.app else { return String::new() };
        let [state, action] = [app.state, app.action].map(|id| Type::Made(id, vec![]));
        let (now, what) = (self.shapes.of(&state), self.shapes.of(&action));
        let name = format!("act_{}", self.shapes.names(&[state, action.clone()]));
        if !self.asked.insert(name.clone()) {
            return name;
        }
        let plain = self.shapes.is_plain(&action);
        let mut arms = Vec::new();
        let actions = world.functions.iter().enumerate().filter(|(_, info)| info.file == app.file && info.tree.role == Role::Action && info.view.is_none());
        for (at, (id, info)) in actions.enumerate() {
            let function = self.function(id, &[]);
            let own = self.shapes.case(&action, at);
            let mut arm = Vec::new();
            let mut given = vec![code::name("now")];
            for (field, param) in info.params.iter().enumerate() {
                let of = self.shapes.name(&param.of);
                let taken = code::name("what").cast(whole(&own)).through(format!("f{field}"));
                arm.extend([let_(format!("f{field}"), code::of(&of), taken), Line::Do(call!(format!("keep_{of}"), format!("f{field}")))]);
                given.push(format!("f{field}").into());
            }
            if !plain {
                arm.push(Line::Do(call!(format!("drop_{}", self.shapes.name(&action)), "what")));
            }
            arm.push(give(Code::Call(function, given)));
            arms.push((at, arm));
        }
        let body = vec![Line::Switch { on: code::name("what").tag(plain), arms, other: None }, give("now")];
        self.shapes.items.insert(name.clone(), Item::Function(Function::new(Some(now.clone()), vec![(now, "now".into()), (what, "what".into())], body)));
        name
    }

    /// The function that gives the place of the view that an action belongs to.
    // @spec VIEW-109
    pub(super) fn action_place(&mut self) {
        let world = self.shapes.world;
        if !self.asked.insert("action_place".into()) {
            return;
        }
        let action = Type::Made(world.known.action, vec![]);
        let what = self.shapes.of(&action);
        let option = self.shapes.of(&world.option(Type::Text));
        let mut body = Vec::new();
        for (case, id) in world.actions.iter().enumerate() {
            if world.functions[*id].view.is_some() {
                let own = whole(self.shapes.case(&action, case));
                let place = let_("place", native("text"), name("what").cast(own).through("f0"));
                let found = made(option.clone(), vec![true.into(), "place".into()]);
                body.push(when(name("what").through("tag").is(case), vec![place, Line::Do(call!("keep", "place")), give(found)]));
            }
        }
        body.push(give(Code::Empty(option.clone())));
        self.shapes.items.insert("action_place".into(), Item::Function(Function::new(Some(option), vec![(what, "what".into())], body)));
    }

    /// The functions that give an action as JSON, and its name.
    // @spec VIEW-058
    pub(super) fn action_words(&mut self) {
        let world = self.shapes.world;
        if !self.asked.insert("action_words".into()) {
            return;
        }
        let action = Type::Made(world.known.action, vec![]);
        let own = self.shapes.of(&action);
        let put = self.shapes.json_name(Json::Put, &action);
        let plain = self.shapes.is_plain(&action);
        let how = Of::Native("json_to");
        let body = vec![let_("how", how.clone(), made(how, vec![false.into(), 0.into(), 0.into(), name("nowhere").place()])), give(call!(put, call!("text_room", 64), "what", name("how").place()))];
        self.shapes.items.insert("action_words".into(), Item::Function(Function::new(Some(native("text")), vec![(own.clone(), "what".into())], body)));
        let named = |id: &FunctionId| vec![give(call!("text_say", call!("text_room", 0), letters(&world.functions[*id].name)))];
        let arms = world.actions.iter().map(named).enumerate().collect();
        let body = vec![Line::Switch { on: name("what").tag(plain), arms, other: None }, give(call!("text_room", 0))];
        self.shapes.items.insert("action_name".into(), Item::Function(Function::new(Some(native("text")), vec![(own, "what".into())], body)));
    }

    pub(super) fn purpose(&self, file: usize, keeps: &[crate::compiler::ast::tree::Name]) -> String {
        let world = self.shapes.world;
        let mut purpose = String::new();
        for name in keeps {
            if let Some((_, promise)) = crate::compiler::check::checker::promise(world.trees, file, &name.text) {
                purpose += &format!("  {}\n", world.promise(promise));
            }
        }
        purpose + &self.purposes[file]
    }
}
