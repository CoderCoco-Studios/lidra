//! Turns what gives a value into steps.

use super::*;

impl Writer<'_, '_> {
    /// Writes what works out a value, and gives the variable that holds it.
    /// `last` says whether the function ends right after it.
    pub(super) fn value(&mut self, value: &Value, last: bool) -> Var {
        let around = self.line;
        self.from(self.place(value.span));
        let made = self.work_out(value, last);
        // What uses the value stands where it did.
        self.from(around);
        if value.of == Type::Never {
            self.push(Op::Stop { line: Line::Never, args: vec![] });
        }
        made
    }

    fn work_out(&mut self, value: &Value, last: bool) -> Var {
        let (of, span) = (self.of(value), value.span);
        match &value.kind {
            Kind::Number(digits) => {
                let code = number(digits, false, of.num().unwrap_or(Num::Int));
                self.give(&of, code, vec![])
            }
            Kind::Bool(value) => self.give(&of, *value, vec![]),
            Kind::Text(parts) => self.text(parts, span),
            Kind::Local(id) => *id,
            Kind::Const(id) => self.constant_value(*id, &of),
            Kind::Unwrap(inner) => self.value(inner, false),
            Kind::Field(..) | Kind::ErrorField(..) => match self.spot(value) {
                Some(spot) => self.read(&spot, &of),
                None => self.nothing(),
            },
            // Only a call is given one, and it asks for the place itself.
            Kind::Lend { name, .. } => *name,
            Kind::Named(id, generics) => {
                let types: Vec<Type> = generics.iter().map(|of| self.fill.of_type(of)).collect();
                self.maker.opens(*id, &types, span);
                let name = self.maker.function(*id, &types).replacen("f_", "v_", 1);
                self.maker.ask(&name, Job::Named(name.clone(), *id, types));
                self.give(&of, code::name(name).place(), vec![])
            }
            Kind::Function(closure) => self.closure(closure, &of),
            Kind::List(items) => self.list(items, &of),
            Kind::Map(pairs) => self.map(pairs, &of),
            Kind::Call { function, generics, args, safe } => self.call(span, *function, generics, args, *safe, last, &of),
            Kind::CallValue { function, args } => self.call_value(span, function, args, &of),
            Kind::Record { fields, rules } => {
                let made = self.all(&fields.iter().collect::<Vec<_>>());
                self.record(span, &value.of, &made, *rules)
            }
            Kind::Case { case, fields } => {
                let made = self.all(&fields.iter().collect::<Vec<_>>());
                self.case(&of, *case, made)
            }
            Kind::Wrap(inner, rules) => {
                let made = self.value(inner, false);
                self.keep_rules(span, &value.of, &[made], *rules);
                made
            }
            Kind::Error { error, fields } => {
                let made = self.all(&fields.iter().collect::<Vec<_>>());
                self.error(*error, made)
            }
            Kind::Message(on) => {
                let spot = self.spot_or_made(on);
                let mut args = vec![];
                let code = Self::spelled(&spot, &mut args);
                self.give(&Type::Text, of_kind("words", native("text"), code), args)
            }
            Kind::Item(on, key) => {
                let owner = self.of(on);
                let get = self.finder("get", &owner);
                let spots = self.looks(&[on, key]);
                let mut args = vec![];
                let given = spots.iter().map(|spot| Self::spelled(spot, &mut args)).collect();
                self.give(&of, Code::Call(get, given), args)
            }
            Kind::Negative(inner) => self.negative(inner, &of, span),
            Kind::Sum { op, left, right, safe } => self.sum(span, *op, left, right, *safe, &of),
            Kind::Shown(inner) => {
                let made = self.value(inner, false);
                let mut args = vec![];
                let code = self.shown(made, &mut args);
                self.give(&of, code, args)
            }
            Kind::Compare { op, left, right } => {
                let spots = self.looks(&[left, right]);
                let of = self.of(left);
                self.compared(op, &spots, &of)
            }
            Kind::Not(inner) => {
                let made = self.value(inner, false);
                self.give(&of, Code::Var(made).not(), vec![])
            }
            Kind::Both(..) | Kind::Either(..) | Kind::Is(..) => self.truth(value),
            Kind::Else(first, other) => self.otherwise(first, other, &of, span, last),
            Kind::Widen(inner) => self.widen(inner, &of),
            Kind::Narrow { value: inner, clamp } => self.narrow(span, inner, *clamp, &of),
            Kind::Range { from, end, whole } => {
                let ends = self.all(&[from, end]);
                self.give(&of, code::made(code::of("Range"), vec![Code::Var(ends[0]), Code::Var(ends[1]), (*whole).into()]), vec![])
            }
            Kind::Copy { of: on, fields, rules } => self.copy(span, on, fields, *rules),
            Kind::Try(inner) => self.tried(inner, span, last),
            Kind::Fail(inner) => {
                let made = self.value(inner, false);
                self.act(vec![set("failed", Code::Arg(0))], vec![(made, Mode::Own)]);
                self.push(Op::Jump(self.out));
                self.nothing()
            }
            Kind::Bug(parts) => {
                let made = self.text(parts, span);
                let site = self.site(span);
                self.push(Op::Stop { line: Line::Do(call!("bug_text", Code::Arg(0), site)), args: vec![(made, Mode::Borrow)] });
                self.nothing()
            }
            // @spec ACCESS-007, ACCESS-013
            Kind::Exit { code, words, codes } => {
                let given: Vec<&Value> = [code].into_iter().chain(words).map(|value| &**value).collect();
                let made = self.all(&given);
                let site = self.site(span);
                let words = if made.len() > 1 { Code::Arg(1) } else { Code::None };
                // The codes that it may have, in two numbers of 63 bits.
                let half = |from: u32| (codes >> from) as i64 & i64::MAX;
                let line = Line::Do(call!("leave", Code::Arg(0), words, half(0), half(63), site));
                self.push(Op::Stop { line, args: made.into_iter().map(|var| (var, Mode::Borrow)).collect() });
                self.nothing()
            }
            Kind::If { test, then, other } => self.condition(span, test, then, other.as_ref(), last, &of),
            Kind::Match(found) => self.matching(found, last, &of),
            Kind::Return(given) => {
                let made = given.as_ref().map(|value| self.value(value, self.withs.is_empty()));
                let made = self.leaves_with(made);
                self.close(0);
                self.give_back();
                self.push(Op::Return(made));
                self.nothing()
            }
            Kind::Break | Kind::Continue => {
                if let Some((end, turn)) = self.loops.last().copied() {
                    let inside = self.withs.iter().position(|(.., loops)| *loops >= self.loops.len());
                    self.close(inside.unwrap_or(self.withs.len()));
                    self.push(Op::Jump(if matches!(value.kind, Kind::Break) { end } else { turn }));
                }
                self.nothing()
            }
            Kind::Run { terminal, read, show, start: given_start, save } => self.run_app(terminal, read, show, given_start.as_deref(), save.as_deref()),
            // @spec TEST-020
            Kind::Start(given) => self.whole_program(given, &value.of, span),
            // @spec TESTLIB-001
            Kind::MadeUp(given) => self.made_up(given, &value.of, span),
            // @spec STR-042
            Kind::After { state, action } => {
                let given = self.all(&[state, action]);
                let act = self.maker.act();
                let fail = self.failing(value.span);
                self.called(&value.of, call!(act, Code::Arg(0), Code::Arg(1)), given.into_iter().map(|var| (var, Mode::Own)).collect(), fail)
            }
            Kind::With { opens, body } => self.with(opens, body, &of),
            Kind::Together(lines) => self.together(lines),
            Kind::Wrong => {
                self.push(Op::Stop { line: Line::Do(call!("abort")), args: vec![] });
                self.nothing()
            }
        }
    }

    /// The value of a const: the number itself where it is one, or what holds it.
    fn constant_value(&mut self, id: ConstId, of: &Type) -> Var {
        let code = &self.maker.shapes.world.consts[id].code.body.lines;
        if let [Lined { kind: LineKind::Value(value), .. }] = &code[..] {
            // The output can work better with a number that it sees.
            if matches!(value.kind, Kind::Number(_) | Kind::Bool(_)) || matches!(&value.kind, Kind::Negative(inner) if matches!(inner.kind, Kind::Number(_))) {
                return self.value(value, false);
            }
        }
        let code = self.maker.constant(id).into();
        self.read(&Spot { base: None, code }, of)
    }

    /// A number with a minus before it.
    fn negative(&mut self, inner: &Value, of: &Type, span: Span) -> Var {
        let num = of.num().unwrap_or(Num::Int);
        if let Kind::Number(digits) = &inner.kind {
            return self.give(of, number(digits, true, num), vec![]);
        }
        let made = self.value(inner, false);
        let made = Code::Var(made);
        let code = match num {
            Num::Decimal => call!("minus", made),
            Num::Float | Num::Float32 => Code::Minus(made.into()),
            _ => call!(if num == Num::UInt64 { "uint_subtract" } else { "int_subtract" }, 0, made, self.site(span)),
        };
        self.give(of, code, vec![])
    }

    /// Whether a test holds, as a value.
    fn truth(&mut self, value: &Value) -> Var {
        let result = self.new_var(&Type::Bool);
        self.block(|writer, done| {
            writer.block(|writer, no| {
                writer.test(value, no);
                writer.act(vec![set(Code::Var(result), true)], vec![]);
                writer.push(Op::Jump(done));
            });
            writer.act(vec![set(Code::Var(result), false)], vec![]);
        });
        result
    }

    /// What is there, or else another value.
    fn otherwise(&mut self, first: &Value, other: &Value, of: &Type, span: Span, last: bool) -> Var {
        let option = self.value(first, false);
        let result = self.new_var(of);
        let mut there = vec![];
        let mut missing = vec![];
        let spot = self.spot_of(option).with(|option| option.part("has"));
        let mut args = vec![];
        let test = Self::spelled(&spot, &mut args);
        there.extend(self.steps(|writer| writer.seen(What::There, span)));
        there.push(Op::Give { to: result, value: Code::Arg(0).part("value"), args: vec![(option, Mode::Own)], fail: None, how: How::New });
        missing.extend(self.steps(|writer| {
            writer.seen(What::Missing, span);
            let made = writer.value(other, last);
            writer.set(result, made);
        }));
        self.push(Op::If { test, args, then: there, other: missing });
        result
    }

    /// A number in another number type that holds it exactly.
    fn widen(&mut self, inner: &Value, of: &Type) -> Var {
        if let Kind::Number(digits) = &inner.kind {
            return self.give(of, number(digits, false, of.num().unwrap_or(Num::Int)), vec![]);
        }
        let from = self.of(inner).num().unwrap_or(Num::Int);
        let made = self.value(inner, false);
        let made = Code::Var(made);
        let code = match (from, of.num().unwrap_or(Num::Int)) {
            (Num::UInt64, Num::Decimal) => call!("decimal_of_uint", made),
            (Num::Decimal, Num::Decimal) => made,
            (_, Num::Decimal) => call!("decimal_of", made),
            (Num::Decimal, _) => call!("decimal_to_float", made),
            _ => made,
        };
        self.give(of, code, vec![])
    }

    /// A value that may fail, whose failure leaves the function.
    fn tried(&mut self, inner: &Value, span: Span, last: bool) -> Var {
        let (fail, leaves, mut made) = (self.fail, self.leaves, 0);
        self.seen_leaving(What::Failed, span, self.out, |writer, out| {
            writer.fail = out;
            if writer.out == FAILED {
                writer.leaves = (out, Some(span));
            }
            made = writer.value(inner, last);
            writer.seen(What::Well, span);
        });
        (self.fail, self.leaves) = (fail, leaves);
        let of = self.of(inner);
        if is_nothing(&self.types[made]) && !is_nothing(&of) {
            // It went back to the top, and nothing comes here.
            let empty = Code::Empty(self.maker.shapes.of(&of));
            return self.give(&of, empty, vec![]);
        }
        made
    }

    /// The loop of an app.
    fn run_app(&mut self, terminal: &Value, read: &Value, show: &Value, given_start: Option<&Value>, save: Option<&Value>) -> Var {
        let parts: Vec<&Value> = [terminal, read, show].into_iter().chain(given_start).chain(save).collect();
        let given = self.all(&parts);
        let Some(app) = self.maker.shapes.world.app else { return self.nothing() };
        let start = self.maker.start();
        self.maker.act();
        let of = [app.state, app.action].map(|id| Type::Made(id, vec![]));
        let run = self.maker.shapes.native("run_app", &of);
        let begins = if given_start.is_some() { Code::Arg(3) } else { call!(start) };
        let saves = if save.is_some() { Code::Arg(given.len() - 1) } else { Code::None };
        let mode = |at: usize| if at == 3 && given_start.is_some() { Mode::Own } else { Mode::Borrow };
        let args = given.iter().enumerate().map(|(at, var)| (*var, mode(at))).collect();
        self.run(call!(run, Code::Arg(0), begins, Code::Arg(1), Code::Arg(2), saves), args);
        self.nothing()
    }

    /// The whole program, started by a test.
    fn whole_program(&mut self, given: &[Option<Value>], of: &Type, span: Span) -> Var {
        let start = self.maker.start_of_test();
        let there: Vec<&Value> = given.iter().flatten().collect();
        let mut made = self.all(&there).into_iter();
        let mut args = vec![];
        let world = self.maker.shapes.world;
        let params = world.main().map_or(vec![], |main| main.params.iter().map(|param| world.access_kind(&param.of).unwrap_or_default().to_lowercase()).collect());
        let codes = given
            .iter()
            .zip(&params)
            .map(|(given, of)| match given {
                Some(_) => {
                    args.extend(made.next().map(|var| (var, Mode::Own)));
                    Code::Arg(args.len() - 1)
                }
                None => mock_access(of),
            })
            .collect();
        self.calls_library(span);
        self.called(of, Code::Call(start.into(), codes), args, None)
    }

    /// Data made up for a test, with the fields that are given.
    fn made_up(&mut self, given: &[Option<Value>], of: &Type, span: Span) -> Var {
        let there: Vec<&Value> = given.iter().flatten().collect();
        let args: Vec<_> = self.all(&there).into_iter().map(|var| (var, Mode::Own)).collect();
        self.maker.rules_in(of);
        let make = self.maker.shapes.mock_name(of, given.iter().map(Option::is_some).collect());
        self.calls_library(span);
        self.called(of, Code::Call(make, uses(args.len())), args, None)
    }

    /// A variable for what gives nothing.
    pub(super) fn nothing(&mut self) -> Var {
        self.new_var(&Type::Nothing)
    }

    // ---- Texts, lists and maps ----

    // @spec LANG-031, EXPR-004
    fn text(&mut self, parts: &[TextPart], _span: Span) -> Var {
        let whole: Option<String> = parts.iter().map(|part| if let TextPart::Plain(text) = part { Some(text.as_str()) } else { None }).collect();
        if let Some(whole) = whole {
            let code = self.maker.text(&whole);
            return self.give(&Type::Text, code, vec![]);
        }
        let inserts: Vec<&Value> = parts.iter().filter_map(|part| if let TextPart::Insert(value) = part { Some(value) } else { None }).collect();
        // What the text starts with may have room for the rest of it.
        let grows = matches!(&parts[0], TextPart::Insert(value) if self.of(value) == Type::Text);
        let first = if grows { Some(self.all(&inserts[..1])[0]) } else { None };
        let first = first.map(|first| if inserts[1..].iter().any(|value| changes(value)) { self.read(&self.spot_of(first), &Type::Text) } else { first });
        if let (Some(first), 1) = (first, parts.len()) {
            return first;
        }
        let mut spots = self.looks(&inserts[usize::from(grows)..]).into_iter();
        let mut to = match first {
            Some(first) => first,
            None => self.give(&Type::Text, call!("text_room", room_of(parts)), vec![]),
        };
        let mut inserts = inserts[usize::from(grows)..].iter();
        for part in &parts[usize::from(grows)..] {
            let mut args = vec![(to, Mode::Own)];
            let code = if let TextPart::Plain(text) = part {
                call!("text_put", Code::Arg(0), letters(text), text.len())
            } else {
                let (Some(spot), Some(value)) = (spots.next(), inserts.next()) else { break };
                let of = self.of(value);
                let from = Self::spelled(&spot, &mut args);
                match of {
                    Type::Num(Num::Decimal) => call!("text_add_decimal", Code::Arg(0), from),
                    Type::Num(Num::UInt64) => call!("text_add_uint", Code::Arg(0), from),
                    Type::Num(num) if num.is_float() => call!("text_add_float", Code::Arg(0), from, num == Num::Float32),
                    Type::Num(_) => call!("text_add_int", Code::Arg(0), from),
                    _ => call!("text_add", Code::Arg(0), from),
                }
            };
            to = self.give(&Type::Text, code, args);
        }
        to
    }

    fn list(&mut self, items: &[Value], of: &Type) -> Var {
        let room = self.owner_native("list_room", of);
        let mut list = self.give(of, call!(room, items.len()), vec![]);
        for item in items {
            let made = self.value(item, false);
            let next = self.new_var(of);
            let given = if self.vars[made].of == "Unit" { code::made(code::of("Unit"), vec![]) } else { Code::Arg(1) };
            let place = Code::To.through("items").item(Code::To.through("count").next());
            self.fill_in(next, vec![set(Code::To, Code::Arg(0)), set(place, given)], vec![(list, Mode::Own), (made, Mode::Own)]);
            list = next;
        }
        list
    }

    fn map(&mut self, pairs: &[(Value, Value)], of: &Type) -> Var {
        let [empty, put] = ["map_empty", "map_put"].map(|name| self.owner_native(name, of));
        let mut map = self.give(of, call!(empty), vec![]);
        for (key, value) in pairs {
            let made = self.all(&[key, value]);
            map = self.give(of, Code::Call(put.clone(), uses(3)), vec![(map, Mode::Own), (made[0], Mode::Own), (made[1], Mode::Own)]);
        }
        map
    }

    // ---- Calls ----

    fn call(&mut self, span: Span, id: FunctionId, generics: &[Type], args: &[Value], safe: bool, last: bool, of: &Type) -> Var {
        let info = &self.maker.shapes.world.functions[id];
        let types: Vec<Type> = generics.iter().map(|of| self.fill.of_type(of)).collect();
        if let Some(native) = &info.tree.native {
            // The errors that the runtime gives back itself must be there.
            let known: Vec<ErrorId> = info.fails.iter().filter_map(|fail| if let Fail::Known(id) = fail { Some(*id) } else { None }).collect();
            let fails = !info.fails.is_empty();
            known.into_iter().for_each(|id| {
                self.maker.error(id);
            });
            // Every error has one type there, so only the types of values are named.
            let types: Vec<Type> = types.into_iter().zip(&info.generics).filter(|(_, id)| !self.maker.shapes.world.generics[**id].errors).map(|(of, _)| of).collect();
            return self.call_native(span, id, native, &types, args, safe, fails, of);
        }
        let given = self.given(&args.iter().collect::<Vec<_>>());
        let itself = self.itself.as_ref().is_some_and(|(this, with)| *this == id && *with == types);
        let params = &info.code.params;
        let own = args.iter().zip(params).all(|(arg, param)| if let Kind::Lend { name, path } = &arg.kind { name == param && path.is_empty() } else { true });
        if let (true, true, true, Some(top)) = (last, itself, own, self.top) {
            return self.start_again(&given.args, id, top);
        }
        if last && self.can_hand_on(info, of) && !self.maker.shapes.world.swapped.contains(&id) {
            return self.hand_on(id, types, given, of);
        }
        let on_network = |of: &Type| matches!(of, Type::Made(id, _) if ["Network", "Program"].contains(&self.maker.shapes.world.types[*id].name.as_str()));
        if info.file == 0 && info.params.first().is_some_and(|on| self.maker.shapes.world.closing(&on.of).is_some() || (self.owner.file > 0 && on_network(&on.of))) {
            self.calls_library(span);
        }
        self.maker.opens(id, &types, span);
        let name = self.maker.function(id, &types);
        self.chance(span, id, args);
        let code = Code::Call(name, given.codes);
        let fail = if info.fails.is_empty() { None } else { self.failing(span) };
        self.called_with(of, given.before, code, given.args, fail)
    }

    /// Whether this function can end by having whoever called it call another in its place:
    /// both are `recursive`, and nothing is left to do here after the call.
    fn can_hand_on(&self, other: &FunctionInfo, of: &Type) -> bool {
        let free = self.top.is_some() && self.lent.is_empty() && self.withs.is_empty() && self.state.is_none() && self.kept.is_none();
        let lends = other.code.params.iter().any(|param| other.code.locals[*param].lent);
        let swapped = self.itself.as_ref().is_some_and(|(id, _)| self.maker.shapes.world.swapped.contains(id));
        free && !swapped && !lends && other.tree.recursive.is_some() && *of == self.result && (other.fails.is_empty() || self.fail == self.leaves.0)
    }

    /// Leaves what another function is given, for whoever called this one to call it.
    // @spec LLVM-040
    fn hand_on(&mut self, id: FunctionId, types: Vec<Type>, given: super::lend::Given, of: &Type) -> Var {
        self.hands_on = true;
        self.seen_last();
        let called = self.maker.function(id, &types);
        let turn = format!("{called}__turn");
        self.maker.ask(&turn, Job::Turn(turn.clone(), id, types));
        let whole_given = turn_given(&turn);
        let room = call!("room_for", 0, Code::Size(Of::Whole(whole_given.clone())), 1, 0);
        let mut lines = [given.before, vec![let_("left", whole(&whole_given), room)]].concat();
        lines.extend(given.codes.into_iter().enumerate().map(|(at, code)| set(name("left").through(format!("a{at}")), code)));
        lines.extend([set("turn_holds", "left"), set("turn_code", name(turn))]);
        self.act(vec![Line::Scope(lines)], given.args);
        let to = self.new_var(of);
        if !is_nothing(of) {
            let empty = Code::Empty(self.maker.shapes.of(&self.types[to].clone()));
            self.put(to, empty, vec![], How::New);
        }
        to
    }

    /// Lets another task go first in a test, before this one uses what tasks share.
    // @spec RACE-002
    fn chance(&mut self, span: Span, id: FunctionId, args: &[Value]) {
        let world = self.maker.shapes.world;
        let info = &world.functions[id];
        if self.owner.file == 0 {
            return;
        }
        let from_library = world.trees[info.file].library.is_some();
        let shares = args.first().is_some_and(|on| matches!(&on.of, Type::Made(id, _) if world.types[*id].file == 0 && (world.is_access(*id) || ["Locked", "Queue"].contains(&world.types[*id].name.as_str()))));
        if !from_library && !(info.file == 0 && shares) {
            return;
        }
        let on = args.first().map_or(String::new(), |on| world.files.written(on.span));
        let words = match info.tree.native.as_deref().unwrap_or_default().split(' ').next().unwrap_or_default() {
            "locked_value" | "queue_waiting" => format!("looks at {on}"),
            "locked_change" | "locked_put" | "locked_list_change" | "locked_map_change" => format!("changes {on}"),
            "queue_put" => format!("puts one into {on}"),
            "queue_next" => format!("takes one from {on}"),
            "queue_finish" => format!("finishes {on}"),
            _ => format!("runs {}", world.files.written(span)),
        };
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let words = if words.chars().count() > 60 { words.chars().take(57).collect::<String>() + "..." } else { words };
        let site = self.site(span);
        self.act(vec![Line::Chance { site, words }], vec![]);
    }

    /// Makes a call whose value may be nothing.
    fn called(&mut self, of: &Type, call: Code, args: Args, fail: Option<Label>) -> Var {
        self.called_with(of, vec![], call, args, fail)
    }

    /// Makes a call after lines that find the places it is lent.
    fn called_with(&mut self, of: &Type, before: Vec<Line>, call: Code, args: Args, fail: Option<Label>) -> Var {
        let to = self.new_var(of);
        let nothing = is_nothing(of);
        if before.is_empty() && !nothing {
            self.push(Op::Give { to, value: call, args, fail, how: How::New });
            return to;
        }
        let last = if nothing { Line::Do(call) } else { set(Code::To, call) };
        let lines = if before.is_empty() { vec![last] } else { vec![Line::Scope([before, vec![last]].concat())] };
        self.push(Op::Do { to: Some(to).filter(|_| !nothing), lines, args, fail });
        to
    }

    /// A call that takes this one's place is the last that it knows of what it tries.
    // @spec COVER-010
    fn seen_last(&mut self) {
        if let (_, Some(span)) = self.leaves {
            self.seen(What::Well, span);
            self.seen(What::Failed, span);
        }
    }

    /// The last thing a function does is call itself, so it goes back to its top.
    // @spec FLOW-046, MEM-030
    fn start_again(&mut self, given: &Args, id: FunctionId, top: Label) -> Var {
        let params = self.maker.shapes.world.functions[id].code.params.clone();
        let mut held = Vec::new();
        for (var, mode) in given {
            if *mode == Mode::Borrow {
                // The place that this was lent is lent on as it is.
                held.push(*var);
                continue;
            }
            // A parameter may be given to another, so all are read before any changes.
            let of = self.types[*var].clone();
            let next = self.new_var(&of);
            self.set(next, *var);
            held.push(next);
        }
        for (param, var) in params.into_iter().zip(held) {
            if param != var {
                self.set(param, var);
            }
        }
        self.seen_last();
        self.push(Op::Again(top));
        self.nothing()
    }

    fn call_value(&mut self, span: Span, function: &Value, args: &[Value], of: &Type) -> Var {
        let Type::Function(info) = self.of(function) else { return self.nothing() };
        let all: Vec<&Value> = std::iter::once(function).chain(args).collect();
        let given = self.given(&all);
        let takes = std::iter::once(native("closure")).chain(info.params.iter().map(|(_, of)| self.maker.shapes.of(&self.fill.of_type(of)))).collect();
        let gives = if is_nothing(of) { None } else { Some(self.maker.shapes.of(of)) };
        let code = Code::CallAt { at: Code::Arg(0).through("code").into(), gives, takes, given: given.codes };
        let mut args = given.args;
        args[0].1 = Mode::Borrow;
        let fail = if info.fails.is_empty() { None } else { self.failing(span) };
        self.called_with(of, given.before, code, args, fail)
    }

    fn call_native(&mut self, span: Span, id: FunctionId, native: &str, types: &[Type], args: &[Value], safe: bool, fails: bool, of: &Type) -> Var {
        if self.owner.file > 0 && args.first().is_some_and(|on| self.maker.shapes.world.closing(&on.of).is_some()) {
            self.calls_library(span);
        }
        // A small number can change without a lock.
        // @spec TOG-036
        let small = matches!(types.first().map(|of| self.maker.shapes.plain(of)), Some(Type::Bool | Type::Num(_))) && types.first().is_some_and(|of| self.maker.shapes.plain(of) != Type::DECIMAL);
        let native = if small { native.replace("locked_change ", "locked_step ").replace("locked_value ", "locked_look ") } else { native.to_string() };
        let (name, modes, wants_site) = self.maker.native(&native, types);
        let own: Vec<bool> = (0..args.len()).map(|at| modes.as_bytes().get(at) == Some(&b'o')).collect();
        let mut given = vec![];
        let mut codes = vec![];
        let mut before = vec![];
        if args.iter().any(|arg| matches!(arg.kind, Kind::Lend { .. })) {
            let all = self.given(&args.iter().collect::<Vec<_>>());
            (before, codes, given) = (all.before, all.codes, all.args);
            for (code, _) in codes.iter().zip(&own).filter(|(_, own)| !**own) {
                if let Code::Arg(at) = code {
                    given[*at].1 = Mode::Borrow;
                }
            }
        } else if own.contains(&true) {
            let made = self.all(&args.iter().collect::<Vec<_>>());
            for (var, own) in made.into_iter().zip(&own) {
                codes.push(Code::Arg(given.len()));
                given.push((var, if *own { Mode::Own } else { Mode::Borrow }));
            }
        } else {
            let spots = self.looks(&args.iter().collect::<Vec<_>>());
            for spot in &spots {
                codes.push(Self::spelled(spot, &mut given));
            }
        }
        let divides = ["int_div", "int_rem", "decimal_div", "decimal_rem"].contains(&name.as_str());
        if divides && !safe {
            let by = codes[1].clone();
            let zero = if name.starts_with("int") { by.is(0) } else { call!("is_zero", by) };
            self.fail_if(span, zero, self.maker.shapes.world.known.divide_by_zero);
        }
        self.chance(span, id, args);
        if wants_site {
            codes.push(self.site(span));
        }
        let fail = if fails && !divides { self.failing(span) } else { None };
        self.called_with(of, before, Code::Call(name, codes), given, fail)
    }

    /// Gives back an error that holds nothing if a test on plain values holds.
    // @spec ERR-020, ERR-021
    fn fail_if(&mut self, span: Span, test: Code, error: ErrorId) {
        let fail = self.failing(span).unwrap_or(FAILED);
        let name = self.maker.error(error);
        let then = vec![Op::Do { to: None, lines: vec![set("failed", only(&name))], args: vec![], fail: None }, Op::Jump(fail)];
        self.push(Op::If { test, args: vec![], then, other: vec![] });
    }

    // @spec EXPR-083, EXPR-084
    fn closure(&mut self, closure: &Closure, of: &Type) -> Var {
        self.made += 1;
        let name = format!("{}_fn{}", self.name, self.made);
        self.maker.ask(&name, Job::Closure(name.clone(), closure.clone(), self.fill.clone(), self.owner.clone()));
        if closure.takes.is_empty() {
            return self.give(of, code::name(name).place(), vec![]);
        }
        let it = || code::name("it");
        let base = |part: &str| it().through("base").part(part);
        let mut lines = vec![let_("it", whole(&name), call!("make", Code::Size(Of::Whole(name.clone())), format!("{name}_end")))];
        lines.push(set(base("code"), code::name(format!("{name}_code")).cast(Of::Function)));
        lines.push(set(base("share"), format!("{name}_share")));
        lines.push(set(base("same"), if self.maker.draws || self.owner.file == 0 { format!("{name}_same").into() } else { Code::None }));
        lines.extend((0..closure.takes.len()).map(|at| set(it().through(format!("t{at}")), Code::Arg(at))));
        lines.push(set(Code::To, it().through("base").place()));
        let args = closure.takes.iter().map(|(outside, _)| (*outside, Mode::Own)).collect();
        let to = self.new_var(of);
        self.fill_in(to, vec![Line::Scope(lines)], args);
        to
    }

    // ---- Records, cases and errors ----

    pub(super) fn case(&mut self, of: &Type, case: usize, fields: Vec<Var>) -> Var {
        let lines = self.maker.case_code(of, case, uses(fields.len()), Code::To);
        let to = self.new_var(of);
        self.fill_in(to, lines, fields.into_iter().map(|var| (var, Mode::Own)).collect());
        to
    }

    pub(super) fn error(&mut self, id: ErrorId, fields: Vec<Var>) -> Var {
        let name = self.maker.error(id);
        if fields.is_empty() {
            return self.give(&Type::AnyError, only(&name), vec![]);
        }
        let it = || code::name("it");
        let mut lines = vec![let_("it", whole(&name), call!("make", Code::Size(Of::Whole(name.clone())), format!("{name}_end")))];
        lines.push(set(it().through("base").part("kind"), code::name(format!("{name}_kind")).place()));
        lines.extend(set_fields("it", uses(fields.len())));
        lines.push(set(Code::To, it().through("base").place()));
        let to = self.new_var(&Type::AnyError);
        self.fill_in(to, vec![Line::Scope(lines)], fields.into_iter().map(|var| (var, Mode::Own)).collect());
        to
    }

    // @spec DATA-007, DATA-008, TYPE-025
    pub(super) fn keep_rules(&mut self, span: Span, of: &Type, fields: &[Var], rules: Rules) {
        let Type::Made(id, inside) = self.fill.of_type(of) else { return };
        if rules != Rules::Run {
            return;
        }
        for at in 0..self.maker.shapes.world.types[id].rules.len() {
            let holds = self.rule_holds(id, at, &inside, fields);
            self.fail_if(span, Code::Var(holds).not(), self.maker.shapes.world.types[id].rules[at].error);
        }
    }

    pub(super) fn rule_holds(&mut self, id: TypeId, at: usize, inside: &[Type], fields: &[Var]) -> Var {
        let name = self.maker.rule(id, at, inside);
        let (_, _, first, count) = self.maker.shapes.world.rule_of(id, at);
        let fields = &fields[first..count.map_or(fields.len(), |count| first + count)];
        self.give(&Type::Bool, Code::Call(name, uses(fields.len())), fields.iter().map(|var| (*var, Mode::Own)).collect())
    }

    fn record(&mut self, span: Span, of: &Type, fields: &[Var], rules: Rules) -> Var {
        self.keep_rules(span, of, fields, rules);
        let of = self.fill.of_type(of);
        let args = fields.iter().map(|var| (*var, Mode::Own)).collect();
        if self.maker.shapes.is_plain(&of) {
            let own = self.maker.shapes.of(&of);
            return self.give(&of, code::made(own, uses(fields.len())), args);
        }
        let mut lines = vec![set(Code::To, self.maker.shapes.room(&of))];
        lines.extend((0..fields.len()).map(|at| set(Code::To.through(format!("f{at}")), Code::Arg(at))));
        let to = self.new_var(&of);
        self.fill_in(to, lines, args);
        to
    }

    // @spec DATA-009
    fn copy(&mut self, span: Span, on: &Value, fields: &[(usize, Value)], rules: Rules) -> Var {
        let all: Vec<&Value> = std::iter::once(on).chain(fields.iter().map(|(_, value)| value)).collect();
        let made = self.all(&all);
        let of = self.of(on);
        let fields: Vec<usize> = fields.iter().map(|(index, _)| self.place_of(&on.of, *index)).collect();
        let (plain, name) = (self.maker.shapes.is_plain(&of), self.maker.shapes.name(&of));
        if rules == Rules::Run {
            let Type::Made(id, inside) = &of else { return self.nothing() };
            let count = self.maker.shapes.world.fields(*id, inside).map_or(0, |fields| fields.len());
            let given: Vec<Var> = (0..count)
                .map(|index| match fields.iter().position(|field| *field == index) {
                    Some(at) => made[at + 1],
                    None => self.read(&self.spot_of(made[0]).with(|whole| whole.field(plain, format!("f{index}"))), &self.maker.shapes.field(&of, index)),
                })
                .collect();
            return self.record(span, &on.of, &given, rules);
        }
        let mut lines = vec![set(Code::To, if plain { Code::Arg(0) } else { call!(format!("open_{name}"), Code::Arg(0)) })];
        for (at, index) in fields.iter().enumerate() {
            let field = self.maker.shapes.field(&of, *index);
            let part = || Code::To.field(plain, format!("f{index}"));
            lines.extend([Line::Do(call!(format!("drop_{}", self.maker.shapes.name(&field)), part())), set(part(), Code::Arg(at + 1))]);
        }
        let to = self.new_var(&of);
        self.fill_in(to, lines, made.into_iter().map(|var| (var, Mode::Own)).collect());
        to
    }

    // ---- Numbers ----

    // @spec EXPR-016, TYPE-004, TYPE-006, TYPE-009, ERR-020
    fn sum(&mut self, span: Span, op: char, left: &Value, right: &Value, safe: bool, of: &Type) -> Var {
        let made = self.all(&[left, right]);
        let (a, b) = (Code::Var(made[0]), Code::Var(made[1]));
        let num = of.num().unwrap_or(Num::Int);
        if op == '/' && !safe {
            self.fail_if(span, call!("is_zero", &b), self.maker.shapes.world.known.divide_by_zero);
        }
        let (word, by) = match op {
            '+' => ("add", By::Add),
            '-' => ("subtract", By::Subtract),
            '*' => ("multiply", By::Multiply),
            _ => ("divide", By::Divide),
        };
        let code = match num {
            Num::Float | Num::Float32 => a.by(by, b),
            Num::Decimal => call!(word, a, b, self.site(span)),
            Num::UInt64 => call!(format!("uint_{word}"), a, b, self.site(span)),
            _ => call!(format!("int_{word}"), a, b, self.site(span)),
        };
        self.give(of, code, vec![])
    }

    // @spec EXPR-050, EXPR-051
    pub(super) fn compared(&mut self, op: &str, spots: &[Spot], of: &Type) -> Var {
        let mut args = vec![];
        let [a, b] = [0, 1].map(|at| Self::spelled(&spots[at], &mut args));
        let name = self.maker.shapes.name(of);
        let by = match op {
            "==" => By::Same,
            "!=" => By::Differs,
            "<" => By::Less,
            "<=" => By::AtMost,
            ">" => By::More,
            _ => By::AtLeast,
        };
        let code = match (op, of) {
            (_, Type::Num(num)) if *num != Num::Decimal => a.by(by, b),
            ("==", _) => call!(format!("same_{name}"), a, b),
            ("!=", _) => call!(format!("same_{name}"), a, b).not(),
            _ => call!(format!("order_{name}"), a, b).by(by, 0),
        };
        self.give(&Type::Bool, code, args)
    }

    // @spec TYPE-011, TYPE-012, ERR-021
    fn narrow(&mut self, span: Span, inner: &Value, clamp: bool, of: &Type) -> Var {
        let made = self.value(inner, false);
        let num = of.num().unwrap_or(Num::Int);
        let (least, most) = num.limits().unwrap_or_default();
        let [least, most] = [least, most].map(|limit| number(&limit.unsigned_abs().to_string(), limit < 0, if limit > i64::MAX.into() { Num::UInt64 } else { Num::Int }));
        let (made, wide) = (Code::Var(made), Code::Var(made).cast(Of::Wide));
        let [below, above] = [wide.clone().less(&least), wide.more(&most)];
        if clamp {
            return self.give(of, below.choose(least, above.choose(most, made)), vec![]);
        }
        self.fail_if(span, below.or(above), self.maker.shapes.world.known.too_big);
        self.give(of, made, vec![])
    }

    // ---- Tests of truth ----

    /// Goes on if a condition holds, and jumps if not.
    // @spec EXPR-010, EXPR-040, EXPR-041
    pub(super) fn test(&mut self, value: &Value, no: Label) {
        match &value.kind {
            Kind::Both(first, second) => {
                self.seen_leaving(What::First, value.span, no, |writer, no| writer.test(first, no));
                self.seen(What::Second, value.span);
                self.test(second, no);
            }
            Kind::Either(first, second) => self.block(|writer, yes| {
                writer.block(|writer, next| {
                    writer.test(first, next);
                    writer.seen(What::First, value.span);
                    writer.push(Op::Jump(yes));
                });
                writer.seen(What::Second, value.span);
                writer.test(second, no);
            }),
            Kind::Not(inner) if matches!(inner.kind, Kind::Both(..) | Kind::Either(..) | Kind::Is(..)) => self.block(|writer, yes| {
                writer.test(inner, yes);
                writer.push(Op::Jump(no));
            }),
            Kind::Is(on, pattern) => {
                let spot = self.spot_or_made(on);
                let of = self.of(on);
                self.fits(&spot, &of, pattern, no);
            }
            Kind::Try(inner) => {
                let fail = self.fail;
                self.seen_leaving(What::Failed, value.span, self.out, |writer, out| {
                    writer.fail = out;
                    writer.test(inner, no);
                    writer.seen(What::Well, value.span);
                });
                self.fail = fail;
            }
            Kind::Bool(true) => {}
            _ => {
                let made = self.value(value, false);
                self.jump_if(Code::Var(made).not(), vec![], no);
            }
        }
    }

    // @spec FLOW-001, FLOW-002
    fn condition(&mut self, span: Span, test: &Value, then: &Body, other: Option<&Body>, last: bool, of: &Type) -> Var {
        let result = self.new_var(of);
        self.block(|writer, done| {
            writer.block(|writer, no| {
                writer.test(test, no);
                writer.seen(What::Then, span);
                let made = writer.body(then, last);
                writer.set(result, made);
                writer.push(Op::Jump(done));
            });
            writer.seen(What::Otherwise, span);
            if let Some(other) = other {
                let made = writer.body(other, last);
                writer.set(result, made);
            }
        });
        result
    }
}

/// Everything that a step uses, in order.
/// The room that a text made of these starts with: what it says itself and a few letters for
/// each value, up to where the memory it is given ends anyway.
fn room_of(parts: &[TextPart]) -> usize {
    let size: usize = parts.iter().map(|part| if let TextPart::Plain(text) = part { text.len() } else { 6 }).sum();
    (size + 7) / 16 * 16 + 8
}

fn uses(count: usize) -> Vec<Code> {
    (0..count).map(Code::Arg).collect()
}

/// The one value of an error that holds nothing.
fn only(error: &str) -> Code {
    name(format!("{error}_only")).place().cast(native("error"))
}

/// A call of a function that every error of a kind has, with the error.
fn of_kind(does: &str, gives: Of, error: Code) -> Code {
    Code::CallAt { at: error.clone().through("kind").through(does).into(), gives: Some(gives), takes: vec![native("error")], given: vec![error.cast(native("error"))] }
}

/// A number written in the code.
// @spec EXPR-001, TYPE-002
pub(super) fn number(digits: &str, minus: bool, num: Num) -> Code {
    let (written, power) = digits.split_once('e').map_or((digits, 0), |(written, power)| (written, power.parse::<i32>().unwrap_or(0)));
    match num {
        Num::Float | Num::Float32 => {
            let point = if digits.contains(['.', 'e']) { "" } else { ".0" };
            Code::Float { digits: format!("{}{digits}{point}", if minus { "-" } else { "" }), single: num == Num::Float32 }
        }
        Num::Decimal => {
            let (whole, after) = written.split_once('.').unwrap_or((written, ""));
            let mut digits: u128 = format!("{whole}{after}").parse().unwrap_or(0);
            let mut power = power - after.len() as i32;
            if digits == 0 {
                return Code::Empty(of("Decimal"));
            }
            while digits % 10 == 0 {
                digits /= 10;
                power += 1;
            }
            Code::Decimal { digits, power, minus }
        }
        _ => {
            let value = written.parse::<i128>().unwrap_or(0) * 10i128.pow(power.max(0) as u32);
            let value = if minus { (-value).max(i64::MIN.into()) } else { value };
            Code::Number(value, Some(if num == Num::UInt64 { Of::UInt } else { Of::Int }))
        }
    }
}
