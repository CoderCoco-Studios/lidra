//! Checks functions given as values.

use super::*;

impl<'a> Checker<'a> {
    /// A function given by its name.
    // @spec EXPR-080
    pub fn function_value(&mut self, span: Span, id: FunctionId, wanted: Option<&Type>) -> Value {
        let info = &self.world.functions[id];
        let (name, action) = (info.name.clone(), info.tree.role == Role::Action);
        if name == "main" {
            self.problems.push(self.calls_main(span));
            return Value::wrong(span);
        }
        self.only_in_tests(span, id);
        if !matches!(wanted.map(|wanted| self.settled(wanted)), Some(Type::Function(_) | Type::Open(_))) {
            let what = self.what(Meaning::Function(id));
            self.report(span, format!("{name} is {what}, so it needs parentheses"));
            return Value::wrong(span);
        }
        if self.world.functions[id].view.is_some() {
            return self.bound_name(span, id);
        }
        self.place.calls.insert(id);
        self.may_exit(span, id);
        let (generics, fill) = self.fresh_fill(id);
        let info = &self.world.functions[id];
        // An action given by its name makes the value that asks for it.
        let (result, fails) = match self.world.app {
            Some(app) if action => (Type::Made(app.action, vec![]), Fails::new()),
            _ => (fill.of_type(&info.result), fill.of_fails(&info.fails)),
        };
        let params: Vec<(String, Type)> = info.params.iter().map(|param| (param.name.clone(), fill.of_type(&param.of))).collect();
        // What it can fail with may depend on what it will be given.
        if let (true, Some(Type::Function(wanted))) = (fill.types.keys().any(|generic| fill.fails.contains_key(generic)), wanted.map(|wanted| self.settled(wanted))) {
            for ((_, own), (_, given)) in params.iter().zip(&wanted.params) {
                self.unify(given, own);
            }
            self.know_fails(&fill);
        }
        self.ask(span, id, &fill);
        Value::new(Kind::Named(id, generics), Type::Function(FunctionType { params, result, fails }.into()), span)
    }

    // @spec EXPR-080, EXPR-081, EXPR-082, EXPR-083, DATA-044
    pub(super) fn closure(&mut self, span: Span, params: &'a [tree::Param], block: &'a tree::Block, wanted: Option<&Type>) -> Value {
        let known = match wanted.map(|wanted| self.settled(wanted)) {
            Some(Type::Function(known)) => Some(known),
            _ => None,
        };
        if let Some(known) = known.as_ref().filter(|known| known.params.len() != params.len()) {
            let count = |count: usize| if count == 1 { "1 value".to_string() } else { format!("{count} values") };
            self.report(span, format!("this place gives {}, but this function takes {}", count(known.params.len()), count(params.len())));
        }
        let mut types = Vec::new();
        for (at, param) in params.iter().enumerate() {
            let given = known.as_ref().and_then(|known| known.params.get(at)).map(|(_, of)| self.settled(of)).filter(|of| !has_open(of));
            let of = param.kind.as_ref().map(|kind| self.type_of(kind)).or_else(|| given.map(|of| if let Type::Lent(inner) = of { *inner } else { of }));
            let of = of.map(|of| if param.shared { Type::Lent(of.into()) } else { of });
            types.push(of.unwrap_or_else(|| {
                let name = &param.name.text;
                if known.as_ref().is_none_or(|known| at < known.params.len()) {
                    self.report(param.name.span, format!("nothing here says what {name} is. Give it a type, such as fn({name}: Int)"));
                }
                Type::Wrong
            }));
        }
        let waiting = (std::mem::take(&mut self.unsettled), std::mem::take(&mut self.asked));
        let outer = std::mem::take(&mut self.place);
        self.enter(PlaceKind::Value, "this function");
        self.place.outer = Some(Box::new(outer));
        let locals: Vec<LocalId> = params.iter().zip(&types).map(|(param, of)| self.param(&param.name.text, param.name.span, of)).collect();
        let result = known.as_ref().map_or_else(|| self.new_open(), |known| known.result.clone());
        self.place.result = result.clone();
        let (mut body, given) = self.body(block, Some(&result).filter(|result| **result != Type::Nothing));
        self.needless_return(block);
        self.closure_result(span, &mut body, &given, &result);
        let result = self.settled(&result);
        let mut place = std::mem::take(&mut self.place);
        let outer = place.outer.take();
        self.unused_names(&place);
        self.place = *outer.unwrap_or_default();
        self.place.calls.extend(&place.calls);
        self.place.meets.extend(&place.meets);
        self.place.unsure |= place.unsure;
        (self.unsettled, self.asked) = waiting;
        let kind = FunctionType {
            // Calls use the names of the place that this is given to.
            params: match &known {
                Some(known) if known.params.len() == types.len() => known.params.iter().map(|(name, _)| name.clone()).zip(types).collect(),
                _ => params.iter().map(|param| param.name.text.clone()).zip(types).collect(),
            },
            result: result.clone(),
            fails: place.given,
        };
        let closure = Closure { takes: place.takes, params: locals, result, locals: place.locals, body };
        Value::new(Kind::Function(Rc::new(closure)), Type::Function(kind.into()), span)
    }

    /// Checks the value of a function value's last line against what its place wants.
    pub(super) fn closure_result(&mut self, span: Span, body: &mut Body, given: &Type, result: &Type) {
        let (given, wanted) = (self.settled(given), self.settled(result));
        if given == Type::Wrong || given == Type::Never {
            // Only a `return` could have said what this gives.
            if matches!(wanted, Type::Open(_)) {
                self.unify(&wanted, if given == Type::Never { &Type::Nothing } else { &Type::Wrong });
            }
            return;
        }
        let last = body.lines.last_mut();
        if wanted == Type::Nothing {
            if given.is_value() && !self.lost(last.as_deref()) {
                let given = self.world.a(&given);
                self.report(last.map_or(span, |last| last.span), format!("this function should give nothing, but its last line gives {given}"));
            }
            return;
        }
        if let Some(Line { kind: LineKind::Value(value), .. }) = last.filter(|_| given.is_value()) {
            let taken = std::mem::replace(value, Value::wrong(value.span));
            *value = self.fit(taken, &wanted).unwrap_or_else(|taken| {
                let (wants, given) = (self.world.a(&wanted), self.a(&taken.of));
                let problem = Problem::new(taken.span, format!("this function should give {wants}, but its last line gives {given}"));
                self.mismatch(problem, &wanted, &taken);
                taken
            });
        } else if !self.unify(&Type::Nothing, &wanted) {
            let wants = self.world.a(&wanted);
            self.report(span, format!("this function should give {wants}, but its last line gives nothing"));
        }
    }
}
