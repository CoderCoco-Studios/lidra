//! What lets other languages call a library: one function for each that it offers,
//! which takes what it is given as bytes and gives its result as bytes. What stands around
//! it is in `languages/called.c` of the runtime.
//!
//! In the bytes, a whole number and a float have 8, a `Bool` and whether an `Option` holds
//! something 1, and a count or the place of a case 4. A text and what is said as one, such
//! as a `Decimal` or a date, has its count of bytes before it.

use super::*;
use crate::compiler::check::surface::{Access, Offered, Surface};

/// Bytes to add to.
fn room() -> Code {
    call!("text_room", 64)
}

/// Adds to the bytes in `to`.
fn add(value: Code) -> Line {
    set("to", value)
}

/// Ends with `what` unless a step went well.
fn or_give(fine: Code, what: impl Into<Code>) -> Line {
    when(fine.not(), vec![give(what)])
}

fn wrong(what: impl AsRef<[u8]>) -> Code {
    call!("cross_wrong", letters(what))
}

/// Reads one thing into a place.
fn take(function: &str, into: Code) -> Code {
    call!(function, "in", into.place())
}

fn cross_in() -> Of {
    native("cross_in")
}

/// Goes one level deeper, and back before each value that `which` picks is given back.
fn deeper(body: Vec<Line>, which: impl Fn(&Code) -> bool) -> Vec<Line> {
    let back = set("depth", name("depth").minus(1));
    [vec![Line::Do(call!("cross_deeper"))], before_returns(body, &back, &which)].concat()
}

impl Maker<'_> {
    /// Makes the function that every call comes through, and gives its name.
    // @spec CALLED-030, CALLED-031, CALLED-040
    pub fn called(&mut self, surface: &Surface) -> String {
        const NAME: &str = "cross_call";
        let mut arms = Vec::new();
        for (at, function) in surface.functions.iter().enumerate() {
            arms.push((at, self.offered(function, surface)));
        }
        // A value by itself, which its rules are checked on.
        for (at, of) in surface.crossing().enumerate() {
            let (own, takes, puts) = (self.shapes.of(of), self.cross_take(of), self.cross_put(of));
            arms.push((surface.functions.len() + at, vec![later("it", own), give(take(&takes, "it".into()).choose(call!(puts, room(), "it"), Code::None))]));
        }
        // 2 where a call can go deep, and 1 where only tasks need a thread beside the caller's,
        // which then answers when they ask a function of its own.
        let mut deep = Vec::new();
        for function in &surface.functions {
            let goes = function.deep || function.params.iter().map(|param| &param.of).chain([&function.result]).any(|of| self.holds_nests(of));
            let asks = function.params.iter().any(|param| matches!(param.of, Type::Function(_)));
            deep.push(if goes { 2 } else { u8::from(asks) });
        }
        deep.extend(surface.crossing().map(|of| if self.holds_nests(of) { 2 } else { 0 }));
        self.shapes.items.insert("cross_deep".into(), Item::Bytes(deep));
        // What is printed has to be out before the caller prints anything itself.
        let prints = surface.access.iter().any(|access| access.name == "Terminal");
        self.shapes.items.insert("cross_prints".into(), Item::Flag(prints));
        // Naming both makes them part of the library.
        let body = vec![Line::Do("cross_deep".into()), Line::Do("cross_prints".into()), Line::Switch { on: "what".into(), arms, other: None }, give(Code::None)];
        let text = vec![give(call!("cross_take_bytes", "in", "to").and(call!("is_text", name("to").there()).or(wrong("UTF-8 text"))))];
        self.taker("cross_take_text", native("text"), text);
        let takes = vec![(Of::Small, "what".into()), (cross_in(), "in".into())];
        self.shapes.items.insert(NAME.into(), Item::Function(Function::new(Some(native("text")), takes, body)));
        self.errors_out(surface);
        NAME.into()
    }

    /// Lines that give each const that is offered as bytes, in the order they are offered.
    pub fn called_consts(&mut self, surface: &Surface) -> Vec<Line> {
        let mut lines = vec![Line::Do(Code::Size(Of::Native("cross_in")))];
        for id in &surface.consts {
            let of = self.shapes.world.consts[*id].of.clone();
            let (name, puts) = (self.constant(*id), self.cross_put(&of));
            lines.push(Line::Do(call!("cross_print", call!(puts, room(), name))));
        }
        lines
    }

    fn offered(&mut self, function: &Offered, surface: &Surface) -> Vec<Line> {
        let mut lines = Vec::new();
        for (at, param) in function.params.iter().enumerate() {
            let into = || name(format!("a{at}"));
            lines.push(later(into(), self.shapes.of(&param.of)));
            if let Type::Function(given) = &param.of {
                let ask = name(self.cross_ask(given, surface)).cast(Of::Function);
                lines.push(or_give(call!("cross_take_given", "in", ask, into().place()), Code::None));
                continue;
            }
            let read = or_give(take(&self.cross_take(&param.of), into()), Code::None);
            lines.push(match &param.start {
                // @spec CALLED-025
                Some(start) => {
                    let start = self.cross_start(function.id, at, start);
                    Line::If(call!("cross_has", "in").not(), vec![set(into(), call!(start))], vec![read])
                }
                None => read,
            });
        }
        let call = Code::Call(self.function(function.id, &[]), numbered("a", function.params.len()));
        let gives = |made: Code| give(name("failed").choose(Code::None, made));
        if is_nothing(&function.result) {
            lines.extend([Line::Do(call), gives(call!("text_room", 0))]);
            return lines;
        }
        let puts = self.cross_put(&function.result);
        lines.extend([let_("made", self.shapes.of(&function.result), call), gives(call!(puts, room(), "made"))]);
        lines
    }

    /// The function that works out what an input is when nothing is given for it.
    fn cross_start(&mut self, id: FunctionId, at: usize, start: &Value) -> String {
        let name = format!("cross_start_{id}_{at}");
        if self.asked.insert(name.clone()) {
            let info = &self.shapes.world.functions[id];
            let of = info.params[at].of.clone();
            let code = Written { params: vec![], locals: vec![], body: Body { lines: vec![Lined { span: start.span, kind: LineKind::Value(start.clone()) }] } };
            let owner = Owner { file: info.file, purpose: self.purposes[info.file].clone(), counted: None };
            self.plain_function(&name, &info.params[at].name, &code, &Fill::default(), &of, owner);
        }
        name
    }

    /// The code of a function value that asks the caller's language to do the work.
    // @spec CALLED-060
    fn cross_ask(&mut self, given: &FunctionType, surface: &Surface) -> String {
        let of = Type::Function(given.clone().into());
        let shown = self.shapes.world.name(&of);
        let name = format!("cross_ask_{}", &crate::shared::fingerprint::fingerprint(&shown)[..12]);
        if !self.asked.insert(name.clone()) {
            return name;
        }
        let gives = self.gives(&given.result);
        let mut takes = vec![(native("closure"), "self".to_string())];
        let mut body = vec![let_("to", native("text"), room())];
        for (at, (_, of)) in given.params.iter().enumerate() {
            let (puts, own) = (self.cross_put(of), self.shapes.name(of));
            takes.push((code::of(&own), format!("a{at}")));
            body.extend([add(call!(puts, "to", format!("a{at}"))), Line::Do(call!(format!("drop_{own}"), format!("a{at}")))]);
        }
        let input = || code::name("in").place();
        body.extend([later("in", Of::Native("cross_in")), let_("how", Of::Small, call!("cross_ask", "self", "to", input()))]);
        let unfit = || vec![Line::Do(call!("cross_unfit"))];
        if !given.fails.is_empty() {
            self.errors_in(surface);
            let known = given.fails.iter().filter_map(|fail| if let Fail::Known(id) = fail { surface.errors.iter().position(|known| known == id) } else { None });
            let known = known.map(|at| code::name("at").is(at)).reduce(Code::or).unwrap_or(false.into());
            let error = call!("cross_error", input(), "at").into_place("failed");
            let read = call!("cross_count", input(), code::name("at").place());
            let nothing = Line::Return(gives.clone().map(Code::Empty));
            body.push(when(code::name("how").is(1), vec![later("at", Of::Count), when(read.not().or(known.not()).or(error.not()), unfit()), nothing]));
        }
        if let Some(gives) = gives.clone() {
            let takes = self.cross_take(&given.result);
            body.extend([later("made", gives), when(call!(takes, input(), code::name("made").place()).not(), unfit()), give("made")]);
        }
        self.shapes.items.insert(name.clone(), Item::Function(Function::new(gives, takes, body)));
        name
    }

    /// Makes `cross_failed`, which gives an error as bytes: its place, its words, its fields.
    fn errors_out(&mut self, surface: &Surface) {
        let world = self.shapes.world;
        let it = || name("it");
        let words = Code::CallAt { at: it().through("kind").through("words").into(), gives: Some(native("text")), takes: vec![native("error")], given: vec![it()] };
        let mut body = vec![let_("words", native("text"), words)];
        for (at, id) in surface.errors.iter().enumerate() {
            let error = self.error(*id);
            let mut lines = vec![add(call!("cross_text", call!("cross_add_count", "to", at), "words"))];
            for (field, info) in world.errors[*id].fields.iter().enumerate() {
                lines.push(add(call!(self.cross_put(&info.of), "to", it().cast(whole(&error)).through(format!("f{field}")))));
            }
            lines.push(give("to"));
            body.push(when(it().through("kind").is(name(format!("{error}_kind")).place()), lines));
        }
        let unknown = Code::Number(u32::MAX.into(), None);
        body.push(give(call!("cross_text", call!("cross_add_count", "to", unknown), "words")));
        let takes = vec![(native("text"), "to".into()), (native("error"), "it".into())];
        self.shapes.items.insert("cross_failed".into(), Item::Function(Function::new(Some(native("text")), takes, body)));
    }

    /// Makes `cross_error`, which makes an error that a function of the caller's gave.
    fn errors_in(&mut self, surface: &Surface) {
        let world = self.shapes.world;
        if !self.asked.insert("cross_error".into()) {
            return;
        }
        let mut arms = Vec::new();
        for (at, id) in surface.errors.iter().enumerate() {
            let error = self.error(*id);
            let new = call!("make", Code::Size(Of::Whole(error.clone())), format!("{error}_end"));
            let base = || name("made").through("base");
            let mut arm = vec![let_("made", whole(&error), new), set(base().part("kind"), name(format!("{error}_kind")).place())];
            for (field, info) in world.errors[*id].fields.iter().enumerate() {
                arm.push(or_give(take(&self.cross_take(&info.of), name("made").through(format!("f{field}"))), Code::None));
            }
            arm.push(give(base().place()));
            arms.push((at, arm));
        }
        let body = vec![Line::Switch { on: "at".into(), arms, other: None }, give(Code::None)];
        let takes = vec![(cross_in(), "in".into()), (Of::Count, "at".into())];
        self.shapes.items.insert("cross_error".into(), Item::Function(Function::new(Some(native("error")), takes, body)));
    }

    // ---- One type ----

    /// The function that writes a value after some bytes, and leaves the value as it is.
    fn cross_put(&mut self, of: &Type) -> String {
        let name = format!("cross_put_{}", self.shapes.apart(of));
        if self.asked.insert(name.clone()) {
            let body = self.cross_put_body(of);
            let body = if self.nests(of) { deeper(body, |_| true) } else { body };
            let takes = vec![(native("text"), "to".into()), (self.shapes.of(of), "it".into())];
            self.shapes.items.insert(name.clone(), Item::Function(Function::new(Some(native("text")), takes, body)));
        }
        name
    }

    /// The function that reads a value, and gives whether it could.
    fn cross_take(&mut self, of: &Type) -> String {
        let name = format!("cross_take_{}", self.shapes.apart(of));
        if self.asked.insert(name.clone()) {
            let own = self.shapes.of(of);
            let body = self.cross_take_body(of);
            let body = if self.nests(of) { deeper(body, |code| *code == Code::Bool(true)) } else { body };
            self.taker(&name, own, body);
        }
        name
    }

    /// Adds a function that reads bytes into `*to`.
    fn taker(&mut self, name: &str, of: Of, body: Vec<Line>) {
        let takes = vec![(cross_in(), "in".into()), (of.at(), "to".into())];
        self.shapes.items.insert(name.to_string(), Item::Function(Function::new(Some(Of::Bool), takes, body)));
    }

    /// Whether a value of a type can hold others of the same type.
    fn nests(&self, of: &Type) -> bool {
        let world = self.shapes.world;
        let mut seen = HashSet::new();
        let mut waiting = world.parts_of(of);
        while let Some(part) = waiting.pop() {
            if part == *of {
                return true;
            }
            if seen.insert(part.clone()) {
                waiting.extend(world.parts_of(&part));
            }
        }
        false
    }

    /// Whether a value of a type holds any whose own can be inside each other.
    fn holds_nests(&self, of: &Type) -> bool {
        let world = self.shapes.world;
        let mut seen = HashSet::new();
        let mut waiting = vec![of.clone()];
        while let Some(of) = waiting.pop() {
            if self.nests(&of) {
                return true;
            }
            if seen.insert(of.clone()) {
                waiting.extend(world.parts_of(&of));
                if let Type::Function(given) = &of {
                    waiting.extend(given.params.iter().map(|(_, of)| of).chain([&given.result]).cloned());
                }
            }
        }
        false
    }

    fn cross_put_fields(&mut self, fields: &[Field], from: impl Fn(String) -> Code) -> Vec<Line> {
        fields.iter().enumerate().map(|(at, field)| add(call!(self.cross_put(&field.of), "to", from(format!("f{at}"))))).collect()
    }

    fn cross_put_body(&mut self, of: &Type) -> Vec<Line> {
        let world = self.shapes.world;
        let known = world.known;
        let it = || name("it");
        let entry = |part: &str| it().through("entries").item("i").part(part);
        if let Some(said) = world.said(of) {
            let (say, own) = (self.function(said.say, &[]), self.shapes.name(of));
            return vec![Line::Do(call!(format!("keep_{own}"), it())), give(call!("cross_say", "to", call!(say, it())))];
        }
        match of {
            Type::Bool => vec![give(call!("cross_add_byte", "to", it()))],
            Type::Num(Num::Decimal) => vec![give(call!("cross_say", "to", call!("text_add_decimal", call!("text_room", 40), it())))],
            Type::Num(num) if num.is_float() => vec![give(call!("cross_add_float", "to", it()))],
            Type::Num(_) => vec![give(call!("cross_add_int", "to", it().cast(Of::Int)))],
            Type::Text => vec![give(call!("cross_text", "to", it()))],
            Type::Made(id, _) if *id == known.bytes => vec![give(call!("cross_text", "to", it()))],
            Type::Made(id, inside) if *id == known.option => {
                let one = add(call!(self.cross_put(&inside[0]), "to", it().part("value")));
                vec![add(call!("cross_add_byte", "to", it().part("has"))), when(it().part("has"), vec![one]), give("to")]
            }
            Type::Made(id, inside) if *id == known.list => {
                let one = add(call!(self.cross_put(&inside[0]), "to", it().through("items").item("i")));
                vec![add(call!("cross_add_count", "to", it().through("count"))), count("i", it().through("count"), vec![one]), give("to")]
            }
            Type::Made(id, inside) if *id == known.map || *id == known.set => {
                let mut one = vec![when(entry("live").not(), vec![Line::Again]), add(call!(self.cross_put(&inside[0]), "to", entry("key")))];
                one.extend(inside.get(1).map(|value| add(call!(self.cross_put(value), "to", entry("value")))));
                vec![add(call!("cross_add_count", "to", it().through("count"))), count("i", it().through("used"), one), give("to")]
            }
            Type::Made(id, inside) => match &world.types[*id].kind {
                TypeKind::Named(base) => vec![give(call!(self.cross_put(base), "to", it()))],
                TypeKind::Record(fields) => {
                    let fields = world.fill_fields(*id, inside, fields);
                    let plain = self.shapes.is_plain(of);
                    let mut body = self.cross_put_fields(&fields, |field| it().field(plain, field));
                    body.push(give("to"));
                    body
                }
                TypeKind::Cases(_) if self.shapes.is_plain(of) => vec![give(call!("cross_add_count", "to", it()))],
                TypeKind::Cases(cases) => {
                    let mut arms = Vec::new();
                    for at in 0..cases.len() {
                        let own = whole(self.shapes.case(of, at));
                        arms.push((at, self.cross_put_fields(&world.case_fields(*id, inside, at), |field| it().cast(own.clone()).through(field))));
                    }
                    arms.retain(|(_, arm)| !arm.is_empty());
                    let tag = || it().through("tag");
                    vec![add(call!("cross_add_count", "to", tag())), Line::Switch { on: tag(), arms, other: None }, give("to")]
                }
                TypeKind::Native => vec![give("to")],
            },
            _ => vec![give("to")],
        }
    }

    /// Reads fields into `f0`, `f1` and so on.
    fn cross_take_fields(&mut self, fields: &[Field]) -> Vec<Line> {
        let mut lines = Vec::new();
        for (at, field) in fields.iter().enumerate() {
            let into = name(format!("f{at}"));
            lines.extend([later(&into, self.shapes.of(&field.of)), or_give(take(&self.cross_take(&field.of), into), false)]);
        }
        lines
    }

    /// Checks the rules of a type on what was read for it.
    // @spec CALLED-031
    fn cross_rules(&mut self, id: TypeId, inside: &[Type], given: &[(Type, Code)]) -> Vec<Line> {
        let world = self.shapes.world;
        let mut lines = Vec::new();
        for at in 0..world.types[id].rules.len() {
            let (_, _, first, count) = world.rule_of(id, at);
            let given = &given[first..count.map_or(given.len(), |count| first + count)];
            let (rule, error) = (self.rule(id, at, inside), self.error(world.types[id].rules[at].error));
            let broken = vec![set("failed", name(format!("{error}_only")).part("base").place()), give(false)];
            lines.extend(unless_kept(&mut self.shapes, rule, given, broken));
        }
        lines
    }

    /// Reads the limits of what a caller hands over, one after the other. The first way of
    /// them all is no limit, and 0 says that nothing was handed over.
    // @spec CALLED-050
    fn cross_take_access(access: Access) -> Vec<Line> {
        let (kind, small) = (access.name, access.name.to_lowercase());
        let limits = access.limits.iter().enumerate().map(|(at, (limit, _))| (at + 2, vec![set("made", call!(format!("{small}_{limit}"), "made", "name"))]));
        let arms = std::iter::once((1, vec![])).chain(limits).collect();
        let read = call!("cross_part", "in", name("how").place(), 1).not().or(take("cross_take_text", "name".into()).not());
        let one = vec![
            set("count", name("count").minus(1)),
            later("how", Of::Byte),
            later("name", native("text")),
            when(read, vec![give(false)]),
            Line::Switch { on: "how".into(), arms, other: Some(vec![give(wrong(format!("any {kind} to use")))]) },
        ];
        let mut body = vec![later("count", Of::Count), or_give(take("cross_count", "count".into()), false), let_("made", of(kind), name(format!("real_{small}")).place()), Line::While("count".into(), one)];
        if kind == "Network" {
            body.push(Line::Do(call!("need_network")));
        }
        body.extend([set(name("to").there(), "made"), give(true)]);
        body
    }

    // What is read when something is wrong is not let go of here: the end of the call
    // gives back all its memory.
    fn cross_take_body(&mut self, of: &Type) -> Vec<Line> {
        let world = self.shapes.world;
        let known = world.known;
        let own = self.shapes.of(of);
        let into = || name("to").there();
        let done = |value: Code| vec![set(into(), value), give(true)];
        let said_text = || vec![later("said", native("text")), or_give(take("cross_take_text", "said".into()), false)];
        let counted = || vec![later("count", Of::Count), or_give(take("cross_count", "count".into()), false)];
        if let Some(access) = world.access(of) {
            return Self::cross_take_access(access);
        }
        if let Some(said) = world.said(of) {
            let option = self.shapes.of(&world.option(of.clone()));
            let scan = self.function(said.scan, &[]);
            let made = || name("made");
            return [said_text(), vec![let_("made", option, call!(scan, "said")), or_give(made().part("has"), wrong(said.what))], done(made().part("value"))].concat();
        }
        match of {
            Type::Bool => done(call!("cross_has", "in")),
            Type::Num(Num::Decimal) => {
                let read = call!("read_decimal", name("said").through("at"), name("said").through("size"), "to");
                [said_text(), vec![or_give(read, wrong("a Decimal such as 2.50, of at most 34 digits")), give(true)]].concat()
            }
            Type::Num(num) if num.is_float() => [vec![later("n", Of::Float), or_give(call!("cross_part", "in", name("n").place(), 8), false)], done("n".into())].concat(),
            Type::Num(Num::Int | Num::UInt64) => vec![give(call!("cross_part", "in", "to", 8))],
            Type::Num(num) => {
                let (least, most) = num.limits().unwrap_or_default();
                let outside = name("n").less(Code::Number(least, None)).or(name("n").more(Code::Number(most, None)));
                let unfit = when(outside, vec![give(wrong(format!("{} from {least} to {most}", a(num.name()))))]);
                [vec![later("n", Of::Int), or_give(call!("cross_part", "in", name("n").place(), 8), false), unfit], done("n".into())].concat()
            }
            Type::Text => vec![give(call!("cross_take_text", "in", "to"))],
            Type::Made(id, _) if *id == known.bytes => vec![give(call!("cross_take_bytes", "in", "to"))],
            Type::Made(id, inside) if *id == known.option => {
                let read = take(&self.cross_take(&inside[0]), name("to").through("value"));
                vec![set(into(), Code::Empty(own)), or_give(call!("cross_has", "in"), true), set(name("to").through("has"), true), or_give(read, false), give(true)]
            }
            Type::Made(id, inside) if *id == known.list => {
                let there = || name("made").through("count");
                let read = take(&self.cross_take(&inside[0]), name("made").through("items").item(there()));
                let all = Line::While(there().less("count"), vec![or_give(read, false), set(there(), there().plus(1))]);
                [counted(), vec![let_("made", own, call!(self.shapes.native("list_room", inside), "count")), all], done("made".into())].concat()
            }
            Type::Made(id, inside) if *id == known.map || *id == known.set => {
                let [none, has] = ["map_empty", "map_contains"].map(|name| self.shapes.native(name, inside));
                let mut one = vec![set("count", name("count").minus(1))];
                for (part, of) in ["key", "value"].iter().zip(inside) {
                    one.extend([later(*part, self.shapes.of(of)), or_give(take(&self.cross_take(of), name(*part)), false)]);
                }
                let (twice, puts) = match inside.len() {
                    1 => ("a Set with each value once", call!(self.shapes.native("map_add", inside), "made", "key")),
                    _ => ("a Map with each key once", call!(self.shapes.native("map_put", inside), "made", "key", "value")),
                };
                one.extend([when(call!(has, "made", "key"), vec![give(wrong(twice))]), set("made", puts)]);
                [counted(), vec![let_("made", own, call!(none)), Line::While("count".into(), one)], done("made".into())].concat()
            }
            Type::Made(id, inside) => match &world.types[*id].kind {
                TypeKind::Named(base) => {
                    let read = or_give(call!(self.cross_take(base), "in", "to"), false);
                    let rules = self.cross_rules(*id, inside, &[(base.clone(), into())]);
                    [vec![read], rules, vec![give(true)]].concat()
                }
                TypeKind::Record(fields) => {
                    let fields = world.fill_fields(*id, inside, fields);
                    let values = numbered("f", fields.len());
                    let given: Vec<(Type, Code)> = fields.iter().map(|field| field.of.clone()).zip(values.clone()).collect();
                    let read = [self.cross_take_fields(&fields), self.cross_rules(*id, inside, &given)].concat();
                    [read, self.shapes.record_of(of, values, done)].concat()
                }
                TypeKind::Cases(cases) => {
                    let read = vec![later("tag", Of::Count), or_give(take("cross_count", "tag".into()), false)];
                    let unfit = wrong(format!("one of the {} cases of {}", cases.len(), world.name(of)));
                    if self.shapes.is_plain(of) {
                        return [read, vec![when(name("tag").by(By::AtLeast, cases.len()), vec![give(unfit)])], done("tag".into())].concat();
                    }
                    let mut arms = Vec::new();
                    for at in 0..cases.len() {
                        let fields = world.case_fields(*id, inside, at);
                        if fields.is_empty() {
                            arms.push((at, done(name(self.shapes.case(of, at)).place())));
                            continue;
                        }
                        let read = self.cross_take_fields(&fields);
                        let filled = set_fields("made", numbered("f", fields.len()));
                        arms.push((at, [read, self.shapes.case_room(of, at), filled, done(name("made").cast(own.clone()))].concat()));
                    }
                    [read, vec![Line::Switch { on: "tag".into(), arms, other: None }, give(unfit)]].concat()
                }
                TypeKind::Native => vec![give(false)],
            },
            _ => vec![give(false)],
        }
    }
}
