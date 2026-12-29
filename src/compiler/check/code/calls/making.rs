//! Makes data, cases, the app's state and basic types.

use super::*;

impl<'a> Checker<'a> {
    /// Open types for a type's names in `< >`, with what to say if they stay open.
    pub(super) fn fresh_type(&mut self, span: Span, id: TypeId, made: &str) -> Vec<Type> {
        let generics = self.world.types[id].generics.clone();
        let inside: Vec<Type> = generics.iter().map(|_| self.new_open()).collect();
        for (generic, of) in generics.iter().zip(&inside) {
            let message = if id == self.world.known.option {
                format!("nothing here says what {made} is an Option of. Give the name a type, such as const found: Option<Text> = None")
            } else {
                let (name, of) = (&self.world.generics[*generic].name, &self.world.types[id].name);
                format!("nothing here says what {name} is in {made}. Give the name a type, such as const it: {of}<Text> = ...")
            };
            self.unsettled.push((span, of.clone(), message));
        }
        inside
    }

    pub(super) fn case(&mut self, span: Span, id: TypeId, case: usize, args: Option<&'a [Arg]>, wanted: Option<&Type>) -> Value {
        let name = self.world.cases(id)[case].name.clone();
        let inside = self.fresh_type(span, id, &name);
        let of = Type::Made(id, inside.clone());
        let params = as_params(self.world.case_fields(id, &inside, case));
        if params.is_empty() && args.is_some() {
            self.report(span, format!("{name} holds nothing, so it has no ( )"));
            return Value::wrong(span);
        }
        if !params.is_empty() && args.is_none() {
            self.report(span, format!("{name} holds {}, so it needs a value in ( )", params[0].name));
            return Value::wrong(span);
        }
        let hint = wanted.map(|wanted| (&of, wanted));
        let fields = self.values(span, &name, &params, args.unwrap_or_default(), hint);
        if self.world.types[id].file == 0 {
            self.used_of_screens(&name, &[], span);
        }
        if name == "Tint" && self.world.types[id].file == 0 {
            self.color(&fields);
        }
        Value::new(Kind::Case { case, fields }, of, span)
    }

    // ---- Making records and named types ----

    // @spec DATA-002, DATA-007, DATA-008, TYPE-022, TYPE-025, TYPE-026
    pub(super) fn make(&mut self, span: Span, id: TypeId, args: &'a [Arg], wanted: Option<&Type>) -> Value {
        let name = self.world.types[id].name.clone();
        let kind = self.world.types[id].kind.clone();
        if self.world.is_app(id) {
            return self.app_state(span, id, &name, args);
        }
        if let Some(mock) = self.world.mock_of(id) {
            return self.make_mock(span, mock, args);
        }
        if id == self.world.known.recording && self.file > 0 {
            return self.make_recording(span, args);
        }
        // What stays in a library is made by the library.
        let of = self.world.types[id].file;
        if self.file != of && self.world.is_held(id) && self.world.trees[self.file].library.is_none() {
            let from = self.world.renamed(self.file, of).unwrap_or(of);
            let maker = self.world.methods.get(&(format!("{}.", owner_in(from, &name)), "new".into())).and_then(|made| made.first()).copied();
            if let Some(maker) = maker {
                return self.call_function(span, maker, None, args, wanted);
            }
            self.report(span, format!("only its library makes {}, and its typings have no fn {name}(...)", a(&name)));
            return self.ignored(args);
        }
        match kind {
            TypeKind::Record(_) => {
                let inside = self.fresh_type(span, id, &name);
                let of = Type::Made(id, inside.clone());
                let mut params = as_params(self.world.fields(id, &inside).unwrap_or_default());
                if id == self.world.known.time_of_day {
                    params[2].start = Some(Value::new(Kind::Number("0".into()), Type::DECIMAL, span));
                }
                // @spec TIME-060
                if id == self.world.known.period {
                    params.iter_mut().for_each(|param| param.start = Some(Value::new(Kind::Number("0".into()), Type::INT, span)));
                }
                let hint = wanted.map(|wanted| (&of, wanted));
                let fields = self.values(span, &name, &params, args, hint);
                let made = |rules| Value::new(Kind::Record { fields: fields.clone(), rules }, of.clone(), span);
                self.guarded(id, fields.iter().all(|field| self.is_known(field)), &made)
            }
            TypeKind::Named(base) => {
                let params = [ParamInfo { name: "value".into(), of: base, start: None, loose: false, choices: vec![] }];
                let value = self.values(span, &name, &params, args, None).pop().unwrap_or_else(|| Value::wrong(span));
                let made = |rules| Value::new(Kind::Wrap(Box::new(value.clone()), rules), Type::Made(id, vec![]), span);
                self.guarded(id, self.is_known(&value), &made)
            }
            TypeKind::Cases(cases) => {
                let first = cases.first().map_or(String::new(), |case| case.name.clone());
                self.report(span, format!("{name} is made as one of its cases, such as {first}"));
                self.ignored(args)
            }
            TypeKind::Native => {
                let maker = self.world.names[0].get(&format!("make_{}", name.to_lowercase()));
                if let Some(Meaning::Function(maker)) = maker.copied() {
                    let value = self.call_function(span, maker, None, args, wanted);
                    if id == self.world.known.locked {
                        self.locked_reason(&value);
                    }
                    return value;
                }
                self.report(span, format!("a program is given its {name}, so {name} cannot be called"));
                self.ignored(args)
            }
        }
    }

    /// The app's state, starting as it does but for what is given.
    // @spec STR-041
    pub(super) fn app_state(&mut self, span: Span, id: TypeId, name: &str, args: &'a [Arg]) -> Value {
        let mut params = as_params(self.world.fields(id, &[]).unwrap_or_default());
        // A lone value for an app that remembers one thing needs no name.
        if params.len() != 1 || args.is_empty() {
            let starts = self.world.start.clone();
            params.iter_mut().zip(starts).for_each(|(param, start)| param.start = Some(start));
        }
        let fields = self.values(span, name, &params, args, None);
        Value::new(Kind::Record { fields, rules: Rules::None }, Type::Made(id, vec![]), span)
    }

    /// The state that an action leaves.
    // @spec STR-042, STR-043
    pub(super) fn after_action(&mut self, span: Span, on: Value, args: &'a [Arg]) -> Value {
        let Some(app) = self.world.app else { return self.ignored(args) };
        let params = [ParamInfo { name: "action".into(), of: Type::Made(app.action, vec![]), start: None, loose: false, choices: vec![] }];
        let action = self.values(span, ".after", &params, args, None).pop().unwrap_or_else(|| Value::wrong(span));
        let actions = self.world.functions.iter().filter(|info| info.file == app.file && info.tree.role == Role::Action && info.view.is_none());
        let fails: Fails = actions.flat_map(|info| info.fails.iter().copied()).collect();
        self.can_fail(span, &fails);
        Value::new(Kind::After { state: Box::new(on), action: Box::new(action) }, Type::Made(app.state, vec![]), span)
    }

    /// Makes something whose type may have rules. The build runs them when every
    /// value is known, and the program otherwise.
    pub(super) fn guarded(&mut self, id: TypeId, known: bool, made: &dyn Fn(Rules) -> Value) -> Value {
        let fails: Fails = self.world.types[id].rules.iter().map(|rule| Fail::Known(rule.error)).collect();
        if fails.is_empty() {
            return made(Rules::None);
        }
        if known {
            let value = made(Rules::Known);
            self.waiting.push(value.clone());
            return value;
        }
        let value = made(Rules::Run);
        self.can_fail(value.span, &fails);
        value
    }

    /// Whether a value is written in the code or is a const outside every function.
    pub fn is_known(&self, value: &Value) -> bool {
        let all = |values: &[Value]| values.iter().all(|value| self.is_known(value));
        match &value.kind {
            Kind::Bool(_) | Kind::Const(_) => true,
            Kind::Text(parts) => parts.iter().all(|part| matches!(part, TextPart::Plain(_))),
            Kind::List(values) | Kind::Case { fields: values, .. } => all(values),
            Kind::Record { fields, rules } => *rules != Rules::Run && all(fields),
            Kind::Wrap(value, rules) => *rules != Rules::Run && self.is_known(value),
            Kind::Map(pairs) => pairs.iter().all(|(key, value)| self.is_known(key) && self.is_known(value)),
            Kind::Widen(value) => self.is_known(value),
            _ => is_literal(value),
        }
    }

    /// `Int(text)`, `UInt8(number)` and the like.
    // @spec TYPE-011, ERR-021, APP-053
    pub(super) fn conversion(&mut self, span: Span, num: Num, args: &'a [Arg], wanted: Option<&Type>) -> Value {
        let name = num.name();
        let [arg] = args else {
            self.report(span, format!("{name} needs 1 value, but got {}", args.len()));
            return self.ignored(args);
        };
        let reads = matches!(num, Num::Int | Num::Decimal);
        let value = self.expr(&arg.value, None);
        let of = self.settled(&value.of);
        let fits = match &of {
            Type::Text if reads => {
                let maker = self.world.names[0].get(&format!("read_{}", name.to_lowercase())).copied();
                let Some(Meaning::Function(id)) = maker else { return Value::wrong(span) };
                self.place.calls.insert(id);
                let _ = wanted;
                self.can_fail(span, &Fails::from([Fail::Known(self.world.known.not_a_number)]));
                return Value::new(Kind::Call { function: id, generics: vec![], args: vec![value], safe: false }, Type::Num(num), span);
            }
            Type::Num(given) => given.is_whole() || !num.is_whole(),
            Type::Wrong | Type::Never => return Value::wrong(span),
            _ => false,
        };
        if !fits {
            let given = self.world.a(&of);
            let what = if num.is_whole() { "a whole number" } else { "a number" };
            let problem = Problem::new(value.span, format!("{name} needs {}{what}, but got {given}", if reads { "a Text or " } else { "" }));
            let way = format!("try: {}.whole()", self.written(value.span));
            self.problems.push(if of.num().is_some() { problem.note(way) } else { problem });
            return Value::wrong(span);
        }
        if is_literal(&value) && !matches!(value.kind, Kind::Sum { .. }) {
            // Settling the code reports a number that does not fit.
            return self.retyped(value, num).map(|value| Value { span, ..value }).unwrap_or_else(|_| Value::wrong(span));
        }
        let given = of.num().unwrap_or(num);
        if given.widens_to(num) || num.is_float() {
            return Value::new(Kind::Widen(Box::new(value)), Type::Num(num), span);
        }
        if num.is_whole() {
            self.can_fail(span, &Fails::from([Fail::Known(self.world.known.too_big)]));
        }
        Value::new(Kind::Narrow { value: Box::new(value), clamp: false }, Type::Num(num), span)
    }
}
