//! The values given to a call: which parameter each is for, and whether it fits.

use super::*;

impl<'a> Checker<'a> {
    /// Open types for a function's names in `< >`.
    pub fn fresh_fill(&mut self, id: FunctionId) -> (Vec<Type>, Fill) {
        let generics = self.world.functions[id].generics.clone();
        let mut fill = Fill::default();
        let mut types = Vec::new();
        for generic in generics {
            if self.world.generics[generic].errors {
                self.open_fails.push(None);
                fill.fails.insert(generic, Fails::from([Fail::Open(self.open_fails.len() - 1)]));
                types.push(Type::Nothing);
            } else {
                let open = self.new_open();
                fill.types.insert(generic, open.clone());
                if !self.world.generics[generic].parts.is_empty() {
                    self.open_fails.push(None);
                    fill.fails.insert(generic, Fails::from([Fail::Open(self.open_fails.len() - 1)]));
                }
                types.push(open);
            }
        }
        (types, fill)
    }

    /// Finds what the types that a call is given can fail with, where they have parts.
    // @spec REUSE-013
    pub fn know_fails(&mut self, fill: &Fill) {
        for (generic, of) in &fill.types {
            let open = fill.fails.get(generic).and_then(|fails| fails.iter().next().copied());
            if let Some(Fail::Open(open)) = open {
                self.open_fails[open] = Some(self.rule_fails(of));
            }
        }
    }

    /// Notes what a function's names in `< >` must turn out to be.
    // @spec DATA-031, DATA-034
    pub fn ask(&mut self, span: Span, id: FunctionId, fill: &Fill) {
        let is_json = self.world.functions[id].tree.of.as_ref().is_some_and(|(of, _)| of.as_str() == "Json") || self.world.functions[id].file == 0 && ["far_", "js_", "python_", "java_"].iter().any(|start| self.world.functions[id].name.starts_with(start));
        let name = if is_json { "JSON".to_string() } else { self.world.functions[id].name.clone() };
        for generic in self.world.functions[id].generics.clone() {
            let Some(of) = fill.types.get(&generic) else { continue };
            let info = &self.world.generics[generic];
            let message = format!("nothing here says what {} is in {name}. Give the name a type, such as const names: List<Text> = ...", info.name);
            let message = match self.world.functions[id].name.as_str() {
                "read" | "read_part" if is_json => "nothing here says what to read. Give the name a type, such as const tasks: List<Task> = try Json.read(text)".into(),
                _ => message,
            };
            if !info.parts.is_empty() {
                self.asked_parts.push((span, name.clone(), of.clone(), info.parts.clone()));
            }
            if info.promise != Promise::None {
                self.asked.push((span, name.clone(), of.clone(), info.promise));
            }
            self.unsettled.push((span, of.clone(), message));
        }
    }

    // ---- The values given ----

    /// Checks the values given to something, and puts them in its order.
    // @spec EXPR-070, EXPR-071, EXPR-072, EXPR-073, EXPR-074, EXPR-075, LANG-021, LANG-035
    pub fn values(&mut self, span: Span, name: &str, params: &[ParamInfo], args: &'a [Arg], hint: Hint) -> Vec<Value> {
        let short = name.trim_start_matches('.');
        let Some(places) = self.places(span, short, params, args) else {
            self.ignored(args);
            return params.iter().map(|_| Value::wrong(span)).collect();
        };
        let mut values: Vec<Option<Value>> = params.iter().map(|_| None).collect();
        // What a function value takes may depend on the values beside it.
        let is_function = |arg: &Arg| matches!(arg.value.kind, ExprKind::Function { .. });
        for functions in [false, true] {
            for (arg, place) in args.iter().zip(&places).filter(|(arg, _)| is_function(arg) == functions) {
                let param = &params[*place];
                if let Some(value) = self.lent_to(short, param, arg) {
                    values[*place] = Some(value);
                    continue;
                }
                // @spec JS-004
                if let (false, ExprKind::Text(words)) = (param.choices.is_empty(), &arg.value.kind) {
                    if let Some(text) = words.plain().filter(|text| !param.choices.contains(text)) {
                        let all: Vec<String> = param.choices.iter().map(|choice| quote(choice)).collect();
                        self.report(arg.value.span, format!("{} is {}, not {}", param.name, all.join(" or "), quote(&text)));
                    }
                }
                let wants = self.hinted(&param.of, hint);
                // @spec IMP-022
                let inside = self.world.inside(&param.of, self.world.known.option).map(|inside| inside[0].clone()).filter(|_| param.loose && !names_option(&arg.value));
                if let Some(inside) = inside {
                    let value = self.expr(&arg.value, Some(&inside));
                    if self.world.inside(&self.settled(&value.of), self.world.known.option).is_none() {
                        let inner = ParamInfo { of: inside.clone(), ..param.clone() };
                        let value = self.fit(value, &inside).unwrap_or_else(|value| {
                            self.unfit(short, &inner, false, &value);
                            value
                        });
                        let span = value.span;
                        values[*place] = Some(Value::new(Kind::Case { case: 0, fields: vec![value] }, param.of.clone(), span));
                        continue;
                    }
                    values[*place] = Some(self.fit(value, &param.of).unwrap_or_else(|value| {
                        self.unfit(short, param, false, &value);
                        value
                    }));
                    continue;
                }
                let value = self.expr(&arg.value, Some(&wants));
                values[*place] = Some(self.fit(value, &param.of).unwrap_or_else(|value| {
                    self.unfit(short, param, params.len() == 1 && name.starts_with('.'), &value);
                    value
                }));
            }
        }
        let start = |(value, param): (Option<Value>, &ParamInfo)| value.or_else(|| param.start.clone()).unwrap_or_else(|| Value::wrong(span));
        let values: Vec<Value> = values.into_iter().zip(params).map(start).collect();
        self.lent_once(short, &values);
        values
    }

    /// The place that a call lends for an input, or nothing where the input only reads
    /// its value and the call says so.
    // @spec PTR-003, PTR-004
    pub(super) fn lent_to(&mut self, name: &str, param: &ParamInfo, arg: &'a Arg) -> Option<Value> {
        let span = arg.value.span;
        let shown = |value: String, shared: &str| if param.name.is_empty() || param.name == value { format!("try: {shared}{value}") } else { format!("try: {}: {shared}{value}", param.name) };
        let place = if param.name.is_empty() { "it" } else { &param.name };
        match (self.settled(&param.of), &arg.value.kind) {
            (Type::Lent(wanted), ExprKind::Shared(to)) => {
                let Some(value) = self.lend(span, to) else { return Some(Value::wrong(span)) };
                if self.unify(&value.of, &wanted) {
                    return Some(value);
                }
                let (what, wanted, given) = (self.written(to.span), self.a(&wanted), self.a(&value.of));
                self.report(span, format!("{name} needs {wanted} to change for {place}, but {what} holds {given}"));
                Some(Value::wrong(span))
            }
            (Type::Lent(_), _) => {
                let mut on = &arg.value;
                while let ExprKind::Field { on: inner, .. } | ExprKind::Item { on: inner, .. } = &on.kind {
                    on = inner;
                }
                let problem = if let ExprKind::Name(_) = on.kind {
                    Problem::new(span, format!("{name} may change {place}, so the call says shared too")).note(shown(self.written(span), "shared "))
                } else {
                    Problem::new(span, format!("{name} may change {place}, so the call lends it a var"))
                };
                self.problems.push(problem);
                self.expr(&arg.value, None);
                Some(Value::wrong(span))
            }
            (_, ExprKind::Shared(value)) => {
                let written = self.written(value.span);
                self.problems.push(Problem::new(span, format!("{name} only reads {place}, so it cannot be lent")).note(shown(written, "")));
                self.expr(value, None);
                Some(Value::wrong(span))
            }
            _ => None,
        }
    }

    /// What a value's type would be if the call gave exactly what its place wants.
    pub(super) fn hinted(&mut self, of: &Type, hint: Hint) -> Type {
        let Some((result, wanted)) = hint else { return self.settled(of) };
        let open = (self.open.clone(), self.open_fails.clone());
        let fits = self.unify(result, wanted);
        let hinted = self.settled(of);
        (self.open, self.open_fails) = open;
        if fits { hinted } else { self.settled(of) }
    }

    pub fn unfit(&mut self, name: &str, param: &ParamInfo, lone: bool, value: &Value) {
        let (wanted, given) = (self.settled(&param.of), self.settled(&value.of));
        if let (Type::Function(wanted), Type::Function(given)) = (&wanted, &given) {
            let extra: Fails = given.fails.difference(&wanted.fails).copied().collect();
            let same = FunctionType { fails: wanted.fails.clone(), ..FunctionType::clone(given) };
            if !extra.is_empty() && self.unify(&Type::Function(same.into()), &Type::Function(wanted.clone())) {
                let only = self.world.fail_names(&wanted.fails);
                let only = if only.is_empty() { "cannot fail".into() } else { format!("fails only with {}", only.join(" or ")) };
                let extra = self.world.fail_names(&extra).join(" and ");
                self.report(value.span, format!("{name} takes a function that {only}, but this one can fail with {extra}"));
                return;
            }
        }
        let place = if lone { String::new() } else { format!(" for {}", param.name) };
        let shown = |of: &Type| if let Type::Function(_) = of { self.world.name(of) } else { self.world.a(of) };
        let mut problem = Problem::new(value.span, format!("{name} needs {}{place}, but got {}", shown(&wanted), shown(&given)));
        // @spec REUSE-015
        if let (Type::Made(part, _), Type::Made(whole, _), false) = (&wanted, &given, is_capital(name)) {
            if part != whole && self.world.includes(*whole, *part) {
                let (part, more) = (&self.world.types[*part].name, if self.world.functions.iter().any(|function| function.name == name && function.params.len() > 1) { ", ..." } else { "" });
                problem = problem.note(format!("try: fn {name}<T: {part}>({}: T{more}), which takes whatever includes {part}", param.name));
            }
        }
        self.mismatch(problem, &wanted, value);
    }

    /// Which parameter each value is for. Gives nothing once it has reported that
    /// some value has no place, or some place no value.
    pub fn places(&mut self, span: Span, name: &str, params: &[ParamInfo], args: &'a [Arg]) -> Option<Vec<usize>> {
        let must = params.iter().filter(|param| param.start.is_none()).count();
        let count = |count: usize| if count == 1 { "1 value".to_string() } else { format!("{count} values") };
        // A lone value is for the one that must have one, whatever the value is called.
        let lone = match args {
            [arg] | [arg, ..] if must == 1 && arg.name.is_none() => params.first().filter(|first| first.start.is_none() && !args[1..].iter().any(|other| other.name.as_ref().is_some_and(|name| name.text == first.name))).map(|_| arg.value.span),
            _ => None,
        };
        let nameless = params.iter().any(|param| param.name.is_empty());
        let label = |arg: &'a Arg| match (&arg.name, &arg.value.kind) {
            (Some(name), _) => Some((name.text.as_str(), name.span)),
            _ => arg.value.named().filter(|value| lone != Some(arg.value.span) && params.iter().any(|param| param.name == **value)).map(|value| (value.as_str(), arg.value.span)),
        };
        let named = args.iter().any(|arg| label(arg).is_some());
        if !named && (args.len() < must || args.len() > params.len()) {
            self.report(span, format!("{name} needs {}, but got {}", count(must), args.len()));
            return None;
        }
        let mut places: Vec<usize> = Vec::new();
        let mut unnamed = false;
        for arg in args {
            let place = if let Some((label, span)) = label(arg) {
                let Some(place) = params.iter().position(|param| param.name == label) else {
                    let problem = Problem::new(span, format!("{name} has no value called {label}"));
                    self.problems.push(problem.suggest(label, params.iter().map(|param| param.name.as_str())));
                    return None;
                };
                if places.contains(&place) {
                    self.report(span, format!("{label} already has a value"));
                    return None;
                }
                if let Some(later) = places.iter().find(|later| **later > place) {
                    self.report(span, format!("{label} comes before {} in {name}", params[*later].name));
                    return None;
                }
                place
            } else {
                let next = places.iter().max().map_or(0, |last| last + 1);
                let Some(param) = params.get(next) else {
                    self.report(arg.value.span, format!("{name} needs {}, but got {}", count(must), args.len()));
                    return None;
                };
                // What a mock holds is plain without its name.
                if param.start.is_some() && !(name == "mock" && next == 0) {
                    self.report(arg.value.span, format!("{} can be left out, so it needs its name", param.name));
                }
                unnamed |= must > 1 && param.start.is_none() && !nameless;
                next
            };
            places.push(place);
        }
        if let Some(missing) = (0..params.len()).find(|at| params[*at].start.is_none() && !places.contains(at)) {
            let on_purpose = if name == "Video" && params[missing].name == "captions" { ". A film without them says captions: None" } else { "" };
            self.report(span, format!("{name} needs a value for {}{on_purpose}", params[missing].name));
            return None;
        }
        if unnamed {
            let given = args.iter().zip(&places).map(|(arg, place)| {
                let (name, value) = (&params[*place].name, self.written(arg.value.span));
                if *name == value { value } else { format!("{name}: {value}") }
            });
            let whole = format!("try: {name}({})", given.collect::<Vec<_>>().join(", "));
            self.problems.push(Problem::new(span, format!("{name} takes {}, so each needs its name", count(must))).note(whole));
        }
        Some(places)
    }
}
