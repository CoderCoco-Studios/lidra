//! Checks what stands in for something else in a test: mocks of services and
//! libraries, and functions that are swapped.
//!
//! A mock is a record of one part, a `MockOf`, which holds its states where every
//! copy of it sees the same ones, and the `Service` that a mock `Network` asks.

use crate::compiler::check::checker::{Checker, PlaceKind};
use crate::compiler::ast::problem::Problem;
use crate::compiler::check::tests::stands::Stand;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, Arg, Library, Mocks, Name, Role, SaysKind, Swapped};
use crate::compiler::check::typed::*;
use crate::compiler::check::screens::views::HIDDEN;
use crate::compiler::check::world::*;

/// A function that a test swaps, and where.
pub struct Swap {
    pub id: FunctionId,
    pub span: Span,
    /// The `test fn` that holds this, or none in a test itself.
    pub by: Option<FunctionId>,
    /// The file and name of the rule or choice that the test proves.
    pub proves: Option<(usize, String)>,
}

/// A library that a test swaps, and where.
pub struct LibrarySwap<'a> {
    pub library: &'a Library,
    pub span: Span,
    pub by: Option<FunctionId>,
    /// The place among all tests of the one that holds this, if no `test fn` does.
    pub within: usize,
    pub proves: Option<(usize, String)>,
}

impl<'a> Checker<'a> {
    // ---- What is declared ----

    /// Makes the types of the mocks in one file.
    pub fn declare_mocks(&mut self, file: usize) {
        for mock in 0..self.world.mocks.len() {
            let info = &self.world.mocks[mock];
            if info.file != file {
                continue;
            }
            let (tree, of, state) = (info.tree, info.of, info.state);
            let fields = tree.states.iter().map(|state| Field { name: state.name.text.clone(), of: self.type_of(&state.kind) }).collect();
            self.world.types[state].kind = TypeKind::Record(fields);
            let whole = self.mock_type("MockOf", mock);
            self.world.types[of].kind = TypeKind::Record(vec![Field { name: HIDDEN.into(), of: whole }]);
        }
    }

    /// A type of Lidra's library around the states of a mock.
    fn mock_type(&self, name: &str, mock: usize) -> Type {
        let Type::Made(id, _) = self.core_type(name) else { return Type::Wrong };
        Type::Made(id, vec![Type::Made(self.world.mocks[mock].state, vec![])])
    }

    /// Where a mock keeps its states.
    pub fn kept_by(&self, mock: usize) -> Type {
        self.mock_type("Locked", mock)
    }

    /// Checks the first lines of each mock, and what its states start as.
    // @spec TEST-030, TEST-031
    pub fn mock_heads(&mut self) {
        for mock in 0..self.world.mocks.len() {
            let info = &self.world.mocks[mock];
            let (tree, state, actions) = (info.tree, info.state, info.actions.clone());
            self.file = info.file;
            let fields = self.world.fields(state, &[]).unwrap_or_default();
            let mut start = Vec::new();
            for (at, (state, field)) in tree.states.iter().zip(&fields).enumerate() {
                self.case_of("a state", &state.name, false);
                if tree.states[..at].iter().any(|earlier| earlier.name.text == state.name.text) {
                    self.report(state.name.span, format!("there is already a state called {}", state.name.text));
                }
                self.only_data(state.name.span, "a state", &field.of);
                start.push(self.start_value(&state.name, &state.start, &field.of, vec![]));
            }
            self.world.mocks[mock].start = start;
            for (at, action) in tree.actions.iter().enumerate() {
                let name = |action: &tree::MockAction| (action.owner.as_ref().map(|owner| owner.text.clone()), action.function.name.text.clone());
                if tree.actions[..at].iter().any(|earlier| name(earlier) == name(action)) {
                    self.report(action.function.name.span, format!("{} already has an action called {}", tree.name.text, action.function.name.text));
                }
            }
            match &tree.of {
                Mocks::Service { at, .. } => self.service_head(tree, at, &actions),
                Mocks::Library { library, span } => self.world.mocks[mock].does = self.library_head(tree, library, *span, &actions),
            }
        }
    }

    fn service_head(&mut self, tree: &'a tree::Mock, at: &'a tree::Words, actions: &[FunctionId]) {
        if at.plain().is_none_or(|at| !at.starts_with("https://") && !at.starts_with("http://")) {
            self.report(at.span, "a service's address starts with https:// or http://");
        }
        let (request, answer) = (self.core_type("Request"), self.core_type("Answer"));
        let mut fits = false;
        for (action, id) in tree.actions.iter().zip(actions) {
            let info = &self.world.functions[*id];
            let shape = info.params.len() == 2 && info.params[1].of == request && info.result == answer && action.owner.is_none();
            if info.name == "answer" {
                fits = shape;
            } else {
                self.report(action.function.name.span, "a mock service has one action, answer. What answer needs beside it is a fn");
            }
        }
        if !fits {
            self.report(tree.name.span, format!("{} needs action answer(request: Request) -> Answer", tree.name.text));
        }
    }

    /// Holds each action of a mock to the library's typings.
    // @spec TEST-050
    fn library_head(&mut self, tree: &'a tree::Mock, library: &'a Library, span: Span, actions: &[FunctionId]) -> Vec<(FunctionId, Option<FunctionId>)> {
        let known = self.world.trees.iter().position(|other| other.library.as_ref() == Some(library) && other.renamed.is_none());
        let Some(typings) = known else {
            self.report(span, format!("nothing here imports {} \"{}\", so there is nothing to mock", library.language, library.name));
            return vec![];
        };
        let all: Vec<FunctionId> = (0..self.world.functions.len()).filter(|id| self.world.functions[*id].file == typings).collect();
        let mut does = Vec::new();
        for (action, id) in tree.actions.iter().zip(actions) {
            let name = action.owner.as_ref().map_or(String::new(), |owner| format!("{}.", owner.text)) + &action.function.name.text;
            let Some(real) = all.iter().copied().find(|real| self.name_there(*real) == name) else {
                let problem = Problem::new(action.function.name.span, format!("the typings of {} have no {name}", library.name));
                self.problems.push(problem.suggest(&name, all.iter().map(|real| self.name_there(*real)).collect::<Vec<_>>().iter().map(String::as_str)));
                continue;
            };
            let (theirs, ours) = (&self.world.functions[real], &self.world.functions[*id]);
            let taken = &theirs.params[usize::from(theirs.tree.on.is_some())..];
            let params = taken.len() == ours.params.len() - 1 && taken.iter().zip(&ours.params[1..]).all(|(theirs, ours)| (theirs.name == ours.name || ours.name == "_") && self.stands_for(&theirs.of, &ours.of));
            let result = if self.stays(&theirs.result) { ours.result == Type::Nothing } else { self.is_any(&theirs.result) || self.stands_for(&theirs.result, &ours.result) };
            let shape = self.world.files.written(theirs.tree.body.span);
            // What crosses to a mock and back is data, whatever a library may take.
            let odd = ours.params[1..].iter().map(|param| &param.of).chain([&ours.result]).filter(|of| **of != Type::Nothing).find_map(|of| self.not_told(of));
            if !params || !result {
                let mut problem = Problem::new(action.function.name.span, format!("{name} is not as {} has it", library.name)).note(format!("its shape: {shape}"));
                if self.stays(&self.world.functions[real].result) {
                    problem = problem.note("what stays in the library is made by the mock itself, so the action gives nothing");
                }
                self.problems.push(problem);
            } else if let Some(why) = odd {
                self.report(action.function.name.span, format!("an action takes and gives only data, functions and what stays in the library, and {why}"));
            } else {
                does.push((real, Some(*id)));
            }
        }
        for real in all {
            if self.stays(&self.world.functions[real].result) && !does.iter().any(|(known, _)| *known == real) {
                does.push((real, None));
            }
        }
        does
    }

    /// What the typings call a function: `send`, `Mail.send`, or `Mail`, which makes one.
    fn name_there(&self, id: FunctionId) -> String {
        let tree = self.world.functions[id].tree;
        match (&tree.on, &tree.of) {
            (Some((tree::TypeRef { kind: tree::TypeRefKind::Named { name, .. }, .. }, _)), _) => format!("{name}.{}", tree.name.text),
            // A class of JavaScript is made by calling its name.
            (_, Some((owner, _))) if tree.name.text == "new" && self.world.trees[self.world.functions[id].file].library.as_ref().is_some_and(|of| of.language == "js") => owner.clone(),
            (_, Some((owner, _))) => format!("{owner}.{}", tree.name.text),
            _ => tree.name.text.clone(),
        }
    }

    /// Whether this is something that stays in a library.
    fn stays(&self, of: &Type) -> bool {
        let of = self.world.inside(of, self.world.known.option).map_or(of, |inside| &inside[0]);
        let Type::Made(id, _) = of else { return false };
        let info = &self.world.types[*id];
        self.world.trees[info.file].library.is_some() && matches!(&info.kind, TypeKind::Record(fields) if matches!(&fields[..], [Field { of, .. }] if *of == self.core_type("Held") || *of == self.core_type("CHeld")))
    }

    fn is_any(&self, of: &Type) -> bool {
        *of == self.core_type("Any")
    }

    /// Whether an action may say this where the typings say that. An `Any` there, or a
    /// type that each call says, may be anything here.
    fn stands_for(&self, theirs: &Type, ours: &Type) -> bool {
        match (theirs, ours) {
            (Type::Wrong, _) | (_, Type::Wrong) => true,
            (Type::Generic(_), _) => *ours != Type::Nothing,
            (Type::Made(a, theirs), Type::Made(b, ours)) => a == b && theirs.iter().zip(ours).all(|(theirs, ours)| self.stands_for(theirs, ours)),
            (Type::Function(theirs), Type::Function(ours)) => theirs.params.len() == ours.params.len() && ours.fails.is_empty() && theirs.params.iter().zip(&ours.params).all(|(theirs, ours)| self.stands_for(&theirs.1, &ours.1)) && self.stands_for(&theirs.result, &ours.result),
            _ => theirs == ours,
        }
    }

    /// Why something cannot be told to a mock, or by one.
    fn not_told(&self, of: &Type) -> Option<String> {
        let of = self.world.inside(of, self.world.known.option).map_or(of, |inside| &inside[0]);
        match of {
            _ if self.stays(of) => None,
            Type::Function(function) => function.params.iter().map(|(_, of)| of).chain([&function.result]).filter(|of| **of != Type::Nothing).find_map(|of| self.world.broken(of, Promise::Data)),
            _ => self.world.broken(of, Promise::Data),
        }
    }

    /// Something that the program gave to a library, for the mock of it.
    fn told(&mut self, given: &Value, at: usize, of: &Type, span: Span) -> Value {
        let place = Value::new(Kind::Number(at.to_string()), Type::INT, span);
        let option = self.world.inside(of, self.world.known.option).map(|inside| inside[0].clone());
        if let Some(inside) = option.filter(|inside| self.stays(inside) || matches!(inside, Type::Function(_))) {
            let some = self.told(given, at, &inside, span);
            let test = self.core("stand_has", vec![given.clone(), place], span);
            let body = |case, fields| Body { lines: vec![Line { span, kind: LineKind::Value(Value::new(Kind::Case { case, fields }, of.clone(), span)) }] };
            return Value::new(Kind::If { test: Box::new(test), then: body(1, vec![some]), other: Some(body(0, vec![])) }, of.clone(), span);
        }
        if let Type::Function(function) = of {
            return self.lent_back(given, place, function, span);
        }
        if self.stays(of) {
            return self.made_up(of, span);
        }
        match self.world.inside(of, self.world.known.option).map(<[Type]>::to_vec) {
            Some(inside) => self.core_with("stand_maybe", &inside, vec![given.clone(), place], span),
            None => self.core_with("stand_part", std::slice::from_ref(of), vec![given.clone(), place], span),
        }
    }

    /// Stands for something that stays in a library.
    fn made_up(&mut self, of: &Type, span: Span) -> Value {
        let Type::Made(id, _) = of else { return Value::wrong(span) };
        let c = matches!(&self.world.types[*id].kind, TypeKind::Record(fields) if fields[0].of == self.core_type("CHeld"));
        let it = self.core(if c { "c_made_up" } else { "far_made_up" }, vec![], span);
        Value::new(Kind::Record { fields: vec![it], rules: Rules::None }, of.clone(), span)
    }

    /// A function that the program gave to a library, for the mock to call.
    fn lent_back(&mut self, given: &Value, place: Value, function: &FunctionType, span: Span) -> Value {
        let Kind::Local(given) = given.kind else { return Value::wrong(span) };
        let outer = std::mem::take(&mut self.place);
        self.enter(PlaceKind::Value, "");
        self.place.outer = Some(Box::new(outer));
        let params: Vec<LocalId> = function.params.iter().map(|(_, of)| self.hidden(HIDDEN, of.clone(), span)).collect();
        let given = self.taken_in(given);
        let given = self.known_local(given, span);
        let with: Vec<Value> = params.iter().map(|id| self.known_local(*id, span)).collect();
        let with = with.into_iter().map(|value| self.telling(value, span)).collect();
        let with = Value::new(Kind::List(with), self.world.list(Type::Text), span);
        let args = vec![given, place, with];
        let call = if function.result == Type::Nothing { self.core("stand_tells", args, span) } else { self.core_with("stand_calls", std::slice::from_ref(&function.result), args, span) };
        let made = self.close_value(params, function.result.clone(), Body { lines: vec![Line { span, kind: LineKind::Value(call) }] }, span);
        Value { of: Type::Function(function.clone().into()), ..made }
    }

    /// A value as a library would be told it.
    fn telling(&mut self, value: Value, span: Span) -> Value {
        let of = value.of.clone();
        if self.stays(&of) {
            return Value::new(Kind::Text(vec![TextPart::Plain("0".into())]), Type::Text, span);
        }
        self.core_with("far_value", &[of], vec![value], span)
    }

    /// A function that does the work of one of a library's: it is given what the mock
    /// keeps, and what the call gave as JSON, and gives JSON back.
    // @spec TEST-051, TEST-052
    fn stand_in(&mut self, mock: usize, real: FunctionId, action: Option<FunctionId>, span: Span) -> Value {
        let outer = std::mem::take(&mut self.place);
        self.enter(PlaceKind::Value, "");
        self.place.outer = Some(Box::new(outer));
        let kept = self.hidden(HIDDEN, self.kept_by(mock), span);
        let given = self.hidden(HIDDEN, self.world.list(Type::Text), span);
        let text = |text: &str| Value::new(Kind::Text(vec![TextPart::Plain(text.into())]), Type::Text, span);
        let mut lines = Vec::new();
        let result = self.world.functions[real].result.clone();
        let mut gives = text("null");
        if let Some(action) = action {
            let told: Vec<Type> = self.world.functions[action].params[1..].iter().map(|param| param.of.clone()).collect();
            let of = self.world.functions[action].result.clone();
            let mut args = vec![self.known_local(kept, span)];
            let given = self.known_local(given, span);
            for (at, of) in told.iter().enumerate() {
                args.push(self.told(&given, at, of, span));
            }
            self.place.calls.insert(action);
            let call = Value::new(Kind::Call { function: action, generics: vec![], args, safe: false }, of.clone(), span);
            if of == Type::Nothing {
                lines.push(Line { span, kind: LineKind::Value(call) });
            } else {
                gives = self.telling(call, span);
            }
        }
        if self.is_any(&result) {
            gives = self.core("stand_any", vec![gives], span);
        } else if self.stays(&result) {
            gives = text("[0,-1]");
        }
        lines.push(Line { span, kind: LineKind::Value(gives) });
        self.close_value(vec![kept, given], Type::Text, Body { lines }, span)
    }

    /// The first line of each action of a mock: what its states are now.
    // @spec TEST-031
    pub fn starts_with(&mut self, kept: LocalId, state: LocalId, span: Span) -> Line {
        let of = self.place.locals[state].of.clone();
        let kept = self.known_local(kept, span);
        let now = self.library_call(&kept.of.clone(), "value", vec![kept], span);
        Line { span, kind: LineKind::Set(Some(state), Value { of, ..now }) }
    }

    /// A call of a function that Lidra's library has for a type around one other.
    fn library_call(&mut self, on: &Type, name: &str, args: Vec<Value>, span: Span) -> Value {
        let Type::Made(id, inside) = on else { return Value::wrong(span) };
        let owner = self.world.types[*id].name.clone();
        let Some(id) = self.world.methods.get(&(owner, name.to_string())).and_then(|found| found.first()).copied() else { return Value::wrong(span) };
        self.place.calls.insert(id);
        let of = Fill::of(&self.world.functions[id].generics, inside).of_type(&self.world.functions[id].result);
        Value::new(Kind::Call { function: id, generics: inside.clone(), args, safe: false }, of, span)
    }

    // ---- Making and reading one ----

    /// `Bank()`: a mock whose states are as they start.
    // @spec TEST-031
    pub fn make_mock(&mut self, span: Span, mock: usize, args: &'a [Arg]) -> Value {
        let name = &self.world.mocks[mock].tree.name.text;
        if !self.in_test() {
            self.report(span, format!("only a test or a test fn makes {name}, which is a mock"));
        }
        if let Some(arg) = args.first() {
            self.report(arg.value.span, format!("{name}() is given nothing, since its states start as the mock says"));
            return Value::wrong(span);
        }
        self.leans_on(Stand::Mock(mock));
        self.mock_made(span, mock)
    }

    pub fn mock_made(&mut self, span: Span, mock: usize) -> Value {
        let info = &self.world.mocks[mock];
        let (tree, of, state, start, actions) = (info.tree, Type::Made(info.of, vec![]), Type::Made(info.state, vec![]), info.start.clone(), info.actions.clone());
        let name = &tree.name.text;
        let words = |text: String| Value::new(Kind::Text(vec![TextPart::Plain(text)]), Type::Text, span);
        let start = Value::new(Kind::Record { fields: start, rules: Rules::None }, state.clone(), span);
        let answers = actions.iter().find(|id| self.world.functions[**id].name == "answer").copied();
        let made = match (&tree.of, answers) {
            (Mocks::Service { at, .. }, Some(answer)) => {
                self.place.calls.insert(answer);
                let info = &self.world.functions[answer];
                let params = info.params.iter().map(|param| (param.name.clone(), param.of.clone())).collect();
                let kind = Type::Function(FunctionType { params, result: info.result.clone(), fails: Fails::new() }.into());
                let answer = Value::new(Kind::Named(answer, vec![]), kind, span);
                let at = words(at.plain().unwrap_or_default());
                self.core_with("service_of", &[state], vec![start, words(name.clone()), at, answer], span)
            }
            (Mocks::Service { .. }, None) => return Value::wrong(span),
            (Mocks::Library { .. }, _) => {
                let does = self.world.mocks[mock].does.clone();
                let names = does.iter().map(|(real, _)| words(self.name_there(*real))).collect();
                let does: Vec<Value> = does.into_iter().map(|(real, action)| self.stand_in(mock, real, action, span)).collect();
                let names = Value::new(Kind::List(names), self.world.list(Type::Text), span);
                let of = Type::Function(FunctionType { params: vec![("kept".into(), self.kept_by(mock)), ("given".into(), self.world.list(Type::Text))], result: Type::Text, fails: Fails::new() }.into());
                let does = does.into_iter().map(|value| Value { of: of.clone(), ..value }).collect();
                let does = Value::new(Kind::List(does), self.world.list(of), span);
                self.core_with("library_of", &[state], vec![start, words(name.clone()), names, does], span)
            }
        };
        Value::new(Kind::Record { fields: vec![made], rules: Rules::None }, of, span)
    }

    /// Where a mock keeps its states (0), or the service that it is (1).
    pub fn part_of_mock(&self, on: Value, part: usize) -> Value {
        let span = on.span;
        let Type::Made(id, _) = self.settled(&on.of) else { return Value::wrong(span) };
        let Some(mock) = self.world.mock_of(id) else { return Value::wrong(span) };
        let whole = Value::new(Kind::Field(Box::new(on), 0), self.mock_type("MockOf", mock), span);
        let of = if part == 0 { self.kept_by(mock) } else { self.core_type("Service") };
        Value::new(Kind::Field(Box::new(whole), part), of, span)
    }

    /// `bank.paid`: a state of a mock, as it is now.
    // @spec TEST-031
    pub fn state_of_mock(&mut self, span: Span, on: Value, name: &Name) -> Value {
        let of = on.of.clone();
        let Type::Made(id, _) = self.settled(&of) else { return Value::wrong(span) };
        let Some(mock) = self.world.mock_of(id) else { return Value::wrong(span) };
        let state = self.world.mocks[mock].state;
        let fields = self.world.fields(state, &[]).unwrap_or_default();
        let Some(index) = fields.iter().position(|field| field.name == name.text) else {
            let problem = Problem::new(name.span, format!("{} has no state called {}", self.world.types[id].name, name.text));
            self.problems.push(problem.suggest(&name.text, fields.iter().map(|field| field.name.as_str())));
            return Value::wrong(span);
        };
        let kept = self.part_of_mock(on, 0);
        let now = self.library_call(&kept.of.clone(), "value", vec![kept], span);
        Value::new(Kind::Field(Box::new(now), index), fields[index].of.clone(), span)
    }

    // ---- Swapping ----

    /// `swap price with ... "why"`: the functions swapped, each with the new one.
    // @spec TEST-060, TEST-061
    pub fn swap(&mut self, span: Span, what: &'a Swapped, with: &'a tree::Expr, why: Option<&'a tree::Words>) -> LineKind {
        if self.place.kind != PlaceKind::Test {
            self.report(span, "a swap stands in a test or a test fn, not inside a function value or a together");
            return LineKind::Swap(vec![]);
        }
        if let Some(why) = why {
            self.is_reason(why, "the swap");
        }
        match what {
            Swapped::Function(name) => {
                let swapped = self.swap_function(name, with);
                if let Some((id, _)) = &swapped {
                    self.leans_on(Stand::Swap(*id, why.map_or(String::new(), |why| self.world.why(why))));
                }
                LineKind::Swap(swapped.into_iter().collect())
            }
            Swapped::Library { library, .. } => LineKind::Value(self.swap_library(span, library, with)),
        }
    }

    // @spec TEST-052
    fn swap_library(&mut self, span: Span, library: &'a Library, with: &'a tree::Expr) -> Value {
        let value = self.expr(with, None);
        let of = self.settled(&value.of);
        let mock = if let Type::Made(id, _) = &of { self.world.mock_of(*id) } else { None };
        let called = |library: &Library| format!("{} \"{}\"", library.language, library.name);
        match mock.map(|mock| &self.world.mocks[mock].tree.of) {
            Some(Mocks::Library { library: of, .. }) if of == library => {}
            _ if of == Type::Wrong => return value,
            Some(Mocks::Library { library: other, .. }) => {
                self.report(with.span, format!("{} is a mock of {}, not of {}", self.world.name(&of), called(other), called(library)));
                return Value::wrong(span);
            }
            _ => {
                let of = self.a(&of);
                self.report(with.span, format!("{} is swapped with a mock of it, and this is {of}", called(library)));
                return Value::wrong(span);
            }
        }
        self.library_swaps.push(LibrarySwap { library, span, by: self.doing, within: self.tests.len(), proves: self.proves.clone() });
        let name = Value::new(Kind::Text(vec![TextPart::Plain(format!("{} {}", library.language, library.name))]), Type::Text, span);
        let service = self.part_of_mock(value, 1);
        self.core("swap_library", vec![name, service], span)
    }

    fn swap_function(&mut self, name: &'a Name, with: &'a tree::Expr) -> Option<(FunctionId, Value)> {
        let Some(Meaning::Function(id)) = self.meaning(&name.text) else {
            let known: Vec<String> = self.known_names();
            let problem = Problem::new(name.span, format!("there is no function called {}", name.text));
            self.problems.push(problem.suggest(&name.text, known.iter().map(String::as_str)));
            return None;
        };
        self.uses(&name.text);
        let info = &self.world.functions[id];
        let of_program = info.file > 0 && info.tree.role == Role::Function && self.world.trees[info.file].library.is_none();
        let why_not = if info.name == "main" || info.tree.test || !of_program {
            Some("only a function of the program is swapped")
        } else if !info.generics.is_empty() {
            Some("a function with names in < > cannot be swapped, since it is another function for each type")
        } else {
            None
        };
        if let Some(why) = why_not {
            self.report(name.span, why);
            return None;
        }
        let params = info.params.iter().map(|param| (param.name.clone(), param.of.clone())).collect();
        let wanted = Type::Function(FunctionType { params, result: info.result.clone(), fails: info.fails.clone() }.into());
        let value = self.expr(with, Some(&wanted));
        let value = self.fit(value, &wanted).unwrap_or_else(|value| {
            let (shape, given) = (self.world.name(&wanted), self.a(&value.of));
            self.report(with.span, format!("{} is {shape}, but this gives {given}", name.text));
            value
        });
        self.swapped(id, name.span);
        Some((id, value))
    }

    fn swapped(&mut self, id: FunctionId, span: Span) {
        self.world.swapped.insert(id);
        self.swaps.push(Swap { id, span, by: self.doing, proves: self.proves.clone() });
    }

    /// Checks that no test swaps what it proves, and that no swap comes too late.
    // @spec TEST-062, TEST-063
    pub fn fair_swaps(&mut self) {
        let swaps = std::mem::take(&mut self.swaps);
        for swap in &swaps {
            let info = &self.world.functions[swap.id];
            let (name, file) = (info.name.clone(), info.file);
            let keeps: Vec<(usize, String)> = info.tree.keeps.iter().filter_map(|keep| crate::compiler::check::checker::promise(self.world.trees, file, &keep.text)).map(|(file, promise)| (file, promise.name.text.clone())).collect();
            let mut proved: Vec<(usize, String)> = swap.proves.iter().cloned().collect();
            if let Some(by) = swap.by {
                let tests = self.tests.iter().filter(|test| test.calls.iter().any(|call| *call == by || self.reaches(*call, by)));
                proved.extend(tests.filter_map(|test| test.proves.clone()));
            }
            if let Some((_, rule)) = proved.iter().find(|rule| keeps.contains(rule)) {
                self.report(swap.span, format!("{name} keeps {rule}, so a test of that rule cannot swap it"));
            }
            let late = self.world.consts.iter().find(|info| info.file > 0 && info.calls.iter().any(|call| *call == swap.id || self.reaches(*call, swap.id)));
            if let Some(late) = late.map(|late| late.name.clone()) {
                self.report(swap.span, format!("{late} is worked out with {name} before any test starts, so a swap comes too late for it"));
            }
        }
        self.swaps = swaps;
    }

    /// Checks that no test swaps a library to prove a rule of its import, and that none
    /// reaches the network through a library by accident.
    // @spec TEST-054, TEST-062
    pub fn fair_libraries(&mut self) {
        let swaps = std::mem::take(&mut self.library_swaps);
        let trees = self.world.trees;
        let mut wrong = Vec::new();
        let imports = |file: usize| trees[file].imports.iter().filter_map(|import| if let tree::From::Library { library, says, .. } = &import.from { Some((library, says)) } else { None });
        for swap in &swaps {
            let mut proved: Vec<&(usize, String)> = swap.proves.iter().collect();
            if let Some(by) = swap.by {
                proved.extend(self.tests.iter().filter(|test| test.calls.iter().any(|call| *call == by || self.reaches(*call, by))).filter_map(|test| test.proves.as_ref()));
            }
            let is_its = |(file, rule): &&&(usize, String)| imports(*file).filter(|(library, _)| *library == swap.library).flat_map(|(_, says)| says).any(|says| matches!(&says.kind, SaysKind::Rule(promise) if promise.name.text == *rule));
            if let Some((_, rule)) = proved.iter().find(is_its) {
                wrong.push(Problem::new(swap.span, format!("{rule} is a rule of what is imported from {}, so a test of it cannot swap that", swap.library.name)));
            }
        }
        // @spec PUB-026
        // The program's imports of the packages that bring a library, and whether tests may
        // call it there.
        let bringing = |library: &'a Library| {
            trees.iter().filter(|tree| tree.package == 0).flat_map(|tree| &tree.imports).filter_map(move |import| {
                let tree::From::Package { name, says, file: Some(file), .. } = &import.from else { return None };
                let brings = tree::brought(trees, *file).iter().any(|import| matches!(&import.from, tree::From::Library { library: other, .. } if other == library));
                brings.then(|| (name, says.iter().any(|says| matches!(says.kind, SaysKind::TestReal(_)))))
            })
        };
        let mut open: Vec<(&Library, &str)> = Vec::new();
        for (library, says) in (1..trees.len()).flat_map(imports) {
            let reaches = says.iter().find_map(|says| match &says.kind {
                SaysKind::Access(kinds) if kinds.iter().any(|kind| kind.text == "Browser") => Some("which runs on the page, and a test has none"),
                SaysKind::Access(kinds) => kinds.iter().any(|kind| kind.text == "Network").then_some("which may reach the network"),
                SaysKind::AccessEverything(_) => Some("which may reach the network"),
                _ => None,
            });
            // What a package says holds for its own tests.
            let real = (1..trees.len()).filter(|file| trees[*file].package == 0).flat_map(imports).filter(|(other, _)| *other == library).flat_map(|(_, says)| says).any(|says| matches!(says.kind, SaysKind::TestReal(_)));
            if let Some(reaches) = reaches.filter(|_| !real && !bringing(library).any(|(_, real)| real) && !open.iter().any(|(known, _)| *known == library)) {
                open.push((library, reaches));
            }
        }
        for (place, test) in self.tests.iter().enumerate().filter(|_| !open.is_empty()) {
            let mut reached = test.calls.clone();
            let drawn = matches!(test.kind, TestKind::Doing { .. }) || test.calls.iter().any(|id| self.world.functions[*id].name == "main");
            let mut at = 0;
            while at < reached.len() {
                let next: Vec<FunctionId> = self.world.functions[reached[at]].calls.iter().copied().filter(|next| !reached.contains(next)).collect();
                reached.extend(next);
                // A screen calls an app's actions and views by itself.
                if at == 0 && drawn {
                    reached.extend(self.world.functions.iter().enumerate().filter(|(_, info)| info.file > 0 && info.tree.role != Role::Function).map(|(id, _)| id));
                }
                at += 1;
            }
            for (library, reaches) in &open {
                let there = reached.iter().any(|id| trees[self.world.functions[*id].file].library.as_ref() == Some(*library));
                let swapped = swaps.iter().any(|swap| swap.library == *library && swap.by.map_or(swap.within == place, |by| reached.contains(&by)));
                if there && !swapped {
                    let called = format!("{} \"{}\"", library.language, library.name);
                    let own = trees.iter().filter(|tree| tree.package == 0).flat_map(|tree| &tree.imports).any(|import| matches!(&import.from, tree::From::Library { library: other, .. } if other == *library));
                    if let Some((name, _)) = bringing(library).next().filter(|_| !own) {
                        wrong.push(Problem::new(test.span, format!("this test can reach {}, {reaches}", library.name)).note(format!("try: test real \"why\" under the import of {name}")));
                        continue;
                    }
                    let more = if reaches.contains("page") { "" } else { ", or test real \"why\" under its import" };
                    wrong.push(Problem::new(test.span, format!("this test can reach {}, {reaches}", library.name)).note(format!("try: swap {called} with a mock of it{more}")));
                }
            }
        }
        self.problems.extend(wrong);
        self.library_swaps = swaps;
    }
}
