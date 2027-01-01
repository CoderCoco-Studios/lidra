//! Checks code that can fail: `try`, `fail`, errors and `return`.

use super::*;

impl<'a> Checker<'a> {
    /// Notes that this code can give back errors, and checks that something deals with them.
    // @spec ERR-002, ERR-004, ERR-005, ERR-020, ERR-048
    pub fn can_fail(&mut self, span: Span, errors: &Fails) {
        let what = self.written(span);
        self.can_fail_as(span, &what, errors);
    }

    pub fn can_fail_as(&mut self, span: Span, what: &str, errors: &Fails) {
        for error in self.settled_fails(errors) {
            if matches!(error, Fail::Open(_)) {
                continue;
            }
            if self.place.cover == Cover::Match {
                self.place.caught.insert(error);
                continue;
            }
            let covered = matches!(self.place.cover, Cover::Try(_));
            if covered {
                self.place.cover = Cover::Try(true);
            }
            self.place.given.insert(error);
            let why = match self.place.kind {
                PlaceKind::Test | PlaceKind::Mock | PlaceKind::Const => continue,
                PlaceKind::Words => ", and an error's words cannot".to_string(),
                PlaceKind::Start => ", and a starting value cannot".to_string(),
                PlaceKind::Rule => ", and a rule cannot".to_string(),
                PlaceKind::View => ", and a view cannot".to_string(),
                // @spec ACCESS-006
                PlaceKind::Main if !self.lists(error) => {
                    let error = self.world.fail_names(&Fails::from([error])).join("");
                    let problem = Problem::new(span, format!("{what} can fail with {error}, and main has to handle it"));
                    let problem = problem.note(format!("try: match {what} {{"));
                    let problem = problem.note("  value => ...");
                    let problem = problem.note(format!("  {error} as problem => system.exit(1, saying: problem.message)"));
                    self.problems.push(problem.note("}"));
                    continue;
                }
                _ if !self.lists(error) => format!(", and {} does not list it", self.place.name),
                _ if !covered => ", so it needs try or match".to_string(),
                _ => continue,
            };
            let error = self.world.fail_names(&Fails::from([error])).join("");
            self.report(span, format!("{what} can fail with {error}{why}"));
        }
    }

    /// Whether this code may give back an error. A function value may give back any,
    /// since they become part of its type.
    pub(super) fn lists(&self, error: Fail) -> bool {
        self.place.kind == PlaceKind::Value || self.place.listed.contains(&error)
    }

    // @spec EXPR-021
    pub fn tried(&mut self, span: Span, inner: &'a tree::Expr, wanted: Option<&Type>) -> Value {
        if let Cover::Try(_) = self.place.cover {
            self.report(span, "the try before this one already covers it");
        }
        let around = std::mem::replace(&mut self.place.cover, Cover::Try(false));
        let unsure = std::mem::replace(&mut self.place.unsure, false);
        let problems = self.problems.len();
        let value = self.expr(inner, wanted);
        if let Some(step) = self.world.steps_of(&self.settled(&value.of)) {
            self.can_fail(inner.span, &self.world.functions[step].fails.clone());
        }
        let used = self.place.cover == Cover::Try(true);
        self.place.cover = if let Cover::Try(_) = around { Cover::Try(true) } else { around };
        if !used && !self.place.unsure && self.problems.len() == problems {
            self.report(span, "nothing after this try can fail");
        }
        self.place.unsure |= unsure;
        let of = value.of.clone();
        Value::new(Kind::Try(Box::new(value)), of, span)
    }

    // @spec ERR-001, ERR-009, ERR-012, ERR-014
    pub(super) fn fail(&mut self, span: Span, error: &'a tree::Expr) -> Value {
        let known = if let ExprKind::Name(name) = &error.kind { self.local_value(error.span, name) } else { None };
        let (value, errors) = if let Some(value) = known {
            let errors = if let Kind::Local(id) = value.kind { self.place.about[id].errors.clone() } else { None };
            let what = self.written(error.span);
            let errors = match (self.settled(&value.of), errors) {
                (_, Some(errors)) => errors,
                (Type::Error(id), _) => Fails::from([Fail::Known(id)]),
                (Type::Wrong, _) => Fails::new(),
                (Type::AnyError, _) => {
                    self.report(error.span, format!("{what} could be any error, so nothing could list it. Give back one that says what went wrong here"));
                    Fails::new()
                }
                (other, _) => {
                    let given = self.world.a(&other);
                    self.report(error.span, format!("fail gives back an error, but {what} is {given}"));
                    Fails::new()
                }
            };
            (value, errors)
        } else {
            let value = self.error_value(error);
            let errors = if let Type::Error(id) = value.of { Fails::from([Fail::Known(id)]) } else { Fails::new() };
            (value, errors)
        };
        self.place.unsure |= errors.is_empty();
        for error in errors {
            self.place.given.insert(error);
            match self.place.kind {
                PlaceKind::Test | PlaceKind::Mock => self.report(span, "a test cannot fail on purpose"),
                PlaceKind::Words => self.report(span, "an error's words cannot fail on purpose"),
                PlaceKind::Start => self.report(span, "a starting value cannot fail on purpose"),
                PlaceKind::Rule => self.report(span, "a rule holds or not. It cannot fail on purpose"),
                PlaceKind::Const => {}
                _ if self.lists(error) => {}
                _ => {
                    let name = self.world.fail_names(&Fails::from([error])).join("");
                    self.report(span, format!("{} gives back {name}, but does not list it", self.place.name));
                }
            }
        }
        Value::new(Kind::Fail(Box::new(value)), Type::Never, span)
    }

    /// `Name` or `Name(values)`, where the name is an error's.
    pub fn error_value(&mut self, tree: &'a tree::Expr) -> Value {
        let (name, args) = error_name(self.world.files, tree);
        let args = args.unwrap_or_default();
        let Some(id) = self.error_named(&name) else {
            args.iter().for_each(|arg| {
                self.expr(&arg.value, None);
            });
            return Value::wrong(tree.span);
        };
        let params = self.error_params(id);
        let fields = self.values(tree.span, &name.text, &params, args, None);
        Value::new(Kind::Error { error: id, fields }, Type::Error(id), tree.span)
    }

    /// The values that an error is made with.
    pub fn error_params(&self, id: ErrorId) -> Vec<ParamInfo> {
        self.world.errors[id].fields.iter().map(|field| ParamInfo { name: field.name.clone(), of: field.of.clone(), start: None, loose: false, choices: vec![] }).collect()
    }

    // ---- Leaving ----

    // @spec FLOW-040, FLOW-042
    pub(super) fn returned(&mut self, span: Span, value: Option<&'a tree::Expr>) -> Value {
        let test_fn = self.place.kind == PlaceKind::Test && !self.place.name.is_empty();
        if !test_fn && !matches!(self.place.kind, PlaceKind::Function | PlaceKind::Value | PlaceKind::Action | PlaceKind::Mock | PlaceKind::Main) {
            self.report(span, "return leaves a function, and this is not one");
            return Value::new(Kind::Return(None), Type::Never, span);
        }
        if self.place.task {
            self.report(span, "return cannot leave a together. A line gives its value, or an error");
            return Value::new(Kind::Return(None), Type::Never, span);
        }
        let wanted = self.place.result.clone();
        let name = self.place.name.clone();
        let Some(tree) = value else {
            if !self.unify(&Type::Nothing, &wanted) {
                let wanted = self.a(&wanted);
                self.report(span, format!("{name} should give {wanted}, but this return gives nothing"));
            }
            return Value::new(Kind::Return(None), Type::Never, span);
        };
        let value = self.expr(tree, Some(&wanted));
        let value = self.fit(value, &wanted).unwrap_or_else(|value| {
            let given = self.a(&value.of);
            if self.settled(&wanted) == Type::Nothing {
                self.report(span, format!("{name} gives nothing, but this return gives {given}"));
            } else {
                let problem = Problem::new(span, format!("{name} should give {}, but this return gives {given}", self.a(&wanted)));
                self.mismatch(problem, &wanted, &value);
            }
            value
        });
        Value::new(Kind::Return(Some(Box::new(value))), Type::Never, span)
    }
}
