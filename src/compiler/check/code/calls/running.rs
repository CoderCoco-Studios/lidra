//! The loop of an app, in a terminal or on a screen.

use super::*;

impl<'a> Checker<'a> {
    /// The loop of an app, in a terminal or on a screen.
    // @spec APP-030, APP-035, STR-044, STR-045, VIEW-054, VIEW-055
    pub(super) fn run(&mut self, span: Span, on: Value, args: &'a [Arg]) -> Value {
        let Some(app) = self.world.app.filter(|app| app.file == home(self.world.trees, self.file)) else {
            self.report(span, "run needs an app, and this file has a module");
            return self.ignored(args);
        };
        let drawn = matches!(on.of, Type::Made(id, _) if id == self.world.known.screen);
        let state = Type::Made(app.state, vec![]);
        let any = [(); 2].map(|()| {
            self.open_fails.push(None);
            Fails::from([Fail::Open(self.open_fails.len() - 1)])
        });
        let function = |of: Type, result: Type, fails: Fails| Type::Function(FunctionType { params: vec![(String::new(), of)], result, fails }.into());
        let mut shapes = vec![
            ("read", "takes a Text and gives an Action", function(Type::Text, self.action(), any[0].clone())),
            ("show", "takes the app, gives a Text and cannot fail", function(state.clone(), Type::Text, Fails::new())),
            ("start", "", state.clone()),
            ("save", "takes the app and gives nothing", function(state.clone(), Type::Nothing, any[1].clone())),
        ];
        if drawn {
            shapes.remove(0);
            shapes[0] = ("show", "takes the app", function(state.clone(), Type::Made(self.world.known.view, vec![]), Fails::new()));
            for (name, _) in BESIDE {
                let what = match name {
                    "opened" => "takes an address as a Text and gives an Action",
                    "record" => "takes a Did and gives nothing",
                    _ => "",
                };
                shapes.push((name, what, self.beside(name)));
            }
        }
        let item = self.new_open();
        let listed = self.world.list(item.clone());
        shapes.push(("jobs", "takes the app and gives a List of what to do now", function(state.clone(), listed, Fails::new())));
        shapes.push(("work", "takes an item of jobs and gives an Action", Type::Wrong));
        let left_out = |name: &str| if name != "read" && name != "show" { Some(Value::wrong(span)) } else { None };
        let params: Vec<ParamInfo> = shapes.iter().map(|(name, _, of)| ParamInfo { name: (*name).into(), of: of.clone(), start: left_out(name), loose: false, choices: vec![] }).collect();
        let Some(places) = self.places(span, "run", &params, args) else { return self.ignored(args) };
        let mut given: Vec<Option<Value>> = params.iter().map(|_| None).collect();
        let last = shapes.len() - 1;
        // What `work` is given depends on `jobs`, so it comes last.
        let mut order: Vec<_> = args.iter().zip(places).collect();
        order.sort_by_key(|(_, place)| *place == last);
        if order.iter().filter(|(_, place)| *place + 1 >= last).count() == 1 {
            let without = if order.iter().any(|(_, place)| *place == last) { "jobs" } else { "work" };
            self.report(span, format!("jobs and work go together, and this run is given no {without}"));
        }
        let mut tells = false;
        for (arg, place) in order {
            if place == last {
                tells = self.takes_two(&arg.value);
                let item = self.settled(&item);
                let mut params = vec![(String::new(), item)];
                if tells {
                    params[0].0 = "job".into();
                    params.push(("tell".into(), function(self.action(), Type::Nothing, Fails::new())));
                }
                shapes[last].2 = Type::Function(FunctionType { params, result: self.action(), fails: Fails::new() }.into());
            }
            let (name, shape, of) = &shapes[place];
            let before = self.problems.len();
            let value = self.expr(&arg.value, Some(of));
            let value = self.fit(value, of).unwrap_or_else(|value| {
                if shape.is_empty() {
                    self.unfit("run", &params[place], false, &value);
                    return value;
                }
                let what = self.written(arg.value.span);
                self.problems.truncate(before);
                let kind = if drawn && *name == "show" { "view" } else { "function" };
                self.report(value.span, format!("run needs a {kind} that {shape} for {name}, and {what} is not one"));
                value
            });
            if *name == "jobs" {
                if self.problems.len() > before && matches!(self.settled(&item), Type::Open(_)) {
                    self.close(&item);
                }
                let of = self.settled(&item);
                if let Some(why) = self.world.broken(&of, Promise::Equal) {
                    self.report(value.span, format!("jobs tells its items apart, so they need ==, and {why}"));
                }
            }
            given[place] = Some(value);
        }
        let item = self.settled(&item);
        self.close(&item);
        let item = self.settled(&item);
        if drawn || given[last].is_some() {
            return self.run_beside(span, on, &state, given, &item, tells, drawn);
        }
        let mut given = given.into_iter().map(|value| value.map(Box::new));
        let (Some(Some(read)), Some(Some(show)), start, save) = (given.next(), given.next(), given.next().flatten(), given.next().flatten()) else { return Value::wrong(span) };
        Value::new(Kind::Run { terminal: Box::new(on), read, show, start, save }, Type::Nothing, span)
    }

    /// The type of something that a screen may be given beside its view.
    // @spec LAYER-018, VIEW-058
    pub(super) fn beside(&self, name: &str) -> Type {
        let of = BESIDE.iter().find(|(known, _)| *known == name).map_or(Type::Wrong, |(_, of)| if *of == "Text" { Type::Text } else { self.core_type(of) });
        let result = match name {
            "opened" => self.action(),
            "record" => Type::Nothing,
            _ => return of,
        };
        Type::Function(FunctionType { params: vec![(String::new(), of)], result, fails: Fails::new() }.into())
    }

    /// Whether what is given for `work` takes `tell` too.
    // @spec VIEW-067
    pub(super) fn takes_two(&self, tree: &tree::Expr) -> bool {
        match &tree.kind {
            ExprKind::Function { params, .. } => params.len() == 2,
            ExprKind::Name(name) => matches!(self.world.names[self.file].get(name), Some(Meaning::Function(id)) if self.world.functions[*id].params.len() == 2),
            _ => false,
        }
    }

    /// The call of the library's own loop for a screen, or for a terminal with jobs,
    /// with what was left out filled in.
    // @spec VIEW-050, VIEW-054, VIEW-066
    pub(super) fn run_beside(&mut self, span: Span, on: Value, state: &Type, given: Vec<Option<Value>>, item: &Type, tells: bool, drawn: bool) -> Value {
        let mut given = given.into_iter();
        let read = if drawn { None } else { given.next().flatten() };
        let Some(show) = given.next().flatten() else { return Value::wrong(span) };
        let (start, save) = (given.next().flatten(), given.next().flatten());
        let beside: Vec<Option<Value>> = if drawn { given.by_ref().take(BESIDE.len()).collect() } else { vec![] };
        let (jobs, work) = (given.next().flatten(), given.next().flatten());
        let start = start.unwrap_or_else(|| Value::new(Kind::Record { fields: self.world.start.clone(), rules: Rules::None }, state.clone(), span));
        let action = self.action();
        let local = |id: LocalId, of: &Type| Box::new(Value::new(Kind::Local(id), of.clone(), span));
        let after = Value::new(Kind::After { state: local(0, state), action: local(1, &action) }, state.clone(), span);
        let of = FunctionType { params: vec![("now".into(), state.clone()), ("what".into(), action.clone())], result: state.clone(), fails: Fails::new() };
        let act = Closure {
            takes: vec![],
            params: vec![0, 1],
            result: state.clone(),
            locals: vec![Local { name: "_".into(), of: state.clone(), lent: false }, Local { name: "_".into(), of: action, lent: false }],
            body: Body { lines: vec![Line { span, kind: LineKind::Value(after) }] },
        };
        let act = Value::new(Kind::Function(std::rc::Rc::new(act)), Type::Function(of.into()), span);
        let one = [state.clone()];
        let save = save.unwrap_or_else(|| self.core_with("no_save", &one, vec![], span));
        let (item, jobs, work) = match (jobs, work) {
            (Some(jobs), Some(work)) => {
                let work = if tells { work } else { self.core_with("plain_work", std::slice::from_ref(item), vec![work], span) };
                (item.clone(), jobs, work)
            }
            _ => (Type::Num(Num::Int), self.core_with("no_jobs", &one, vec![], span), self.no_work(span)),
        };
        let mut generics = vec![state.clone(), item, Type::Nothing, Type::Nothing];
        let mut args = vec![on];
        if let Some(read) = read {
            generics.push(Type::Nothing);
            args.push(read);
        }
        args.extend([show, start, act, save, jobs, work]);
        if drawn {
            let name = self.world.app.map_or(String::new(), |app| self.world.types[app.state].name.clone());
            args.push(Value::new(Kind::Text(vec![TextPart::Plain(name)]), Type::Text, span));
        }
        for (value, (name, _)) in beside.into_iter().zip(BESIDE) {
            args.push(if name == "theme" {
                self.themed |= value.is_some();
                value.unwrap_or_else(|| self.core("standard_theme", vec![], span))
            } else {
                let (case, fields) = value.map_or((0, vec![]), |value| (1, vec![value]));
                Value::new(Kind::Case { case, fields }, self.world.option(self.beside(name)), span)
            });
        }
        self.core_with(if drawn { "run_screen" } else { "run_lines" }, &generics, args, span)
    }
}
