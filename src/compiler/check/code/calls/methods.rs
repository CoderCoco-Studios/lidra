//! Functions called on a value: the library's, and a type's own.

use super::*;

impl<'a> Checker<'a> {
    /// The function that Lidra's library calls on a value of this type.
    pub fn library(&self, of: &Type, name: &str) -> Option<FunctionId> {
        let own;
        let mut owners: Vec<&str> = Vec::new();
        match of {
            Type::Num(num) => {
                owners.push(num.name());
                if num.is_small() {
                    owners.push("Int");
                }
                if num.is_whole() {
                    owners.push("Decimal");
                }
                if num.is_float() {
                    owners.push("Float");
                }
            }
            Type::Text => owners.push("Text"),
            Type::Bool => owners.push("Bool"),
            Type::Made(id, _) => {
                let of = self.world.types[*id].file;
                own = owner_in(self.world.renamed(self.file, of).unwrap_or(of), &self.world.types[*id].name);
                owners.push(&own);
            }
            _ => {}
        }
        owners.iter().find_map(|owner| self.world.methods.get(&((*owner).to_string(), name.to_string())).and_then(|found| found.iter().copied().find(|id| self.is_for(*id, of))))
    }

    /// Whether a function of Lidra's library is for what this type holds: changing
    /// a part of a `Locked` differs between a list and a map.
    pub(super) fn is_for(&self, id: FunctionId, of: &Type) -> bool {
        match (self.world.functions[id].params.first().map(|param| &param.of), of) {
            (Some(Type::Made(_, wants)), Type::Made(_, holds)) => wants.iter().zip(holds).all(|(wants, holds)| match (wants, holds) {
                (Type::Made(a, _), Type::Made(b, _)) => a == b,
                (Type::Num(a), Type::Num(b)) => a == b,
                (Type::Made(..) | Type::Num(_), Type::Open(_) | Type::Wrong) => true,
                (Type::Made(..) | Type::Num(_), _) => false,
                _ => true,
            }),
            _ => true,
        }
    }

    pub(super) fn library_names(&self, of: &Type) -> Vec<String> {
        let names = self.world.methods.keys().map(|(_, name)| name);
        let mut known: Vec<String> = names.filter(|name| self.library(of, name).is_some()).cloned().collect();
        known.sort();
        known.dedup();
        known
    }

    /// Adds the name that Lidra uses for what another language calls this.
    pub(super) fn instead(&self, problem: Problem, of: &Type, word: &str) -> Problem {
        // @spec TOOL-019
        if matches!(of, Type::Range(_)) {
            return problem.note("try: a for over the range, which adds to a var");
        }
        match guesses::instead(word, |name| self.library(of, name).is_some()) {
            Some(name) => problem.note(format!("try: {name}")),
            None => problem.suggest(word, self.library_names(of).iter().map(String::as_str)),
        }
    }

    // @spec EXPR-078, DATA-009
    pub(super) fn method(&mut self, span: Span, on: Value, name: &Name, args: &'a [Arg], wanted: Option<&Type>) -> Value {
        let of = self.settled(&on.of);
        if matches!(of, Type::Wrong | Type::Never) {
            return self.ignored(args);
        }
        let word = name.text.as_str();
        let what = self.world.a(&of);
        if let Type::Made(id, inside) = &of {
            if let (Some(_), "becomes") = (self.world.mock_of(*id), word) {
                let service = self.part_of_mock(on, 1);
                return self.method(span, service, name, args, wanted);
            }
            if *id == self.world.known.recording && word == "becomes" {
                let service = self.service_in(on);
                return self.method(span, service, name, args, wanted);
            }
            if let Some(fields) = self.world.fields(*id, inside).filter(|_| !self.is_sealed(name.span, *id)) {
                if let Some(index) = fields.iter().position(|field| field.name == word) {
                    let to = Span { end: name.span.end, ..on.span };
                    let value = Value::new(Kind::Field(Box::new(on), index), fields[index].of.clone(), to);
                    return self.call_value(span, to, value, args, wanted);
                }
                if word == "copy" && !self.world.is_app(*id) {
                    return self.copy(span, on, Some(*id), &fields, args);
                }
            }
            if self.world.is_app(*id) && word == "after" {
                return self.after_action(span, on, args);
            }
            if self.world.known.agents == *id && ["run", "serve"].contains(&word) {
                return self.serve_agents(span, on, name.text.as_str(), args);
            }
            if [self.world.known.terminal, self.world.known.screen].contains(id) && word == "run" {
                return self.run(span, on, args);
            }
        }
        // @spec REUSE-010, REUSE-012
        if let (Type::Generic(id), "copy") = (&of, word) {
            if !self.world.generics[*id].parts.is_empty() {
                return self.copy(span, on, None, &self.world.part_fields(*id), args);
            }
        }
        if let (Type::Num(_), "clamp", []) = (&of, word, args) {
            let Some(num) = wanted.and_then(|wanted| self.settled(wanted).num()).filter(|num| num.is_whole()) else {
                self.report(span, "nothing here says which type to clamp to. Give the name a type, such as const level: UInt8 = n.clamp()");
                return Value::wrong(span);
            };
            return Value::new(Kind::Narrow { value: Box::new(on), clamp: true }, Type::Num(num), span);
        }
        if let Some(id) = self.library(&of, word) {
            if self.world.functions[id].tree.on.as_ref().is_some_and(|(_, bare)| *bare) {
                self.report(span, format!("{word} is read, not called, so it has no parentheses"));
            }
            let changes = word.starts_with("change") && self.world.inside(&of, self.world.known.locked).is_some();
            let value = self.call_function(span, id, Some(on), args, wanted);
            if changes {
                self.only_computes(&value);
            }
            return value;
        }
        if let Some(Meaning::Function(id)) = self.world.names[self.file].get(word) {
            if self.world.functions[*id].tree.role == Role::Function {
                let given = std::iter::once(self.written(on.span)).chain(args.iter().map(|arg| self.written(arg.value.span)));
                let whole = format!("try: {word}({})", given.collect::<Vec<_>>().join(", "));
                self.problems.push(Problem::new(span, format!("{word} is a function of this program, so it is called by its name")).note(whole));
                return self.ignored(args);
            }
        }
        let problem = self.instead(Problem::new(span, format!("{what} cannot {word}")), &of, word);
        self.problems.push(problem);
        self.ignored(args)
    }

    // @spec DATA-009
    pub(super) fn copy(&mut self, span: Span, on: Value, id: Option<TypeId>, fields: &[Field], args: &'a [Arg]) -> Value {
        // Every field can be left out, since the first record has a value for it.
        let params: Vec<ParamInfo> = fields.iter().map(|field| ParamInfo { name: field.name.clone(), of: field.of.clone(), start: Some(Value::wrong(span)), loose: false, choices: vec![] }).collect();
        if args.is_empty() {
            self.report(span, "this copy changes nothing");
            return on;
        }
        let Some(places) = self.places(span, "copy", &params, args) else { return self.ignored(args) };
        let mut values = self.values_at(&params, &places, args);
        values.sort_by_key(|(place, _)| *place);
        let of = on.of.clone();
        let known = self.is_known(&on) && values.iter().all(|(_, value)| self.is_known(value));
        let made = |rules| Value::new(Kind::Copy { of: Box::new(on.clone()), fields: values.clone(), rules }, of.clone(), span);
        let Some(id) = id else {
            let value = made(Rules::Run);
            self.can_fail(span, &self.rule_fails(&on.of));
            return value;
        };
        self.guarded(id, known, &made)
    }

    pub(super) fn values_at(&mut self, params: &[ParamInfo], places: &[usize], args: &'a [Arg]) -> Vec<(usize, Value)> {
        let mut values = Vec::new();
        for (arg, place) in args.iter().zip(places) {
            let param = &params[*place];
            let value = self.expr(&arg.value, Some(&param.of));
            let value = self.fit(value, &param.of).unwrap_or_else(|value| {
                self.unfit("copy", param, false, &value);
                value
            });
            values.push((*place, value));
        }
        values
    }
}
