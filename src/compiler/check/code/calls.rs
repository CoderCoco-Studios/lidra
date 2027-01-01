//! Checks calls, the making of records and cases, and what stands after a dot.

use crate::compiler::check::types::agree::is_literal;
use crate::compiler::check::checker::{home, promise, Checker, Place, PlaceKind};
use crate::compiler::check::declare::owner_in;
use crate::compiler::ast::guesses;
use crate::compiler::ast::problem::{quote, Problem};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, Arg, Exits, ExprKind, Name, Role, SYSTEM};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

mod capital;
pub(crate) mod exits;
mod given;
mod making;
mod methods;
mod running;

/// What a call gives, and what its place wants.
type Hint<'h> = Option<(&'h Type, &'h Type)>;

/// What a screen may be given beside the app, and its type.
const BESIDE: [(&str, &str); 4] = [("theme", "Theme"), ("net", "Network"), ("opened", "Text"), ("record", "Did")];

/// What to do instead of calling `main`.
// @spec TOOL-019
pub const MAIN_CALLED: &str = "try: move what main does to a function that both can call";

impl<'a> Checker<'a> {
    pub fn call(&mut self, tree: &'a tree::Expr, on: &'a tree::Expr, args: &'a [Arg], wanted: Option<&Type>) -> Value {
        let span = tree.span;
        match &on.kind {
            ExprKind::Name(name) if is_capital(name) => self.capital_call(span, on.span, name, args, wanted),
            ExprKind::Name(name) => {
                if let Some(value) = self.local_value(on.span, name) {
                    return self.call_value(span, on.span, value, args, wanted);
                }
                if let Some(id) = self.own_action(name) {
                    return self.call_function(span, id, None, args, wanted);
                }
                match self.meaning(name) {
                    Some(Meaning::Function(_)) if name == "main" => {
                        self.problems.push(self.calls_main(span));
                        self.ignored(args)
                    }
                    Some(Meaning::Function(id)) => {
                        self.uses(name);
                        self.call_function(span, id, None, args, wanted)
                    }
                    _ if self.no_value_yet(on.span, name) => self.ignored(args),
                    _ => {
                        let known = self.known_names();
                        let problem = Problem::new(on.span, format!("there is no function called {name}")).suggest(name, known.iter().map(String::as_str));
                        self.problems.push(problem);
                        self.ignored(args)
                    }
                }
            }
            ExprKind::Field { on: owner, name } if self.is_main(owner) => self.start_main(span, name, args),
            ExprKind::Field { on: owner, name } if self.is_system(owner) && name.text == "exit" => self.exit(span, args),
            ExprKind::Field { on: owner, name } if self.is_system(owner) => {
                self.only_named(span, name);
                self.ignored(args)
            }
            ExprKind::Field { on: owner, name } => {
                if let Some(id) = self.of_basic(owner, name) {
                    return self.call_function(span, id, None, args, wanted);
                }
                if let Some(id) = self.type_named(owner) {
                    return self.of_type(span, id, name, Some(args), wanted);
                }
                let owner_value = self.expr(owner, None);
                self.method(span, owner_value, name, args, wanted)
            }
            _ => {
                let value = self.expr(on, None);
                self.call_value(span, on.span, value, args, wanted)
            }
        }
    }

    pub fn calls_main(&self, span: Span) -> Problem {
        let note = if self.in_test() && self.world.trees[self.file].home.is_some() { "try: main.start(), which runs the whole program beside the test" } else { MAIN_CALLED };
        Problem::new(span, "only Lidra itself calls main").note(note)
    }

    fn is_main(&self, tree: &tree::Expr) -> bool {
        matches!(&tree.kind, ExprKind::Name(name) if name == "main") && matches!(self.meaning("main"), Some(Meaning::Function(_)))
    }

    /// `main.start(...)`: the whole program, with an empty mock of what it is not given.
    // @spec TEST-004, TEST-020
    fn start_main(&mut self, span: Span, name: &Name, args: &'a [Arg]) -> Value {
        if name.text != "start" {
            self.report(name.span, format!("main has no {}. A test runs the whole program with main.start(...)", name.text));
            return self.ignored(args);
        }
        if !self.in_test() || self.world.trees[self.file].home.is_none() {
            let file = &self.world.files.0[self.file].name;
            let beside = crate::tests_beside(file);
            self.problems.push(Problem::new(span, "only a tests file starts main").note(format!("try: a test in {beside}")));
            return self.ignored(args);
        }
        let Some(Meaning::Function(id)) = self.meaning("main") else { return Value::wrong(span) };
        self.place.calls.insert(id);
        let params: Vec<ParamInfo> = self.world.functions[id].params.iter().map(|param| ParamInfo { start: Some(Value::wrong(span)), ..param.clone() }).collect();
        let given = self.values(span, "main", &params, args, None);
        let given = given.into_iter().map(|value| Some(value).filter(|value| !matches!(value.kind, Kind::Wrong))).collect();
        Value::new(Kind::Start(given), self.core_type("Program"), span)
    }

    /// Checks the values of a call that is already known to be wrong.
    pub fn ignored(&mut self, args: &'a [Arg]) -> Value {
        self.place.unsure = true;
        for arg in args {
            // A function here would only complain that nothing asks for one.
            let names_one = matches!(&arg.value.kind, ExprKind::Name(name) if matches!(self.world.names[self.file].get(name), Some(Meaning::Function(_))));
            if !names_one && !matches!(arg.value.kind, ExprKind::Function { .. }) {
                self.expr(if let ExprKind::Shared(value) = &arg.value.kind { value } else { &arg.value }, None);
            }
        }
        Value::wrong(args.first().map_or(Span::default(), |arg| arg.value.span))
    }

    // @spec EXPR-084, EXPR-085
    fn call_value(&mut self, span: Span, on: Span, value: Value, args: &'a [Arg], wanted: Option<&Type>) -> Value {
        let of = self.settled(&value.of);
        let what = self.written(on);
        let Type::Function(function) = &of else {
            if of.is_value() {
                let of = self.world.a(&of);
                self.report(span, format!("{what} is {of}, so it cannot be called"));
            }
            return self.ignored(args);
        };
        let params: Vec<ParamInfo> = function.params.iter().map(|(name, of)| ParamInfo { name: name.clone(), of: of.clone(), start: None, loose: false, choices: vec![] }).collect();
        let args = self.values(span, &what, &params, args, wanted.map(|wanted| (&function.result, wanted)));
        self.can_fail(span, &function.fails);
        Value::new(Kind::CallValue { function: Box::new(value), args }, function.result.clone(), span)
    }

    // @spec LANG-021, DATA-030, DATA-041, APP-012, APP-013, STR-023
    pub fn call_function(&mut self, span: Span, id: FunctionId, on: Option<Value>, args: &'a [Arg], wanted: Option<&Type>) -> Value {
        self.only_in_tests(span, id);
        let before = self.problems.len();
        let mut value = self.called(span, id, on, args, wanted);
        if let (Kind::Call { args, .. }, true) = (&mut value.kind, self.file > 0 && self.world.names[0].get("saved") == Some(&Meaning::Function(id))) {
            let name = args.pop().unwrap_or_else(|| Value::wrong(span));
            return self.saved(span, name);
        }
        let info = &self.world.functions[id];
        let (info_file, info_span) = (info.file, info.tree.body.span);
        let goal = self.world.goal_of(info.file, &info.tree.name);
        if info.file != self.file && !(info.tree.keeps.is_empty() && goal.is_empty()) {
            // The rule is in another file, so whoever misuses this cannot see it here.
            let (from, keeps) = (info.file, &info.tree.keeps);
            let reasons = keeps.iter().filter_map(|name| promise(self.world.trees, from, &name.text)).map(|(_, promise)| self.world.promise(promise));
            let reasons: Vec<String> = goal.into_iter().chain(reasons).collect();
            self.because(before, &reasons);
        }
        // @spec IMP-017
        if let Some(library) = &self.world.trees[info_file].library {
            // @spec CLIB-037
            if library.language == "c" && self.problems[before..].iter().any(|problem| problem.says("takes a function that cannot fail")) {
                let file = crate::shared::names::typings_file("c", &library.name);
                self.because(before, &[format!("its import says unsafe, so nothing can stop {} when that fails. Handle the failure inside it, or say in {file} what C gets then: fails if, after what the function gives", library.name)]);
            }
            let shape = self.world.files.written(info_span);
            self.because(before, &[format!("its shape: {shape}")]);
            self.other_form(before, info_file, &shape, args);
        }
        value
    }

    /// Shows another form of a library's function that a wrong call may have meant.
    // @spec IMP-044
    fn other_form(&mut self, before: usize, file: usize, shape: &str, args: &[Arg]) {
        let head = shape.trim_start_matches("fn ").split(['(', '<', ' ']).next().unwrap_or_default();
        let (on, name) = head.rsplit_once('.').unwrap_or(("", head));
        let fits = |form: &&crate::compiler::ast::tree::Form| {
            let named: Vec<&str> = args.iter().filter_map(|arg| arg.name.as_ref().map(|name| name.text.as_str())).collect();
            form.of == (on.trim_end_matches('.').to_string(), name.to_string()) && (form.needed..=form.inputs.len()).contains(&args.len()) && named.iter().all(|name| form.inputs.iter().any(|input| input == name))
        };
        let found: Vec<&crate::compiler::ast::tree::Form> = self.world.trees[file].forms.iter().filter(fits).take(3).collect();
        let Some(first) = found.first() else { return };
        let import = if on.is_empty() { format!(", import {} too,", first.name) } else { String::new() };
        let mut says: Vec<String> = found.iter().map(|form| format!("another form: {}", form.line)).collect();
        says.push(format!("try: write that line in {}{import} and call it here", first.file));
        self.because(before, &says);
    }

    fn called(&mut self, span: Span, id: FunctionId, on: Option<Value>, args: &'a [Arg], wanted: Option<&Type>) -> Value {
        self.place.calls.insert(id);
        if self.file > 0 && self.world.functions[id].file == 0 {
            self.place.meets.push((span, id));
        }
        (0..self.world.functions[id].tree.params.len()).for_each(|at| self.param_start(id, at));
        let (generics, fill) = self.fresh_fill(id);
        let info = &self.world.functions[id];
        // @spec GLUE-022
        let sorts = || info.name.rsplit('.').next().is_some_and(|name| name.split('_').any(|word| word.starts_with("sort")));
        if self.world.trees[info.file].library.is_some() && sorts() && info.tree.params.iter().any(|param| param.kind.as_ref().and_then(crate::compiler::ast::reader::typings::function_in).is_some()) {
            self.sorts.push((span, info.name.clone()));
        }
        let (name, role, tree, info_file) = (info.name.clone(), info.tree.role, info.tree, info.file);
        let mut params: Vec<ParamInfo> = info.params.iter().map(|param| ParamInfo { of: fill.of_type(&param.of), ..param.clone() }).collect();
        let (result, fails) = (fill.of_type(&info.result), fill.of_fails(&info.fails));
        self.place.unsure |= fails.len() < tree.fails.len();
        if info_file == 0 && role == Role::View {
            self.used_of_screens(&name, args, span);
        }
        if tree.brought.is_some() {
            self.used_brought(span);
        }
        let children = self.children_of(span, id, &mut params, args);
        let mut given = Vec::new();
        if let Some(on) = on {
            let first = params.remove(0);
            let fitted = self.fit(on, &first.of).unwrap_or_else(|on| {
                let of = self.a(&on.of);
                self.report(span, format!("{of} cannot {name}"));
                on
            });
            given.push(fitted);
        }
        let hint = wanted.filter(|_| result.is_value()).map(|wanted| (&result, wanted));
        let shown = match name.strip_prefix("make_").filter(|_| info_file == 0) {
            // `Queue(5)` calls `make_queue`.
            Some(made) => made[..1].to_uppercase() + &made[1..],
            None if info_file == 0 && name.starts_with("mock_") => "mock".into(),
            None if tree.on.is_some() => format!(".{name}"),
            None if tree.of.is_some() => format!("{}.{name}", tree.of.as_ref().map_or("", |(of, _)| of)),
            None => name.clone(),
        };
        given.extend(self.values(span, &shown, &params, args, hint));
        given.extend(children);
        if info_file == 0 && args.iter().any(|arg| arg.name.as_ref().is_some_and(|name| name.text == "as")) {
            let of = if name == "read" { self.settled(&result) } else { self.settled(&given[0].of) };
            if let Some(form) = given.last() {
                self.form(&form.clone(), &of, name == "read");
            }
        }
        self.know_fails(&fill);
        self.ask(span, id, &fill);
        if role == Role::Action {
            if self.world.functions[id].view.is_some() {
                return self.bound(span, id, given);
            }
            if self.place.kind == PlaceKind::Action && self.place.view.is_none() {
                self.report(span, format!("an action cannot call another action: {name}"));
            }
            return Value::new(Kind::Case { case: self.action_case(id), fields: given }, self.action(), span);
        }
        // The only values that can make `quotient` and `remainder` fail are zeros.
        let by_zero = Fails::from([Fail::Known(self.world.known.divide_by_zero)]);
        let safe = tree.native.is_some() && fails == by_zero && given.last().is_some_and(|by| self.not_zero(by));
        if !safe {
            self.can_fail(span, &fails);
        }
        self.may_exit(span, id);
        Value::new(Kind::Call { function: id, generics, args: given, safe }, result, span)
    }

    // ---- Names with a capital ----

    // ---- After a dot ----

    /// Whether a place is in the program's own files, not in Lidra's or a typings file.
    /// Whether a program may not look inside a type of the library.
    // @spec PTR-020, PTR-025
    pub fn is_sealed(&self, at: Span, id: TypeId) -> bool {
        [self.world.known.pool, self.world.known.reference].contains(&id) && self.is_program(at)
    }

    fn is_program(&self, at: Span) -> bool {
        let file = at.file as usize;
        file > 0 && self.world.trees[file].library.is_none()
    }

    /// Something in `system` that stands where a value does.
    // @spec ACCESS-002
    fn only_named(&mut self, span: Span, name: &Name) -> Value {
        if name.text == "exit" {
            self.report(span, "system.exit needs the code that the program ends with, such as system.exit(2)");
        } else if self.kind_of_access(&name.text).is_some() {
            self.report(span, format!("{SYSTEM}.{} is a kind of access, and only main is given one", name.text));
        } else {
            self.not_in_system(name.span, &name.text);
        }
        Value::wrong(span)
    }

    // @spec DATA-001, DATA-002, TYPE-021
    pub fn field(&mut self, tree: &'a tree::Expr, on: &'a tree::Expr, name: &Name, wanted: Option<&Type>) -> Value {
        let span = tree.span;
        if self.is_system(on) {
            return self.only_named(span, name);
        }
        if let Some(id) = self.type_named(on) {
            return self.of_type(span, id, name, None, wanted);
        }
        let on = self.expr(on, None);
        let of = self.settled(&on.of);
        let word = name.text.as_str();
        match &of {
            Type::Wrong | Type::Never => return Value::wrong(span),
            // @spec TYPING-021
            Type::Made(id, _) if self.world.is_any(*id) && self.is_program(name.span) => {
                let code = self.world.files.written(on.span);
                self.problems.push(Problem::new(name.span, "nobody knows yet what this Any is").note(format!("try: const {word}: Text = try Any.read({code})")));
                return Value::wrong(span);
            }
            Type::Made(id, _) if self.world.is_held(*id) && word == "it" && self.is_program(name.span) => {
                let what = self.world.a(&of);
                self.report(name.span, format!("{what} has no it"));
                return Value::wrong(span);
            }
            Type::Made(id, _) if self.world.mock_of(*id).is_some() => return self.state_of_mock(span, on, name),
            Type::Made(id, _) if self.is_sealed(name.span, *id) && !(*id == self.world.known.pool && word == "count") => {}
            Type::Made(id, inside) => {
                if let Some(fields) = self.world.fields(*id, inside).filter(|fields| fields.iter().any(|field| field.name == word) || self.library(&of, word).is_none()) {
                    let Some(index) = fields.iter().position(|field| field.name == word) else {
                        self.no_field(name, &of, &fields);
                        return Value::wrong(span);
                    };
                    return Value::new(Kind::Field(Box::new(on), index), fields[index].of.clone(), span);
                }
                if let (TypeKind::Named(base), "value") = (&self.world.types[*id].kind, word) {
                    let base = base.clone();
                    return Value::new(Kind::Unwrap(Box::new(on)), base, span);
                }
            }
            // @spec REUSE-010
            Type::Generic(id) if !self.world.generics[*id].parts.is_empty() => {
                let fields = self.world.part_fields(*id);
                if let Some(index) = fields.iter().position(|field| field.name == word) {
                    return Value::new(Kind::Field(Box::new(on), index), fields[index].of.clone(), span);
                }
                self.no_field(name, &of, &fields);
                return Value::wrong(span);
            }
            Type::Error(_) | Type::AnyError if word == "message" => return Value::new(Kind::Message(Box::new(on)), Type::Text, span),
            Type::Error(id) => {
                if let Some(index) = self.world.errors[*id].fields.iter().position(|field| field.name == word) {
                    let of = self.world.errors[*id].fields[index].of.clone();
                    return Value::new(Kind::ErrorField(Box::new(on), index), of, span);
                }
            }
            Type::Text if word == "length" => {
                self.report(name.span, "a Text has no length, because languages count it differently. Use characters.count for what a reader sees, or bytes.count");
                return Value::wrong(span);
            }
            _ => {}
        }
        if let Some(id) = self.library(&of, word) {
            if self.world.functions[id].tree.on.as_ref().is_some_and(|(_, bare)| !*bare) {
                self.report(span, format!("{word} is a function, so it needs parentheses"));
                return Value::wrong(span);
            }
            return self.call_function(span, id, Some(on), &[], wanted);
        }
        let what = self.world.a(&of);
        let problem = self.instead(Problem::new(name.span, format!("{what} has no {word}")), &of, word);
        self.problems.push(problem);
        Value::wrong(span)
    }
}

/// Whether code says itself that something may be missing.
fn names_option(tree: &tree::Expr) -> bool {
    match &tree.kind {
        ExprKind::Name(name) => name == "None",
        ExprKind::Call { on, .. } => matches!(&on.kind, ExprKind::Name(name) if name == "Some"),
        _ => false,
    }
}

fn is_capital(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_uppercase())
}

fn as_params(fields: Vec<Field>) -> Vec<ParamInfo> {
    fields.into_iter().map(|field| ParamInfo { name: field.name, of: field.of, start: None, loose: false, choices: vec![] }).collect()
}
