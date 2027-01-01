//! The tools that a program offers to agents, and what the checker tells an agent of each.
//! Their design is in docs/intent/agents.

use crate::compiler::check::checker::{goal_served, home, promise, Checker};
use crate::shared::data::Data;
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, Arg, ExprKind};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::rc::Rc;

/// A tool in the list of `main`: its name, and what an agent gives it.
pub struct Offered {
    name: String,
    params: Vec<ParamInfo>,
}

fn param(name: &str, of: Type, must: bool) -> ParamInfo {
    ParamInfo { name: name.into(), of, start: (!must).then(|| Value::wrong(Span::default())), loose: false, choices: vec![] }
}

fn text(of: &str, span: Span) -> Value {
    Value::new(Kind::Text(vec![TextPart::Plain(of.into())]), Type::Text, span)
}

impl<'a> Checker<'a> {
    /// `agents.run(...)` for a program with an app, and `agents.serve(...)` for one without.
    // @spec AGENT-020, AGENT-021
    pub fn serve_agents(&mut self, span: Span, on: Value, word: &str, args: &'a [Arg]) -> Value {
        let app = self.world.app.filter(|app| app.file == home(self.world.trees, self.file)).filter(|_| word == "run");
        if word == "run" && app.is_none() {
            self.report(span, "run needs an app, and this file has a module. Without an app it is serve(tools: [...])");
            return self.ignored(args);
        }
        let state = app.map_or(Type::Bool, |app| Type::Made(app.state, vec![]));
        let function = |result: Type, fails: Fails| Type::Function(FunctionType { params: vec![(String::new(), state.clone())], result, fails }.into());
        self.open_fails.push(None);
        let any = Fails::from([Fail::Open(self.open_fails.len() - 1)]);
        let shapes = [("tools", ""), ("show", "takes the app, gives a Text and cannot fail"), ("start", ""), ("save", "takes the app and gives nothing")];
        let types = [Type::Wrong, function(Type::Text, Fails::new()), state.clone(), function(Type::Nothing, any)];
        let count = if app.is_some() { shapes.len() } else { 1 };
        let params: Vec<ParamInfo> = shapes.iter().zip(&types).take(count).enumerate().map(|(at, ((name, _), of))| param(name, of.clone(), at < 2)).collect();
        let Some(places) = self.places(span, word, &params, args) else { return self.ignored(args) };
        let mut given: Vec<Option<Value>> = vec![None; shapes.len()];
        let mut list = None;
        for (arg, place) in args.iter().zip(places) {
            if place == 0 {
                list = Some(self.tools(&arg.value, app.is_some().then_some(&state)));
                continue;
            }
            let before = self.problems.len();
            let value = self.expr(&arg.value, Some(&types[place]));
            given[place] = Some(self.fit(value, &types[place]).unwrap_or_else(|value| {
                let (name, shape) = shapes[place];
                if shape.is_empty() {
                    self.unfit(word, &params[place], false, &value);
                } else {
                    let what = self.written(arg.value.span);
                    self.problems.truncate(before);
                    self.report(value.span, format!("run needs a function that {shape} for {name}, and {what} is not one"));
                }
                value
            }));
        }
        let Some((offers, shown)) = list else { return Value::wrong(span) };
        let tree = &self.world.trees[home(self.world.trees, self.file)];
        let name = tree.module.as_ref().map_or("", |module| module.name.text.as_str());
        let about = goal_served(self.world.trees, home(self.world.trees, self.file)).map_or(String::new(), |(_, why)| self.world.why(why));
        let words = [name, &about, &Data::Items(shown).write()].map(|words| text(words, span));
        let one = [state.clone()];
        let start = given[2].take().unwrap_or_else(|| match app {
            Some(_) => Value::new(Kind::Record { fields: self.world.start.clone(), rules: Rules::None }, state.clone(), span),
            None => Value::new(Kind::Bool(false), Type::Bool, span),
        });
        let show = given[1].take().unwrap_or_else(|| self.core_with("no_show", &one, vec![], span));
        let save = given[3].take().unwrap_or_else(|| self.core_with("no_save", &one, vec![], span));
        let all = [vec![on], words.into(), vec![offers, start, show, save]].concat();
        self.core_with("run_agents", &[state, Type::Nothing], all, span)
    }

    /// The tools of a list, as values that the library's loop calls and as an agent is told of them.
    fn tools(&mut self, list: &'a tree::Expr, state: Option<&Type>) -> (Value, Vec<Data>) {
        let mut offers = Vec::new();
        let mut shown = Vec::new();
        let help = "tools lists each one as Tool(do: ..., why: \"...\"), so that one place shows all that an agent can do";
        let ExprKind::List(items) = &list.kind else {
            self.report(list.span, help);
            return (Value::wrong(list.span), shown);
        };
        for item in items {
            match &item.kind {
                ExprKind::Call { on, args } if matches!(&on.kind, ExprKind::Name(name) if name == "Tool") => {
                    if let Some((offer, told)) = self.tool(item.span, args, state) {
                        offers.push(offer);
                        shown.push(told);
                    }
                }
                _ => self.report(item.span, help),
            }
        }
        let of = if let Some(Meaning::Type(id)) = self.world.names[0].get("Offer") { Type::Made(*id, vec![state.cloned().unwrap_or(Type::Bool)]) } else { Type::Wrong };
        let of = self.world.list(of);
        (Value::new(Kind::List(offers), of, list.span), shown)
    }

    /// Words of a tool, which an agent is told before the program does anything.
    fn plainly(&mut self, value: &'a tree::Expr, what: &str) -> Option<String> {
        if let ExprKind::Text(words) = &value.kind {
            if let Some(plain) = words.plain() {
                return Some(plain);
            }
        }
        self.report(value.span, format!("the {what} of a tool is said in plain words here, without {{ }}"));
        None
    }

    // @spec AGENT-022, AGENT-023, AGENT-024, AGENT-030, AGENT-031, AGENT-033
    fn tool(&mut self, span: Span, args: &'a [Arg], state: Option<&Type>) -> Option<(Value, Data)> {
        let params = [param("do", Type::Wrong, true), param("name", Type::Text, false), param("why", Type::Text, true)];
        let Some(places) = self.places(span, "Tool", &params, args) else {
            self.ignored(args);
            return None;
        };
        let at = |place: usize| places.iter().position(|given| *given == place).map(|at| &args[at].value);
        let (work, why) = (at(0)?, at(2)?);
        let before = self.problems.len();
        let open = self.new_open();
        let work = self.expr(work, Some(&open));
        self.unify(&work.of, &open);
        let why = self.plainly(why, "why");
        let name = match at(1) {
            Some(name) => Some(self.plainly(name, "name")?),
            None => None,
        };
        if self.problems.len() > before {
            return None;
        }
        let made_here = |what: &Kind| matches!(what, Kind::Function(_));
        let (id, own) = match &work.kind {
            Kind::Named(id, generics) if generics.is_empty() => (Some(*id), Some(self.world.functions[*id].name.clone())),
            kind if made_here(kind) => (None, None),
            _ => {
                self.report(work.span, "Tool needs a function, by its name or written here, whose inputs are known");
                return None;
            }
        };
        let Some(name) = name.or(own) else {
            self.report(work.span, "a tool made on the spot needs a name, such as name: \"search\"");
            return None;
        };
        if name.is_empty() || name.len() > 64 || !name.chars().all(|letter| letter.is_ascii_alphanumeric() || "_-.".contains(letter)) {
            self.report(span, format!("a tool's name has only letters, digits, _, - and ., and at most 64 of them, and {name:?} does not fit"));
            return None;
        }
        if self.offered.iter().any(|offered| offered.name == name) {
            self.report(span, format!("two tools are called {name}, so an agent could not tell them apart"));
            return None;
        }
        let act = id.is_some_and(|id| self.world.functions[id].tree.role == tree::Role::Action);
        if act && state.is_none() {
            self.report(work.span, format!("{name} is an action, which needs the app that agents.run has"));
            return None;
        }
        let Type::Function(shape) = self.settled(&work.of) else { return None };
        let mut inputs: Vec<ParamInfo> = match (id, &work.kind) {
            (Some(id), _) => {
                (0..self.world.functions[id].tree.params.len()).for_each(|at| self.param_start(id, at));
                self.world.functions[id].params.clone()
            }
            (_, Kind::Function(closure)) => closure.params.iter().zip(&shape.params).map(|(local, (_, of))| param(&closure.locals[*local].name, of.clone(), true)).collect(),
            _ => return None,
        };
        let takes_state = !act && inputs.first().zip(state).is_some_and(|(first, state)| first.of == *state);
        if takes_state {
            inputs.remove(0);
        }
        for (what, of) in inputs.iter().map(|input| (input.name.as_str(), &input.of)).chain(Some(("", &shape.result)).filter(|(_, of)| !act && of.is_value())) {
            if let Some(why) = self.world.json_trouble(of, Promise::Data) {
                let why = why.strip_prefix("JSON holds only data, and ").unwrap_or(&why).to_string();
                let what = if what.is_empty() { format!("what {name} gives") } else { what.to_string() };
                self.report(work.span, format!("an agent sends and gets only data, and {why}. Look at {what}"));
                return None;
            }
        }
        let gives = Some(&shape.result).filter(|of| !act && of.is_value()).cloned();
        // Data and the app let a function reach nothing else, and one made here may have taken more.
        let reads = !act
            && match &work.kind {
                Kind::Function(closure) => closure.takes.iter().all(|(_, inner)| self.world.broken(&self.settled(&closure.locals[*inner].of), Promise::Data).is_none()),
                _ => true,
            };
        let told = self.told_of(&name, why.as_deref()?, id, &inputs, gives.as_ref(), reads);
        let offer = self.offer(span, &name, work, &shape, &inputs, takes_state, act, state);
        self.offered.push(Offered { name, params: inputs });
        Some((offer, told))
    }

    /// What an agent is told of a tool.
    fn told_of(&self, name: &str, why: &str, id: Option<FunctionId>, inputs: &[ParamInfo], gives: Option<&Type>, reads: bool) -> Data {
        let mut words = vec![why.to_string()];
        if let Some(id) = id {
            let info = &self.world.functions[id];
            words.extend(info.tree.keeps.iter().filter_map(|name| promise(self.world.trees, info.file, &name.text)).filter(|(_, promise)| promise.kind == "rule").map(|(_, promise)| self.world.why(&promise.why)));
        }
        let mut shape = Shape { world: &self.world, above: vec![], again: vec![], defs: vec![], rules: vec![] };
        let fields = inputs.iter().map(|input| {
            let optional = shape.world.inside(&input.of, shape.world.known.option).map(|inside| inside[0].clone());
            (input.name.clone(), shape.of(optional.as_ref().unwrap_or(&input.of)))
        });
        let fields: Vec<(String, Data)> = fields.collect();
        let must = inputs.iter().filter(|input| input.start.is_none() && shape.world.inside(&input.of, shape.world.known.option).is_none()).map(|input| Data::words(&input.name)).collect();
        let takes = shape.whole(object(fields, must));
        for rule in std::mem::take(&mut shape.rules) {
            if !words.contains(&rule) {
                words.push(rule);
            }
        }
        let mut all = vec![("name".to_string(), Data::words(name)), ("description".into(), Data::Words(words.join(" "))), ("inputSchema".into(), takes)];
        if let Some(gives) = gives {
            let given = shape.of(gives);
            all.push(("outputSchema".into(), shape.whole(given)));
        }
        if reads {
            all.push(("annotations".into(), Data::fields([("readOnlyHint", Data::Flag(true))])));
        }
        Data::Fields(all)
    }

    /// The value that the library's loop calls: it reads each input from what the agent
    /// sent, and calls the function with them.
    // @spec AGENT-025, AGENT-026, AGENT-027
    #[allow(clippy::too_many_arguments)]
    fn offer(&mut self, span: Span, name: &str, work: Value, shape: &FunctionType, inputs: &[ParamInfo], takes_state: bool, act: bool, state: Option<&Type>) -> Value {
        let json = Type::Made(self.world.known.json, vec![]);
        let now = state.cloned().unwrap_or(Type::Bool);
        let mut locals = vec![Local { name: "_".into(), of: now.clone(), lent: false }, Local { name: "_".into(), of: json.clone(), lent: false }];
        let local = |id: LocalId, of: &Type| Value::new(Kind::Local(id), of.clone(), span);
        // What is written nowhere is not for coverage to count.
        let unseen = Span::default();
        let mut args: Vec<Value> = if takes_state { vec![local(0, &now)] } else { vec![] };
        let bad = match self.world.names[0].get("BadInput") {
            Some(Meaning::Error(id)) => Fails::from([Fail::Known(*id)]),
            _ => Fails::new(),
        };
        for input in inputs {
            let given = local(1, &json);
            let own = text(&input.name, span);
            let tried = |value: Value| {
                let of = value.of.clone();
                Value::new(Kind::Try(Box::new(value)), of, unseen)
            };
            let inside = self.world.inside(&input.of, self.world.known.option).map(|inside| inside[0].clone());
            args.push(match (&input.start, inside) {
                (None, None) => tried(self.core_with("needed_input", &[input.of.clone()], vec![given, text(name, span), own], span)),
                (None, Some(inside)) => tried(self.core_with("may_input", &[inside], vec![given, own], span)),
                (Some(start), _) => {
                    let may = tried(self.core_with("may_input", &[input.of.clone()], vec![given, own], span));
                    Value::new(Kind::Else(Box::new(may), Box::new(start.clone())), input.of.clone(), unseen)
                }
            });
        }
        let mut takes = Vec::new();
        let result = shape.result.clone();
        let function = if let Kind::Named(id, _) = &work.kind { Some(*id) } else { None };
        let made = match work.kind {
            Kind::Named(id, _) if act => {
                let action = self.action();
                let action = Value::new(Kind::Case { case: self.action_case(id), fields: args }, action, span);
                Value::new(Kind::After { state: Box::new(local(0, &now)), action: Box::new(action) }, now.clone(), span)
            }
            Kind::Named(function, generics) => Value::new(Kind::Call { function, generics, args, safe: false }, result.clone(), span),
            Kind::Function(closure) => {
                // What it takes from around it goes through the function that calls it.
                let mut inner = Closure::clone(&closure);
                for (outer, own) in &mut inner.takes {
                    locals.push(inner.locals[*own].clone());
                    takes.push((*outer, locals.len() - 1));
                    *outer = locals.len() - 1;
                }
                let function = Value { kind: Kind::Function(Rc::new(inner)), of: work.of, span: work.span };
                Value::new(Kind::CallValue { function: Box::new(function), args }, result.clone(), span)
            }
            _ => Value::wrong(span),
        };
        let own_fails = if let Some(id) = function { self.world.functions[id].fails.clone() } else { shape.fails.clone() };
        let of = made.of.clone();
        let made = if act || own_fails.is_empty() { made } else { Value::new(Kind::Try(Box::new(made)), of, unseen) };
        let line = |value: Value| Line { span, kind: LineKind::Value(value) };
        let (lines, gives) = if act {
            (vec![line(made)], now.clone())
        } else if result.is_value() {
            (vec![line(self.core_with("answer_json", &[result], vec![made], span))], Type::Text)
        } else {
            (vec![line(made), line(text("", span))], Type::Text)
        };
        let of = FunctionType { params: vec![("now".into(), now.clone()), ("given".into(), json)], result: gives.clone(), fails: bad.union(&own_fails).copied().collect() };
        let call = Closure { takes, params: vec![0, 1], result: gives, locals, body: Body { lines } };
        let call = Value::new(Kind::Function(Rc::new(call)), Type::Function(of.into()), span);
        let names = Value::new(Kind::List(inputs.iter().map(|input| text(&input.name, span)).collect()), self.world.list(Type::Text), span);
        self.core_with(if act { "offer_act" } else { "offer_tell" }, &[now, Type::Nothing], vec![text(name, span), names, call], span)
    }

    /// A call in `test asking`, as the line that an agent sends for it.
    // @spec AGENT-034
    pub fn asked(&mut self, call: &'a tree::Expr) -> Value {
        let ExprKind::Call { on, args } = &call.kind else {
            self.report(call.span, "asking lists calls of tools, such as add(\"Tea\")");
            return Value::wrong(call.span);
        };
        let ExprKind::Name(name) = &on.kind else {
            self.report(on.span, "asking lists calls of tools, such as add(\"Tea\")");
            return self.ignored(args);
        };
        let params = match self.offered.iter().find(|offered| offered.name == *name) {
            Some(offered) => offered.params.clone(),
            None => match self.world.names[self.file].get(name.as_str()) {
                Some(Meaning::Function(id)) => self.world.functions[*id].params.clone(),
                _ => {
                    let known: Vec<&str> = self.offered.iter().map(|offered| offered.name.as_str()).collect();
                    let problem = Problem::new(on.span, format!("nothing here is called {name}")).suggest(name, known);
                    self.problems.push(problem);
                    return self.ignored(args);
                }
            },
        };
        // An agent may leave out what it must give, and the program tells it so.
        let loose: Vec<ParamInfo> = params.iter().map(|param| ParamInfo { start: param.start.clone().or_else(|| args.is_empty().then(|| Value::wrong(call.span))), ..param.clone() }).collect();
        let Some(places) = self.places(call.span, name, &loose, args) else { return self.ignored(args) };
        let mut entries = Vec::new();
        for (arg, place) in args.iter().zip(places) {
            // An agent sends data of any kind, so this need not be of the input's type.
            let of = params[place].of.clone();
            let wanted = self.world.inside(&of, self.world.known.option).map_or(of.clone(), |inside| inside[0].clone());
            let value = self.expr(&arg.value, Some(&wanted));
            let value = self.fit(value, &wanted).unwrap_or_else(|value| value);
            let of = self.settled(&value.of);
            if let Some(why) = self.world.json_trouble(&of, Promise::Data) {
                self.report(arg.value.span, why);
            }
            let sent = self.core_with("as_json", &[of], vec![value], arg.value.span);
            entries.push((text(&params[place].name, arg.value.span), sent));
        }
        let of = Type::Made(self.world.known.map, vec![Type::Text, Type::Made(self.world.known.json, vec![])]);
        let given = Value::new(Kind::Map(entries), of, call.span);
        self.core("asked_line", vec![text(name, call.span), given], call.span)
    }
}

/// An object with these fields and no others.
fn object(fields: Vec<(String, Data)>, must: Vec<Data>) -> Data {
    let mut all = vec![("type".to_string(), Data::words("object")), ("properties".into(), Data::Fields(fields))];
    if !must.is_empty() {
        all.push(("required".into(), Data::Items(must)));
    }
    all.push(("additionalProperties".into(), Data::Flag(false)));
    Data::Fields(all)
}

/// Writes types in the words of JSON Schema, in the form that JSON gives each.
struct Shape<'w, 'a> {
    world: &'w World<'a>,
    /// The types around the one being written, those that are inside themselves, and what
    /// those look like.
    above: Vec<Type>,
    again: Vec<Type>,
    defs: Vec<(String, Data)>,
    /// The words of every rule met.
    rules: Vec<String>,
}

impl Shape<'_, '_> {
    /// A whole schema, with the shapes that it refers to.
    fn whole(&mut self, mut schema: Data) -> Data {
        let defs = std::mem::take(&mut self.defs);
        if let (Data::Fields(fields), false) = (&mut schema, defs.is_empty()) {
            fields.push(("$defs".into(), Data::Fields(defs)));
        }
        schema
    }

    fn key(&self, of: &Type) -> String {
        self.world.name(of).chars().map(|letter| if letter.is_alphanumeric() { letter } else { '_' }).collect()
    }

    fn of(&mut self, of: &Type) -> Data {
        let known = self.world.known;
        let kind = |name: &str| Data::fields([("type", Data::words(name))]);
        let said = |format: &str| Data::fields([("type", Data::words("string")), ("format", Data::words(format))]);
        let about = |name: &str, words: &str| Data::fields([("type", Data::words(name)), ("description", Data::words(words))]);
        match of {
            Type::Bool => kind("boolean"),
            Type::Text => kind("string"),
            Type::Num(num) => match num.limits() {
                Some((least, most)) => Data::fields([("type", Data::words("integer")), ("minimum", Data::Number(least.to_string())), ("maximum", Data::Number(most.to_string()))]),
                None => kind("number"),
            },
            Type::Made(id, _) if *id == known.json => Data::Fields(vec![]),
            Type::Made(id, _) if *id == known.date => said("date"),
            Type::Made(id, _) if *id == known.time => said("date-time"),
            Type::Made(id, _) if *id == known.time_of_day => about("string", "A time such as 09:30:00"),
            Type::Made(id, _) if *id == known.local_time => about("string", "A time such as 2027-01-05T09:30:00"),
            Type::Made(id, _) if *id == known.year_month => about("string", "A month such as 2027-01"),
            Type::Made(id, _) if *id == known.month_day => about("string", "A day such as 01-05"),
            Type::Made(id, _) if *id == known.year_week => about("string", "A week such as 2027-W01"),
            Type::Made(id, _) if *id == known.duration => about("number", "Seconds"),
            Type::Made(id, _) if *id == known.bytes => Data::fields([("type", Data::words("string")), ("contentEncoding", Data::words("base64"))]),
            Type::Made(id, inside) if *id == known.option => Data::fields([("anyOf", Data::Items(vec![self.of(&inside[0]), kind("null")]))]),
            Type::Made(id, inside) if *id == known.list => Data::fields([("type", Data::words("array")), ("items", self.of(&inside[0]))]),
            Type::Made(id, inside) if *id == known.set => Data::fields([("type", Data::words("array")), ("items", self.of(&inside[0])), ("uniqueItems", Data::Flag(true))]),
            Type::Made(id, inside) if *id == known.map => {
                if self.is_text(&inside[0]) {
                    return Data::fields([("type", Data::words("object")), ("additionalProperties", self.of(&inside[1]))]);
                }
                let fields = vec![("key".to_string(), self.of(&inside[0])), ("value".into(), self.of(&inside[1]))];
                Data::fields([("type", Data::words("array")), ("items", object(fields, vec![Data::words("key"), Data::words("value")]))])
            }
            Type::Made(..) => self.made(of),
            _ => Data::Fields(vec![]),
        }
    }

    fn is_text(&self, of: &Type) -> bool {
        match of {
            Type::Text => true,
            Type::Made(id, _) => matches!(&self.world.types[*id].kind, TypeKind::Named(base) if self.is_text(base)),
            _ => false,
        }
    }

    /// The shape of a type with a name, which may hold itself.
    fn made(&mut self, of: &Type) -> Data {
        let Type::Made(id, inside) = of else { return Data::Fields(vec![]) };
        let place = |key: String| Data::fields([("$ref", Data::Words(format!("#/$defs/{key}")))]);
        let key = self.key(of);
        if self.above.contains(of) || self.defs.iter().any(|(known, _)| *known == key) {
            self.again.push(of.clone());
            return place(key);
        }
        self.above.push(of.clone());
        let world = self.world;
        let info = &world.types[*id];
        let mut shape = match &info.kind {
            TypeKind::Named(base) => self.of(base),
            TypeKind::Record(_) => self.record(world.fields(*id, inside).unwrap_or_default()),
            TypeKind::Cases(cases) if cases.iter().enumerate().all(|(at, _)| world.case_fields(*id, inside, at).is_empty()) => {
                Data::fields([("type", Data::words("string")), ("enum", Data::Items(cases.iter().map(|case| Data::words(&case.name)).collect()))])
            }
            TypeKind::Cases(cases) => {
                let mut any = Vec::new();
                for (at, case) in cases.iter().enumerate() {
                    let fields = world.case_fields(*id, inside, at);
                    any.push(if fields.is_empty() {
                        Data::fields([("const", Data::words(&case.name))])
                    } else {
                        object(vec![(case.name.clone(), self.record(fields))], vec![Data::words(&case.name)])
                    });
                }
                Data::fields([("anyOf", Data::Items(any))])
            }
            TypeKind::Native => Data::Fields(vec![]),
        };
        self.above.pop();
        let rules: Vec<String> = info.rules.iter().map(|rule| world.why(&rule.tree.why)).collect();
        if let (Data::Fields(fields), false) = (&mut shape, rules.is_empty()) {
            fields.push(("description".into(), Data::Words(rules.join(" "))));
        }
        self.rules.extend(rules);
        if self.again.contains(of) {
            self.defs.push((key.clone(), shape));
            return place(key);
        }
        shape
    }

    fn record(&mut self, fields: Vec<Field>) -> Data {
        let mut must = Vec::new();
        let mut shown = Vec::new();
        for field in fields {
            let inside = self.world.inside(&field.of, self.world.known.option).map(|inside| inside[0].clone());
            if inside.is_none() {
                must.push(Data::words(&field.name));
            }
            shown.push((field.name, self.of(inside.as_ref().unwrap_or(&field.of))));
        }
        object(shown, must)
    }
}
