//! Checks views: what each line shows, what a view remembers, and its actions.
//!
//! A view becomes a function that gives a `View`, which holds a function from a
//! place on the screen to the nodes shown there. Each line that shows something
//! has a number, and the numbers and keys on the way to a node make its place.

use crate::compiler::check::checker::{About, Checker, LocalKind, PlaceKind};
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, ExprKind, Role};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::rc::Rc;

/// Names that code cannot write, for what a view holds while it is worked out.
const PLACE: &str = " place";
const NODES: &str = " nodes";
const ME: &str = " me";
pub const HIDDEN: &str = " ";

impl<'a> Checker<'a> {
    // ---- What is declared ----

    /// Makes the types of what each view remembers, and of every action.
    // @spec VIEW-100, VIEW-102, VIEW-103, VIEW-106
    pub fn declare_views(&mut self) {
        let (mut memories, mut actions) = (Vec::new(), Vec::new());
        let of_app = |info: &FunctionInfo| info.tree.role == Role::Action && info.view.is_none();
        let ids = 0..self.world.functions.len();
        let order = ids.clone().filter(|id| of_app(&self.world.functions[*id])).chain(ids.clone().filter(|id| self.world.functions[*id].view.is_some()));
        self.world.actions = order.collect();
        for id in self.world.actions.clone() {
            let info = &self.world.functions[id];
            let mut fields: Vec<Field> = info.params.iter().map(|param| Field { name: param.name.clone(), of: param.of.clone() }).collect();
            let mut name = info.name.clone();
            if let Some(view) = info.view {
                fields.insert(0, Field { name: "place".into(), of: Type::Text });
                name = format!("{}_{}_{name}", self.module_name(info.file), self.world.functions[view].name);
            }
            actions.push(CaseInfo { name, fields });
        }
        for id in ids {
            let tree = self.world.functions[id].tree;
            self.file = self.world.functions[id].file;
            let Some(memory) = self.world.functions[id].memory.clone() else { continue };
            let fields = tree.states.iter().map(|state| Field { name: state.name.text.clone(), of: self.type_of(&state.kind) }).collect();
            self.world.types[memory.state].kind = TypeKind::Record(fields);
            let info = &self.world.functions[id];
            let name = format!("{}_{}", self.module_name(info.file), info.name);
            self.world.functions[id].memory = Some(ViewMemory { case: memories.len(), ..memory });
            let of = self.world.functions[id].memory.as_ref().map_or(Type::Wrong, |memory| Type::Made(memory.state, vec![]));
            memories.push(CaseInfo { name, fields: vec![Field { name: "states".into(), of }] });
        }
        for (id, mut cases) in [(self.world.known.memory, memories), (self.world.known.action, actions)] {
            if cases.is_empty() {
                cases.push(CaseInfo { name: "Nothing".into(), fields: vec![] });
            }
            self.world.types[id].kind = TypeKind::Cases(cases);
        }
    }

    fn module_name(&self, file: usize) -> &str {
        self.world.trees[file].module.as_ref().map_or("", |module| &module.name.text)
    }

    /// Checks the first line of each view and of its actions, and what it remembers.
    // @spec VIEW-002, VIEW-003, VIEW-005, VIEW-101, VIEW-102, VIEW-103, VIEW-105, VIEW-106
    pub fn view_heads(&mut self) {
        for id in 0..self.world.functions.len() {
            let info = &self.world.functions[id];
            let (tree, params, result) = (info.tree, info.params.clone(), info.result.clone());
            self.file = info.file;
            if self.file == 0 {
                continue;
            }
            match (tree.role, info.view) {
                (Role::Function, _) => {
                    if let Some(span) = tree.result.as_ref().map(|result| result.span).filter(|_| self.holds_a_view(&result)) {
                        self.report(span, "only a view gives a View. Write view, and a capital");
                    }
                }
                (Role::View, _) if tree.brought.is_some() => self.brought_inputs(tree, &params),
                (Role::View, _) => {
                    if let Some(result) = &tree.result {
                        self.report(result.span, "a view shows what its lines give, so it has no ->");
                    }
                    if let Some(fail) = tree.fails.first() {
                        self.report(fail.span, "a view cannot fail");
                    }
                    for (param, written) in params.iter().zip(&tree.params) {
                        if !self.is_input(&param.of) {
                            let of = self.world.a(&param.of);
                            self.report(written.name.span, format!("{} is {of}, and a view is given only data, a View, or a function from data to data or an Action", param.name));
                        }
                    }
                    self.view_memory(id, tree);
                }
                (Role::Action, Some(_)) => {
                    if let Some(fail) = tree.fails.first() {
                        self.report(fail.span, "a view's action cannot fail");
                    }
                    if let Some(written) = tree.result.as_ref().filter(|_| !self.is_next(&result)) {
                        self.report(written.span, "a view's action gives back an Action or an Option<Action>, and nothing else");
                    }
                }
                _ => {}
            }
        }
    }

    fn view_memory(&mut self, id: FunctionId, tree: &'a tree::Function) {
        let Some(memory) = self.world.functions[id].memory.clone() else { return };
        let inputs: Vec<&str> = tree.params.iter().map(|param| param.name.text.as_str()).collect();
        let mut names: Vec<(&str, &str)> = inputs.iter().map(|name| ("an input", *name)).collect();
        let states = tree.states.iter().map(|state| ("a state", &state.name));
        for (what, name) in states.chain(tree.actions.iter().map(|action| ("an action", &action.name))) {
            self.case_of(what, name, false);
            if let Some((earlier, _)) = names.iter().find(|(_, known)| *known == name.text) {
                self.report(name.span, format!("there is already {earlier} called {} here", name.text));
            } else if let Some(meaning) = self.world.names[self.file].get(&name.text) {
                let earlier = self.what(*meaning);
                self.report(name.span, format!("there is already {earlier} called {}", name.text));
            } else if self.state_named(self.file, &name.text) {
                self.report(name.span, format!("there is already a state called {}", name.text));
            }
            names.push((what, &name.text));
        }
        let fields = self.world.fields(memory.state, &[]).unwrap_or_default();
        let mut start = Vec::new();
        for (state, field) in tree.states.iter().zip(fields) {
            self.only_data(state.name.span, "a state", &field.of);
            if let ExprKind::Name(name) = &state.start.kind {
                if inputs.contains(&name.as_str()) {
                    let what = format!("a state's starting value is known while building, so it cannot use {name}, which the view is given");
                    let kept = &state.name.text;
                    let try_this = format!("try: state {kept}: Option<{}> = None, and show {kept} else {name}", self.world.name(&field.of));
                    self.problems.push(Problem::new(state.start.span, what).note(try_this));
                    start.push(Value::wrong(state.start.span));
                    continue;
                }
            }
            let others = inputs.iter().map(|name| (*name).to_string()).collect();
            start.push(self.start_value(&state.name, &state.start, &field.of, others));
        }
        self.world.functions[id].memory = Some(ViewMemory { start, ..memory });
    }

    fn holds_a_view(&self, of: &Type) -> bool {
        match of {
            Type::Made(id, inside) => *id == self.world.known.view || inside.iter().any(|of| self.holds_a_view(of)),
            _ => false,
        }
    }

    /// Whether a view may be given this.
    fn is_input(&self, of: &Type) -> bool {
        let is_data = |of: &Type| self.world.broken(of, Promise::Data).is_none();
        match of {
            Type::Function(function) => function.fails.is_empty() && function.params.iter().all(|(_, of)| is_data(of)) && is_data(&function.result),
            Type::Made(id, inside) if *id == self.world.known.option && matches!(inside[0], Type::Function(_)) => self.is_input(&inside[0]),
            Type::Made(id, _) if *id == self.world.known.view => true,
            of => is_data(of),
        }
    }

    pub fn action(&self) -> Type {
        Type::Made(self.world.known.action, vec![])
    }

    /// Whether this is what an action of a view may give back.
    fn is_next(&self, of: &Type) -> bool {
        *of == self.action() || *of == self.world.option(self.action()) || *of == Type::Wrong
    }

    // ---- What a view shows ----

    /// The code of a view: a function that gives a `View` holding a function.
    // @spec VIEW-004, VIEW-006
    pub fn view(&mut self, id: FunctionId, tree: &'a tree::Function) -> Body {
        if tree.body.lines.is_empty() {
            self.report(tree.name.span, format!("{} shows nothing", tree.name.text));
        }
        self.showings = 0;
        let value = self.shows(tree.name.span, &tree.body, Some(id));
        Body { lines: vec![Line { span: value.span, kind: LineKind::Value(value) }] }
    }

    /// Some lines of a view, as a `View` of their own.
    fn shows(&mut self, span: Span, block: &'a tree::Block, view: Option<FunctionId>) -> Value {
        let waiting = (std::mem::take(&mut self.unsettled), std::mem::take(&mut self.asked));
        let name = self.place.name.clone();
        let outer = std::mem::take(&mut self.place);
        self.enter(PlaceKind::View, &name);
        self.place.outer = Some(Box::new(outer));
        let nodes = self.world.list(self.core_type("Node"));
        let place = self.hidden(PLACE, self.core_type("Place"), span);
        self.place.view = view;
        let made = self.hidden(NODES, nodes.clone(), span);
        let mut lines = vec![set(made, Value::new(Kind::List(vec![]), nodes.clone(), span))];
        let memory = view.and_then(|id| self.world.functions[id].memory.clone());
        let now = memory.as_ref().map(|memory| self.remembered(memory, view, place, span, &mut lines));
        self.place.showing = true;
        let (body, _) = self.body(block, None);
        self.place.showing = false;
        lines.extend(body.lines);
        let mut last = self.known_local(made, span);
        if let (Some(memory), Some(now), Some(view)) = (&memory, now, view) {
            let act = self.does(memory, view, now, span);
            let kept = Value::new(Kind::Case { case: memory.case, fields: vec![self.known_local(now, span)] }, Type::Made(self.world.known.memory, vec![]), span);
            last = self.core("keeping", vec![self.known_local(place, span), kept, act, last], span);
        }
        lines.push(Line { span, kind: LineKind::Value(last) });
        self.line_done();
        let function = self.close_value(vec![place], nodes, Body { lines }, span);
        (self.unsettled, self.asked) = waiting;
        Value::new(Kind::Record { fields: vec![function], rules: Rules::None }, Type::Made(self.world.known.view, vec![]), span)
    }

    /// Ends the place of a function value, and makes the value.
    pub fn close_value(&mut self, params: Vec<LocalId>, result: Type, body: Body, span: Span) -> Value {
        let mut place = std::mem::take(&mut self.place);
        let outer = place.outer.take();
        self.unused_names(&place);
        self.place = *outer.unwrap_or_default();
        self.place.calls.extend(&place.calls);
        self.place.meets.extend(&place.meets);
        self.place.unsure |= place.unsure;
        let of = FunctionType { params: params.iter().map(|id| (String::new(), place.locals[*id].of.clone())).collect(), result: result.clone(), fails: Fails::new() };
        let closure = Closure { takes: place.takes, params, result, locals: place.locals, body };
        Value::new(Kind::Function(Rc::new(closure)), Type::Function(of.into()), span)
    }

    /// Finds what the view remembers at its place, or starts it, and names each state.
    // @spec VIEW-033, VIEW-034, VIEW-111
    fn remembered(&mut self, memory: &ViewMemory, view: Option<FunctionId>, place: LocalId, span: Span, lines: &mut Vec<Line>) -> LocalId {
        let me = self.hidden(ME, Type::Text, span);
        let at = self.known_local(place, span);
        lines.push(set(me, Value::new(Kind::Field(Box::new(at.clone()), 0), Type::Text, span)));
        let of = Type::Made(memory.state, vec![]);
        let kept = self.hidden(HIDDEN, of.clone(), span);
        let now = self.hidden(HIDDEN, of.clone(), span);
        let start = Value::new(Kind::Record { fields: memory.start.clone(), rules: Rules::None }, of.clone(), span);
        let branch = |pattern, value| Branch { span, error: false, pattern, test: None, body: Body { lines: vec![Line { span, kind: LineKind::Value(value) }] } };
        let known = Pattern::Case { case: 1, fields: vec![(0, Pattern::Case { case: memory.case, fields: vec![(0, Pattern::Name(kept))] })] };
        let found = Match { on: self.core("place_memory", vec![at], span), branches: vec![branch(known, self.known_local(kept, span)), branch(Pattern::Any, start)] };
        lines.push(set(now, Value::new(Kind::Match(Box::new(found)), of, span)));
        let states = view.map_or(&[][..], |view| &self.world.functions[view].tree.states);
        for (at, field) in self.world.fields(memory.state, &[]).unwrap_or_default().into_iter().enumerate() {
            let state = self.hidden(&field.name, field.of.clone(), states[at].name.span);
            self.place.about[state].kind = LocalKind::State;
            lines.push(set(state, Value::new(Kind::Field(Box::new(self.known_local(now, span)), at), field.of, span)));
        }
        now
    }

    /// A function that does one of a view's actions, given what it remembers now.
    // @spec VIEW-108, VIEW-109, VIEW-117
    fn does(&mut self, memory: &ViewMemory, view: FunctionId, now: LocalId, span: Span) -> Value {
        // An input may have no name, so each is known by its number.
        let inputs: Vec<LocalId> = (0..self.world.functions[view].params.len()).map(|at| self.taken_in(at)).collect();
        let outer = std::mem::take(&mut self.place);
        self.enter(PlaceKind::Value, "");
        self.place.outer = Some(Box::new(outer));
        let action = self.action();
        let asked = self.hidden(HIDDEN, action.clone(), span);
        let now = self.taken_in(now);
        let inputs: Vec<Value> = inputs.into_iter().map(|id| self.taken_in(id)).collect::<Vec<_>>().into_iter().map(|id| self.known_local(id, span)).collect();
        let result = self.core_type("Acted");
        let mut branches = Vec::new();
        for id in memory.actions.clone() {
            let params = self.world.functions[id].params.clone();
            let given: Vec<LocalId> = params.into_iter().map(|param| self.hidden(HIDDEN, param.of, span)).collect();
            let mut args = vec![self.known_local(now, span)];
            args.extend(inputs.iter().cloned());
            args.extend(given.iter().map(|id| self.known_local(*id, span)));
            let call = Value::new(Kind::Call { function: id, generics: vec![], args, safe: false }, result.clone(), span);
            let fields = given.iter().enumerate().map(|(at, id)| (at + 1, Pattern::Name(*id))).collect();
            let pattern = Pattern::Case { case: self.action_case(id), fields };
            branches.push(Branch { span, error: false, pattern, test: None, body: Body { lines: vec![Line { span, kind: LineKind::Value(call) }] } });
        }
        let kept = Value::new(Kind::Case { case: memory.case, fields: vec![self.known_local(now, span)] }, Type::Made(self.world.known.memory, vec![]), span);
        let none = Value::new(Kind::Case { case: 0, fields: vec![] }, self.world.option(action), span);
        let same = Value::new(Kind::Record { fields: vec![kept, none], rules: Rules::None }, result.clone(), span);
        branches.push(Branch { span, error: false, pattern: Pattern::Any, test: None, body: Body { lines: vec![Line { span, kind: LineKind::Value(same) }] } });
        let found = Value::new(Kind::Match(Box::new(Match { on: self.known_local(asked, span), branches })), result.clone(), span);
        self.close_value(vec![asked], result, Body { lines: vec![Line { span, kind: LineKind::Value(found) }] }, span)
    }

    pub fn action_case(&self, id: FunctionId) -> usize {
        self.world.actions.iter().position(|action| *action == id).unwrap_or_default()
    }

    /// Turns a line that was checked into one that adds what it shows.
    // @spec VIEW-006, VIEW-007, VIEW-013
    pub fn show_line(&mut self, line: Line, of: &Type, key: Option<Value>, lines: &mut Vec<Line>) {
        let span = line.span;
        let LineKind::Value(value) = line.kind else {
            lines.push(line);
            return;
        };
        match self.settled(of) {
            Type::Made(id, _) if id == self.world.known.view => {
                self.showings += 1;
                let mut step = vec![TextPart::Plain(self.showings.to_string())];
                if let Some(key) = key {
                    step.push(TextPart::Plain(":".into()));
                    step.push(TextPart::Insert(key));
                }
                let step = Value::new(Kind::Text(step), Type::Text, span);
                let (Some(nodes), Some(place)) = (self.reach_id(NODES), self.reach_id(PLACE)) else { return };
                let all = self.core("nodes_with", vec![self.known_local(nodes, span), value, self.known_local(place, span), step], span);
                lines.push(Line { span, kind: LineKind::Change { name: nodes, path: vec![], value: all } });
            }
            Type::Nothing if !matches!(value.kind, Kind::If { .. } | Kind::Match(_)) => self.report(span, "this gives nothing, so it shows nothing"),
            Type::Nothing | Type::Never | Type::Wrong => lines.push(Line { span, kind: LineKind::Value(value) }),
            of => {
                let of = self.world.a(&of);
                self.report(span, format!("this gives {of} that nothing uses"));
            }
        }
    }

    /// The lines before those of one turn of a `for`: they make the turn's place, and
    /// find a key that was there before.
    // @spec VIEW-032, VIEW-033
    pub fn turn_place(&mut self, key: Value, before: &mut Vec<Line>) -> Vec<Line> {
        let span = key.span;
        let keys_of = self.world.set(Type::Text);
        self.showings += 1;
        let number = self.showings;
        let Some(place) = self.reach_id(PLACE) else { return vec![] };
        let keys = self.hidden(HIDDEN, keys_of, span);
        before.push(set(keys, self.core("no_keys", vec![], span)));
        let name = self.hidden(HIDDEN, Type::Text, span);
        let turn = self.hidden(PLACE, self.core_type("Place"), span);
        let of = |checker: &Self, id| checker.known_local(id, span);
        let seen = self.core("key_seen", vec![of(self, keys), of(self, name)], span);
        let words = vec![TextPart::Plain("two lines of this for have the key ".into()), TextPart::Insert(of(self, name))];
        let bug = Line { span, kind: LineKind::Value(Value::new(Kind::Bug(words), Type::Never, span)) };
        let test = Value::new(Kind::If { test: Box::new(seen), then: Body { lines: vec![bug] }, other: None }, Type::Nothing, Span::default());
        let added = self.core("key_added", vec![of(self, keys), of(self, name)], span);
        let step = Value::new(Kind::Text(vec![TextPart::Plain(format!("{number}:")), TextPart::Insert(of(self, name))]), Type::Text, span);
        let inside = self.core("place_inside", vec![of(self, place), step], span);
        vec![
            set(name, shown(key)),
            Line { span, kind: LineKind::Value(test) },
            Line { span, kind: LineKind::Change { name: keys, path: vec![], value: added } },
            set(turn, inside),
        ]
    }

    /// A line that uses a view, with a key or a block of children after it.
    // @spec VIEW-009, VIEW-010, VIEW-031, VIEW-035
    pub fn view_line(&mut self, view: &'a tree::Expr, keyed: Option<&'a tree::Expr>, children: Option<&'a tree::Block>) -> (Value, Option<Value>) {
        let (on, args) = match &view.kind {
            ExprKind::Call { on, args } => (&**on, Some(args)),
            _ => (view, None),
        };
        let found = if let ExprKind::Name(name) = &on.kind { self.meaning(name) } else { None };
        let id = found.and_then(|found| if let Meaning::Function(id) = found { Some(id) } else { None }).filter(|id| self.world.functions[*id].tree.role == Role::View);
        let Some(id) = id else {
            let what = if keyed.is_some() { "keyed goes at the end of a line that uses a view" } else { "a block follows only a view that takes one" };
            self.report(view.span, what);
            return (Value::wrong(view.span), None);
        };
        let name = self.world.functions[id].name.clone();
        self.uses(&name);
        let value = if let Some(block) = children {
            if !self.takes_children(id) {
                self.report(view.span, format!("{name} shows nothing inside it, so no block follows it"));
                return (Value::wrong(view.span), None);
            }
            if args.is_some_and(Vec::is_empty) {
                self.report(view.span, format!("{name} is given nothing here, so it has no ( )"));
            }
            if block.lines.is_empty() {
                self.report(view.span, format!("this {name} shows nothing inside it"));
            }
            let inside = self.shows(block.span, block, None);
            self.children = Some(inside);
            self.call_function(view.span, id, None, args.map_or(&[], |args| args), None)
        } else {
            self.expr(view, None)
        };
        let key = keyed.map(|tree| shown(self.view_key(tree)));
        (value, key)
    }

    /// The value after `keyed`.
    // @spec VIEW-030, VIEW-035
    pub fn view_key(&mut self, tree: &'a tree::Expr) -> Value {
        let key = self.expr(tree, None);
        let of = self.settled(&key.of);
        if let Some(why) = self.world.broken(&of, Promise::Equal) {
            self.report(tree.span, format!("keyed tells one line from another, so it needs ==, and {why}"));
        }
        key
    }

    /// Whether a view takes a block, which is its last parameter's value.
    pub fn takes_children(&self, id: FunctionId) -> bool {
        let info = &self.world.functions[id];
        info.tree.role == Role::View && info.params.last().is_some_and(|last| last.of == Type::Made(self.world.known.view, vec![]))
    }

    /// Takes the block's value out of what the parentheses give.
    // @spec VIEW-009
    pub fn children_of(&mut self, span: Span, id: FunctionId, params: &mut Vec<ParamInfo>, args: &[tree::Arg]) -> Option<Value> {
        let children = self.children.take();
        if !self.takes_children(id) {
            return None;
        }
        let last = params.pop()?;
        if children.is_some() {
            return children;
        }
        let name = &self.world.functions[id].name;
        let inside = args.len() > params.len() || args.iter().any(|arg| arg.name.as_ref().is_some_and(|name| name.text == last.name));
        let what = if inside { format!("what {name} shows inside it goes in a block after it") } else { format!("{name} needs a block that says what it shows inside") };
        self.report(span, what);
        Some(Value::wrong(span))
    }

    // ---- A view's own actions ----

    /// The action with this name of the view that this code is in.
    pub fn own_action(&self, name: &str) -> Option<FunctionId> {
        let mut place = Some(&self.place);
        while let Some(here) = place {
            if let Some(view) = here.view {
                let actions = &self.world.functions[view].memory.as_ref()?.actions;
                return actions.iter().copied().find(|id| self.world.functions[*id].name == name);
            }
            place = here.outer.as_deref();
        }
        None
    }

    /// An action of a view, bound to the view's place.
    // @spec VIEW-107, VIEW-109
    pub fn bound(&mut self, span: Span, id: FunctionId, mut args: Vec<Value>) -> Value {
        let Some(me) = self.reach(ME, span) else {
            let (name, own) = (self.place.name.clone(), self.world.functions[id].name.clone());
            self.report(span, format!("{name} cannot give back {own}, an action of its own view. Call a function from both"));
            return Value::wrong(span);
        };
        args.insert(0, me);
        Value::new(Kind::Case { case: self.action_case(id), fields: args }, self.action(), span)
    }

    /// An action of a view given by its name: a function that makes the action.
    // @spec VIEW-021, VIEW-109
    pub fn bound_name(&mut self, span: Span, id: FunctionId) -> Value {
        let given = self.world.functions[id].params.clone();
        let outer = std::mem::take(&mut self.place);
        self.enter(PlaceKind::Value, "");
        self.place.outer = Some(Box::new(outer));
        let params: Vec<LocalId> = given.iter().map(|param| self.hidden(HIDDEN, param.of.clone(), span)).collect();
        let args = params.iter().map(|id| self.known_local(*id, span)).collect();
        self.place.name = self.place.outer.as_ref().map_or(String::new(), |outer| outer.name.clone());
        let value = self.bound(span, id, args);
        let action = self.action();
        let made = self.close_value(params, action.clone(), Body { lines: vec![Line { span, kind: LineKind::Value(value) }] }, span);
        let params = given.into_iter().map(|param| (param.name, param.of)).collect();
        Value { of: Type::Function(FunctionType { params, result: action, fails: Fails::new() }.into()), ..made }
    }

    // ---- Small parts ----

    /// A name that code cannot write, or one that needs no check.
    pub fn hidden(&mut self, name: &str, of: Type, span: Span) -> LocalId {
        self.place.locals.push(Local { name: name.into(), of, lent: false });
        self.place.about.push(About { span, kind: LocalKind::Const, used: true, changed: true, errors: None });
        let id = self.place.locals.len() - 1;
        if name != HIDDEN {
            self.place.scope.push(id);
        }
        id
    }

    pub fn known_local(&self, id: LocalId, span: Span) -> Value {
        Value::new(Kind::Local(id), self.place.locals[id].of.clone(), span)
    }

    /// What a name is here, taken from around this function value if it must be.
    fn reach(&mut self, name: &str, span: Span) -> Option<Value> {
        let id = self.find_local(name, span)??;
        Some(self.known_local(id, span))
    }

    fn reach_id(&self, name: &str) -> Option<LocalId> {
        self.place.scope.iter().rev().find(|id| self.place.locals[**id].name == name).copied()
    }

    /// Takes a name that has no word from the place around this one.
    pub fn taken_in(&mut self, id: LocalId) -> LocalId {
        let mut outer = self.place.outer.take().unwrap_or_default();
        outer.about[id].used = true;
        let inside = self.take(id, &outer);
        self.place.outer = Some(outer);
        inside
    }

    pub fn core_type(&self, name: &str) -> Type {
        if let Some(Meaning::Type(id)) = self.world.names[0].get(name) { Type::Made(*id, vec![]) } else { Type::Wrong }
    }

    /// A call of a function that only Lidra's library knows.
    pub fn core(&mut self, name: &str, args: Vec<Value>, span: Span) -> Value {
        let Some(Meaning::Function(id)) = self.world.names[0].get(name).copied() else { return Value::wrong(span) };
        self.place.calls.insert(id);
        let of = self.world.functions[id].result.clone();
        Value::new(Kind::Call { function: id, generics: vec![], args, safe: false }, of, span)
    }

    /// The same, for a function with names in `< >`.
    pub fn core_with(&mut self, name: &str, generics: &[Type], args: Vec<Value>, span: Span) -> Value {
        let made = self.core(name, args, span);
        let Kind::Call { function, args, safe, .. } = made.kind else { return Value::wrong(span) };
        let of = Fill::of(&self.world.functions[function].generics, generics).of_type(&made.of);
        Value::new(Kind::Call { function, generics: generics.to_vec(), args, safe }, of, span)
    }

    /// The work of a run that has no jobs.
    pub fn no_work(&mut self, span: Span) -> Value {
        let Some(Meaning::Function(id)) = self.world.names[0].get("no_work").copied() else { return Value::wrong(span) };
        let params = self.world.functions[id].params.iter().map(|param| (param.name.clone(), param.of.clone())).collect();
        let wanted = Type::Function(FunctionType { params, result: self.action(), fails: Fails::new() }.into());
        self.function_value(span, id, Some(&wanted))
    }

    /// Reports a word that belongs in a function, among the lines of a view.
    // @spec VIEW-008
    pub fn not_in_a_view(&mut self, span: Span, word: &str) -> bool {
        let found = self.place.kind == PlaceKind::View;
        if found {
            self.place.unsure = true;
            self.report(span, format!("a view says what to show, so a {word} belongs in a function"));
        }
        found
    }
}

fn set(name: LocalId, value: Value) -> Line {
    Line { span: value.span, kind: LineKind::Set(Some(name), value) }
}

/// A value as a test would show it, which tells it from every other of its type.
fn shown(value: Value) -> Value {
    let span = value.span;
    Value::new(Kind::Shown(Box::new(value)), Type::Text, span)
}
