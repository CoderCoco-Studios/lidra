//! Capital names: cases, errors, and what belongs to a type.

use super::*;

impl<'a> Checker<'a> {
    /// A capital name that stands alone: a case, or an error.
    // @spec DATA-003, DATA-004
    pub fn capital(&mut self, span: Span, name: &str, wanted: Option<&Type>) -> Value {
        self.capital_value(span, span, name, None, wanted)
    }

    pub(super) fn capital_call(&mut self, span: Span, on: Span, name: &str, args: &'a [Arg], wanted: Option<&Type>) -> Value {
        if let Some(num) = Num::ALL.into_iter().find(|num| num.name() == name) {
            return self.conversion(span, num, args, wanted);
        }
        self.capital_value(span, on, name, Some(args), wanted)
    }

    pub(super) fn capital_value(&mut self, span: Span, on: Span, name: &str, args: Option<&'a [Arg]>, wanted: Option<&Type>) -> Value {
        let mut found = self.world.cases[self.file].get(name).cloned().unwrap_or_default();
        // The place may say which type it wants. Otherwise a program's own names come
        // before those of Lidra's library.
        let wants = wanted.map(|wanted| self.settled(wanted));
        // `Words` is a view, and a case of `Json` only where one is wanted.
        let is_view = matches!(self.meaning(name), Some(Meaning::Function(_))) && found.iter().all(|(id, _)| self.world.types[*id].file == 0);
        if let Some(meant) = found.iter().find(|(id, _)| (found.len() > 1 || is_view) && matches!(&wants, Some(Type::Made(wanted, _)) if wanted == id)) {
            found = vec![*meant];
        } else if self.file > 0 && (self.world.names[self.file].contains_key(name) || found.iter().any(|(id, _)| self.world.types[*id].file > 0)) {
            found.retain(|(id, _)| self.world.types[*id].file > 0);
        } else if is_view {
            found.clear();
        }
        if let [(id, case)] = found[..] {
            self.uses_case(on, id);
            return self.case(span, id, case, args, wanted);
        }
        if found.len() > 1 {
            let types: Vec<&str> = found.iter().map(|(id, _)| self.world.types[*id].name.as_str()).collect();
            let forms: Vec<String> = types.iter().map(|of| format!("{of}.{name}")).collect();
            let problem = Problem::new(span, format!("{name} is a case of {}", types.join(" and of ")));
            self.problems.push(problem.note(format!("try: {}", forms.join(" or "))));
            return self.ignored(args.unwrap_or_default());
        }
        let meaning = self.meaning(name);
        self.uses(name);
        match (meaning, args) {
            (Some(Meaning::Type(id)), Some(args)) if self.is_sealed(on, id) => {
                if let (true, Some(Meaning::Function(maker))) = (id == self.world.known.pool, self.world.names[0].get("make_pool").copied()) {
                    return self.call_function(span, maker, None, args, wanted);
                }
                self.report(span, "only Pool.place makes a Ref");
                self.ignored(args)
            }
            (Some(Meaning::Type(id)), Some(args)) => self.make(span, id, args, wanted),
            (Some(Meaning::Error(id)), args) => {
                let params = self.error_params(id);
                let fields = self.values(span, name, &params, args.unwrap_or_default(), None);
                Value::new(Kind::Error { error: id, fields }, Type::Error(id), span)
            }
            (Some(Meaning::Function(id)), Some(args)) => self.call_function(span, id, None, args, wanted),
            (Some(Meaning::Function(id)), None) if matches!(wants, Some(Type::Function(_))) => self.function_value(span, id, wanted),
            (Some(meaning), _) => {
                let what = self.what(meaning);
                let takes = if let Meaning::Function(id) = meaning { self.takes_children(id) } else { false };
                self.report(on, if takes { format!("{name} needs a block that says what it shows inside") } else { format!("{name} is {what}, so it needs its values in parentheses") });
                Value::wrong(span)
            }
            (None, args) if self.is_short_access(on, name) => self.ignored(args.unwrap_or_default()),
            (None, args) => {
                let what = if args.is_some() { "function, type or case" } else { "case" };
                let mut known: Vec<&str> = self.world.cases[self.file].keys().map(String::as_str).collect();
                if args.is_some() {
                    known.extend(self.world.names[self.file].iter().filter(|(name, _)| is_capital(name)).map(|(name, _)| name.as_str()));
                }
                known.sort_unstable();
                let problem = Problem::new(on, format!("there is no {what} called {name}")).suggest(name, known);
                self.problems.push(problem);
                self.ignored(args.unwrap_or_default())
            }
        }
    }

    /// The type that code before a dot names, if it names one.
    pub(super) fn type_named(&self, tree: &tree::Expr) -> Option<TypeId> {
        match &tree.kind {
            ExprKind::Name(name) if is_capital(name) => match self.meaning(name) {
                Some(Meaning::Type(id)) => Some(id),
                _ => None,
            },
            _ => self.behind_system(tree).and_then(|name| self.kind_of_access(&name.text)),
        }
    }

    /// What code names in `system`, if it names something there.
    // @spec ACCESS-001
    pub(super) fn behind_system<'t>(&self, tree: &'t tree::Expr) -> Option<&'t Name> {
        match &tree.kind {
            ExprKind::Field { on, name } if self.is_system(on) => Some(name),
            _ => None,
        }
    }

    pub(super) fn is_system(&self, tree: &tree::Expr) -> bool {
        matches!(&tree.kind, ExprKind::Name(name) if name == SYSTEM) && self.world.is_own(self.file)
    }

    /// A function that belongs to a basic type, such as `Int.read`.
    pub(super) fn of_basic(&self, tree: &tree::Expr, name: &Name) -> Option<FunctionId> {
        let ExprKind::Name(owner) = &tree.kind else { return None };
        let found = self.world.methods.get(&(format!("{owner}."), name.text.clone())).filter(|_| self.meaning(owner).is_none());
        found.and_then(|found| found.first().copied())
    }

    /// `Type.name`: one of its cases, or a function that belongs to it.
    pub(super) fn of_type(&mut self, span: Span, id: TypeId, name: &Name, args: Option<&'a [Arg]>, wanted: Option<&Type>) -> Value {
        let owner = self.world.types[id].name.clone();
        self.uses(&owner);
        if let Some(case) = self.world.cases(id).iter().position(|case| case.name == name.text) {
            return self.case(span, id, case, args, wanted);
        }
        // `Json.read` reads a text, or a part of one that is read already.
        let from = args.is_some_and(|args| args.iter().any(|arg| arg.name.as_ref().is_some_and(|name| name.text == "from")));
        let word = if id == self.world.known.json && name.text == "read" && from { "read_part" } else { &name.text };
        let home = self.world.types[id].file;
        let its = format!("{}.", owner_in(self.world.renamed(self.file, home).unwrap_or(home), &self.world.types[id].name));
        let of_type = self.world.methods.get(&(its.clone(), word.to_string())).and_then(|found| found.first().copied());
        let mock = self.world.names[0].get(&format!("mock_{}", owner.to_lowercase())).copied();
        if let (true, "mock", Some(Meaning::Function(id)), Some(args)) = (self.is_access(id), name.text.as_str(), mock, args) {
            if !self.in_test() {
                self.report(span, format!("only a test has mocks. Code is given its {SYSTEM}.{owner} by whoever calls it"));
            }
            return self.call_function(span, id, None, args, wanted);
        }
        if let ("mock", None, Some(args), false) = (name.text.as_str(), of_type, args, self.is_access(id)) {
            return self.made_for_test(span, id, &owner, args);
        }
        if let Some(function) = of_type {
            let bare = self.world.functions[function].tree.of.as_ref().is_some_and(|(_, bare)| *bare);
            if bare != args.is_none() {
                self.report(span, if bare { format!("{} is read, not called, so it has no parentheses", name.text) } else { format!("{} is a function, so it needs parentheses", name.text) });
            }
            return self.call_function(span, function, None, args.unwrap_or_default(), wanted);
        }
        let mut known: Vec<String> = self.world.cases(id).iter().map(|case| case.name.clone()).collect();
        let what = if known.is_empty() { "has nothing" } else { "has no case" };
        known.extend(self.world.methods.keys().filter(|(of, _)| *of == its).map(|(_, name)| name.clone()));
        known.sort();
        let owner = self.world.name(&Type::Made(id, vec![]));
        let problem = Problem::new(span, format!("{owner} {what} called {}", name.text)).suggest(&name.text, known.iter().map(String::as_str));
        self.problems.push(problem);
        self.ignored(args.unwrap_or_default())
    }

    /// `Order.mock(id: ...)`: data with plain values for the fields that are not given.
    // @spec TESTLIB-001, TESTLIB-002
    pub(super) fn made_for_test(&mut self, span: Span, id: TypeId, owner: &str, args: &'a [Arg]) -> Value {
        if self.world.trees[self.file].tests_of.is_none() {
            self.report(span, format!("{owner}.mock is only for a tests file"));
            return self.ignored(args);
        }
        let inside = self.fresh_type(span, id, owner);
        let of = Type::Made(id, inside.clone());
        if let Some(why) = self.world.broken(&of, Promise::Data) {
            self.report(span, format!("mock makes only data, and {why}"));
            return self.ignored(args);
        }
        let fields = if let TypeKind::Record(_) = self.world.types[id].kind { self.world.fields(id, &inside).unwrap_or_default() } else { vec![] };
        let unknown = args.iter().filter_map(|arg| arg.name.as_ref()).find(|name| fields.iter().all(|field| field.name != name.text));
        if let Some(name) = unknown {
            let problem = Problem::new(name.span, format!("{owner} has no {}", name.text));
            self.problems.push(problem.suggest(&name.text, fields.iter().map(|field| field.name.as_str())));
            return self.ignored(args);
        }
        let params: Vec<ParamInfo> = as_params(fields).into_iter().map(|param| ParamInfo { start: Some(Value::wrong(span)), ..param }).collect();
        let given = self.values(span, &format!("{owner}.mock"), &params, args, None);
        let given = given.into_iter().map(|value| Some(value).filter(|value| !matches!(value.kind, Kind::Wrong))).collect();
        Value::new(Kind::MadeUp(given), of, span)
    }

    /// Reports a `test fn` used by code that is no test.
    // @spec TEST-004
    pub fn only_in_tests(&mut self, span: Span, id: FunctionId) {
        if self.world.functions[id].tree.test && !self.in_test() {
            let name = self.world.functions[id].name.clone();
            self.report(span, format!("only a test or a test fn calls {name}"));
        }
    }

    // @spec STR-050
    pub fn in_test(&self) -> bool {
        let mut place = &self.place;
        while let Some(outer) = &place.outer {
            place = outer;
        }
        matches!(place.kind, PlaceKind::Test | PlaceKind::Mock)
    }
}
