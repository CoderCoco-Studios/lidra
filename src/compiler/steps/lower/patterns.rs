//! Turns patterns, `match` and what tests claim into steps.

use super::values::number;
use super::*;

/// One way for a branch to be taken: a pattern without `|` or `as` around it, and
/// the names for the whole value.
struct Way<'p> {
    branch: usize,
    pattern: &'p Pattern,
    names: Vec<Var>,
}

impl Writer<'_, '_> {
    /// Goes on, with the names it makes, if a value fits a pattern, and jumps if not.
    pub(super) fn fits(&mut self, on: &Spot, of: &Type, pattern: &Pattern, no: Label) {
        let mut names = Vec::new();
        self.check(on, of, pattern, no, &mut names);
        self.name_all(names);
    }

    fn name_all(&mut self, names: Vec<Named>) {
        for name in names {
            match name {
                Named::Part(name, spot) => self.read_into(name, &spot),
                Named::Slice(name, spot, from, end) => {
                    let mut args = vec![];
                    let code = Self::spelled(&spot, &mut args);
                    let text = call!("text_of", code.through("at").plus(&from), end.minus(&from));
                    self.put(name, text, args, How::New);
                }
                Named::Rest(name, spot, from, of) => {
                    let mut args = vec![];
                    let code = Self::spelled(&spot, &mut args);
                    let rest = self.owner_native("list_from", &of);
                    self.put(name, call!(rest, code, from), args, How::New);
                }
            }
        }
    }

    /// Jumps unless a test of a spot holds.
    fn need(&mut self, on: &Spot, test: impl FnOnce(Code) -> Code, no: Label) {
        let mut args = vec![];
        let code = Self::spelled(on, &mut args);
        self.jump_if(test(code).not(), args, no);
    }

    // @spec FLOW-004, FLOW-005, FLOW-006, FLOW-008, FLOW-011, FLOW-012, FLOW-013, FLOW-014, FLOW-015
    fn check(&mut self, on: &Spot, of: &Type, pattern: &Pattern, no: Label, names: &mut Vec<Named>) {
        let of = &self.maker.shapes.plain(of);
        match pattern {
            Pattern::Any | Pattern::Errors => {}
            Pattern::Name(name) => names.push(Named::Part(*name, on.clone())),
            Pattern::As(inner, name) => {
                self.check(on, of, inner, no, names);
                names.push(Named::Part(*name, on.clone()));
            }
            Pattern::Bool(value) => self.need(on, |on| if *value { on } else { on.not() }, no),
            Pattern::Number(digits, num) => {
                let number = written(digits, *num);
                self.need(on, |on| if *num == Num::Decimal { call!("equals", on, number) } else { on.is(number) }, no);
            }
            Pattern::Range { from, end, whole, of } => {
                let [from, end] = [from, end].map(|digits| written(digits, *of));
                let below = if *whole { By::AtMost } else { By::Less };
                let test = |on: Code| {
                    if *of == Num::Decimal {
                        call!("decimal_order", &on, from).by(By::AtLeast, 0).and(call!("decimal_order", &on, end).by(below, 0))
                    } else {
                        on.clone().by(By::AtLeast, from).and(on.by(below, end))
                    }
                };
                self.need(on, test, no);
            }
            Pattern::Text(parts) => self.text_fits(on, parts, no, names),
            Pattern::Case { case, fields } => {
                let (option, plain) = (self.is_option(of), self.maker.shapes.is_plain(of));
                let test = |on: Code| match (option, plain) {
                    (true, _) if *case == 0 => on.part("has").not(),
                    (true, _) => on.part("has"),
                    (_, true) => on.is(*case),
                    _ => on.through("tag").is(*case),
                };
                self.need(on, test, no);
                self.inside_case(on, of, *case, fields, no, names);
            }
            Pattern::Error { error, fields } => {
                let name = self.maker.error(*error);
                self.need(on, |on| on.through("kind").is(code::name(format!("{name}_kind")).place()), no);
                for (index, pattern) in fields {
                    let of = self.maker.shapes.world.errors[*error].fields[*index].of.clone();
                    let part = on.clone().with(|on| on.cast(whole(&name)).through(format!("f{index}")));
                    self.check(&part, &of, pattern, no, names);
                }
            }
            Pattern::List { items, rest } => {
                let by = if rest.is_some() { By::AtLeast } else { By::Same };
                self.need(on, |on| on.through("count").by(by, items.len()), no);
                let Type::Made(_, inside) = of else { return };
                for (at, item) in items.iter().enumerate() {
                    self.check(&on.clone().with(|on| on.through("items").item(at)), &inside[0], item, no, names);
                }
                if let Some(Some(rest)) = rest {
                    names.push(Named::Rest(*rest, on.clone(), items.len(), of.clone()));
                }
            }
            Pattern::Either(patterns) => self.block(|writer, fits| {
                for pattern in patterns {
                    writer.block(|writer, next| {
                        writer.check(on, of, pattern, next, &mut vec![]);
                        writer.push(Op::Jump(fits));
                    });
                }
                writer.push(Op::Jump(no));
            }),
        }
    }

    fn is_option(&self, of: &Type) -> bool {
        self.maker.shapes.world.inside(of, self.maker.shapes.world.known.option).is_some()
    }

    /// Checks the fields of a case that a value is known to be.
    fn inside_case(&mut self, on: &Spot, of: &Type, case: usize, fields: &[(usize, Pattern)], no: Label, names: &mut Vec<Named>) {
        let Type::Made(id, inside) = of else { return };
        let known = self.maker.shapes.world.case_fields(*id, inside, case);
        for (index, pattern) in fields {
            let part = if self.is_option(of) {
                on.clone().with(|on| on.part("value"))
            } else {
                let own = self.maker.shapes.case(of, case);
                on.clone().with(|on| on.cast(whole(own)).through(format!("f{index}")))
            };
            self.check(&part, &known[*index].of, pattern, no, names);
        }
    }

    // @spec FLOW-011, FLOW-012
    fn text_fits(&mut self, on: &Spot, parts: &[TextPattern], no: Label, names: &mut Vec<Named>) {
        let whole: Option<String> = parts.iter().map(|part| if let TextPattern::Plain(text) = part { Some(text.as_str()) } else { None }).collect();
        if let Some(whole) = whole {
            self.need(on, |on| on.clone().through("size").is(whole.len()).and(call!("starts", on, letters(&whole), whole.len())), no);
            return;
        }
        let mut args = vec![];
        let size = Self::spelled(&on.clone().with(|on| on.through("size")), &mut args);
        let size = self.give(&Type::INT, size, args);
        // Where the next part starts.
        let mut from = Code::from(0);
        let mut name: Option<Option<LocalId>> = None;
        for (at, part) in parts.iter().enumerate() {
            let text = match part {
                TextPattern::Name(given) => {
                    name = Some(*given);
                    continue;
                }
                TextPattern::Plain(text) => text,
            };
            let start = if name.is_none() {
                self.need(on, |on| call!("starts", on, letters(text), text.len()), no);
                Code::from(0)
            } else if at + 1 == parts.len() {
                self.need(on, |on| call!("finishes", on, &from, letters(text), text.len()), no);
                Code::Var(size).minus(text.len())
            } else {
                let mut args = vec![];
                let code = Self::spelled(on, &mut args);
                let place = self.give(&Type::INT, call!("found", code, &from, letters(text), text.len()), args);
                self.jump_if(Code::Var(place).less(0), vec![], no);
                Code::Var(place)
            };
            if let Some(Some(name)) = name.take() {
                names.push(Named::Slice(name, on.clone(), from, start.clone()));
            }
            from = start.plus(text.len());
        }
        if let Some(Some(name)) = name {
            names.push(Named::Slice(name, on.clone(), from, Code::Var(size)));
        }
    }

    // ---- Match ----

    // @spec FLOW-022, FLOW-020, ERR-006
    pub(super) fn matching(&mut self, found: &Match, last: bool, of: &Type) -> Var {
        let result = self.new_var(of);
        let on_type = self.of(&found.on);
        self.block(|writer, done| {
            if !found.branches.iter().any(|branch| branch.error) {
                let on = writer.spot_or_made(&found.on);
                writer.branches(&on, &on_type, found, false, result, done, last);
                return;
            }
            writer.block(|writer, handler| {
                let fail = std::mem::replace(&mut writer.fail, handler);
                let on = writer.value(&found.on, false);
                writer.fail = fail;
                // A general function may be asked to match what gives nothing.
                if !is_nothing(&on_type) || (on_type == Type::Nothing && found.branches.iter().any(|branch| !branch.error)) {
                    let on = writer.spot_of(on);
                    writer.branches(&on, &on_type, found, false, result, done, last);
                }
                writer.push(Op::Jump(done));
            });
            let error = writer.new_var(&Type::AnyError);
            writer.fill_in(error, take_failed(), vec![]);
            let on = writer.spot_of(error);
            writer.branches(&on, &Type::AnyError, found, true, result, done, last);
        });
        result
    }

    /// Writes the branches for a value, or the ones for an error: first what picks
    /// one, then the code of each.
    fn branches(&mut self, on: &Spot, of: &Type, found: &Match, errors: bool, result: Var, done: Label, last: bool) {
        let branches: Vec<&Branch> = found.branches.iter().filter(|branch| branch.error == errors).collect();
        let starts: Vec<Label> = branches.iter().map(|_| self.label()).collect();
        let mut ways = Vec::new();
        for (at, branch) in branches.iter().enumerate() {
            each_way(&branch.pattern, at, vec![], &mut ways);
        }
        let mut steps = self.steps(|writer| writer.pick(on, of, &branches, &ways, &starts));
        for (at, branch) in branches.iter().enumerate() {
            let body = self.steps(|writer| {
                writer.seen(What::Case, branch.span);
                let made = writer.body(&branch.body, last);
                writer.set(result, made);
                writer.push(Op::Jump(done));
            });
            steps = std::iter::once(Op::Block(starts[at], steps)).chain(body).collect();
        }
        steps.into_iter().for_each(|step| self.push(step));
    }

    fn pick(&mut self, on: &Spot, of: &Type, branches: &[&Branch], ways: &[Way], starts: &[Label]) {
        let cases = match of {
            Type::Made(id, _) if ways.iter().any(|way| matches!(way.pattern, Pattern::Case { .. })) => self.maker.shapes.world.cases(*id).len(),
            _ => 0,
        };
        if cases == 0 {
            for way in ways {
                if self.way(on, of, None, way, branches, starts) {
                    return;
                }
            }
            self.push(Op::Stop { line: Line::Never, args: vec![] });
            return;
        }
        let mut args = vec![];
        let on_tag = Self::spelled(on, &mut args);
        let tag = if self.is_option(of) { on_tag.part("has") } else if self.maker.shapes.is_plain(of) { on_tag } else { on_tag.through("tag") };
        let mut arms = Vec::new();
        for case in 0..cases {
            let arm = self.steps(|writer| {
                for way in ways {
                    if matches!(way.pattern, Pattern::Case { case: other, .. } if *other != case) {
                        continue;
                    }
                    if writer.way(on, of, Some(case), way, branches, starts) {
                        return;
                    }
                }
                writer.push(Op::Stop { line: Line::Never, args: vec![] });
            });
            arms.push((case, arm));
        }
        let never = vec![Op::Stop { line: Line::Never, args: vec![] }];
        self.push(Op::Switch { on: tag, args, arms, other: never });
    }

    /// Goes to a branch if a value fits one way to it. Says whether every value does.
    fn way(&mut self, on: &Spot, of: &Type, case: Option<usize>, way: &Way, branches: &[&Branch], starts: &[Label]) -> bool {
        let test = branches[way.branch].test.as_ref();
        let fits_all = |pattern: &Pattern| matches!(pattern, Pattern::Any | Pattern::Name(_) | Pattern::Errors);
        let sure = test.is_none()
            && match (way.pattern, case) {
                (Pattern::Case { fields, .. }, Some(_)) => fields.iter().all(|(_, pattern)| fits_all(pattern)),
                (pattern, _) => fits_all(pattern),
            };
        self.block(|writer, next| {
            let mut names = Vec::new();
            match (way.pattern, case) {
                (Pattern::Case { fields, .. }, Some(case)) => writer.inside_case(on, of, case, fields, next, &mut names),
                _ => writer.check(on, of, way.pattern, next, &mut names),
            }
            names.extend(way.names.iter().map(|name| Named::Part(*name, on.clone())));
            writer.name_all(names);
            if let Some(test) = test {
                writer.test(test, next);
            }
            writer.push(Op::Jump(starts[way.branch]));
        });
        sure
    }

    // ---- Tests ----

    fn tell(&mut self, what: &str, texts: Vec<Code>, args: Args) {
        let mut given = vec!["number".into(), letters(what)];
        given.extend(texts);
        given.resize(5, Code::None);
        self.run(Code::Call("tell_of".into(), given), args);
    }

    fn passed(&mut self) {
        self.run(call!("passed", "number"), vec![]);
    }

    pub(super) fn shown(&mut self, var: Var, args: &mut Args) -> Code {
        let code = Self::spelled(&self.spot_of(var), args);
        call!(format!("show_{}", self.vars[var].of), call!("text_room", 0), code)
    }

    /// Tells that a test passed if two values are the same, and shows both if not.
    fn tell_same(&mut self, a: Var, b: Var) {
        let of = self.types[a].clone();
        let spots = [self.spot_of(a), self.spot_of(b)];
        let same = self.compared("==", &spots, &of);
        let mut args = vec![];
        let texts = vec![self.shown(a, &mut args), self.shown(b, &mut args)];
        let other = self.steps(|writer| writer.tell("differed", texts, args));
        let then = self.steps(|writer| writer.passed());
        self.push(Op::If { test: Code::Var(same), args: vec![], then, other });
    }

    /// Ends the test if a line of it does not hold.
    // @spec TEST-010, TEST-012
    pub(super) fn must_hold(&mut self, value: &Value) {
        let (a, b, about) = if let Kind::Compare { op: "==", left, right } = &value.kind {
            let made = self.all(&[left, right]);
            (made[0], made[1], left.span)
        } else {
            (self.value(value, false), self.give(&Type::Bool, true, vec![]), value.span)
        };
        let of = self.types[a].clone();
        let spots = [self.spot_of(a), self.spot_of(b)];
        let same = self.compared("==", &spots, &of);
        let site = self.site(about);
        let mut args = vec![];
        let failed = call!("check_failed", self.shown(a, &mut args), self.shown(b, &mut args), site);
        let other = self.steps(|writer| writer.push(Op::Stop { line: Line::Do(failed), args }));
        self.push(Op::If { test: Code::Var(same).not(), args: vec![], then: other, other: vec![] });
    }

    /// Tells whether the last line of some code holds.
    fn holds(&mut self, body: &Body) {
        let Some((last, before)) = body.lines.split_last() else { return };
        self.body(&Body { lines: before.to_vec() }, false);
        let LineKind::Value(value) = &last.kind else { return };
        if let Kind::Compare { op: "==", left, right } = &value.kind {
            let made = self.all(&[left, right]);
            self.tell_same(made[0], made[1]);
            return;
        }
        let made = self.value(value, false);
        let truth = self.give(&Type::Bool, true, vec![]);
        self.tell_same(made, truth);
    }

    pub(super) fn claim(&mut self, claim: &Claim) {
        let test = match claim {
            Claim::Test(test) => test,
            Claim::Const(id) => {
                let info = &self.maker.shapes.world.consts[*id];
                let name = self.maker.constant(*id);
                self.act(vec![set("doing", letters(&info.name)), set("counting", true), set("steps_taken", 0)], vec![]);
                let of = info.of.clone();
                // Something may already have needed it before this test.
                let made = self.new_var(&of);
                let fail = Some(self.fail);
                self.push(Op::Give { to: made, value: call!(format!("k_{name}")), args: vec![], fail, how: How::New });
                self.act(vec![set("counting", false)], vec![]);
                self.passed();
                return;
            }
            Claim::Known(value) => {
                self.known(value);
                return;
            }
            Claim::Look(value) => {
                self.value(value, false);
                self.passed();
                return;
            }
        };
        match &test.kind {
            TestKind::Holds => self.holds(&test.code.body),
            TestKind::Fails { error, fields } => {
                let fields = fields.as_ref().map(|fields| self.all(&fields.iter().collect::<Vec<_>>()));
                let expected = fields.map(|fields| (self.error(*error, fields.clone()), fields));
                self.block(|writer, done| {
                    writer.block(|writer, handler| {
                        let fail = std::mem::replace(&mut writer.fail, handler);
                        let out = std::mem::replace(&mut writer.out, handler);
                        let made = writer.body(&test.code.body, false);
                        (writer.fail, writer.out) = (fail, out);
                        let mut args = vec![];
                        let gave = writer.shown(made, &mut args);
                        writer.tell("worked", vec![gave], args);
                        writer.push(Op::Jump(done));
                    });
                    let name = writer.maker.error(*error);
                    writer.block(|writer, other| {
                        let kind = code::name(format!("{name}_kind")).place();
                        writer.jump_if(code::name("failed").through("kind").by(By::Differs, kind), vec![], other);
                        let got = writer.new_var(&Type::AnyError);
                        writer.fill_in(got, take_failed(), vec![]);
                        writer.block(|writer, differs| {
                            if let Some((wanted, _)) = &expected {
                                for (index, field) in writer.maker.shapes.world.errors[*error].fields.iter().enumerate() {
                                    let part = |spot: Spot| spot.with(|on| on.cast(whole(&name)).through(format!("f{index}")));
                                    let spots = [part(writer.spot_of(got)), part(writer.spot_of(*wanted))];
                                    let of = writer.maker.shapes.plain(&field.of);
                                    let same = writer.compared("==", &spots, &of);
                                    writer.jump_if(Code::Var(same).not(), vec![], differs);
                                }
                            }
                            writer.passed();
                            writer.push(Op::Jump(done));
                        });
                        if let Some((wanted, _)) = &expected {
                            let mut args = vec![];
                            let texts = vec![writer.shown(got, &mut args), writer.shown(*wanted, &mut args)];
                            writer.tell("differed", texts, args);
                        }
                        writer.push(Op::Jump(done));
                    });
                    writer.run(call!("gave_back", "number"), vec![]);
                });
            }
            TestKind::Exits { code } => self.exits(test, *code),
            TestKind::After { actions, .. } => {
                let now = test.code.params[0];
                let start = self.maker.start();
                let act = self.maker.act();
                self.put(now, call!(start), vec![], How::New);
                for action in actions {
                    let made = self.value(action, false);
                    let fail = self.failing(action.span);
                    let of = self.types[now].clone();
                    let next = self.new_var(&of);
                    self.push(Op::Give { to: next, value: call!(&act, Code::Arg(0), Code::Arg(1)), args: vec![(now, Mode::Own), (made, Mode::Own)], fail, how: How::New });
                    self.set(now, next);
                }
                self.holds(&test.code.body);
            }
            TestKind::Typing { lines, answers } => {
                let made = self.all(&[lines, answers]);
                self.run(call!("converse", "number", Code::Arg(0), Code::Arg(1)), vec![(made[0], Mode::Borrow), (made[1], Mode::Borrow)]);
            }
            TestKind::Doing { steps, lines } => {
                let made = self.all(&[steps, lines]);
                self.run(call!("act_out", "number", Code::Arg(0), Code::Arg(1)), vec![(made[0], Mode::Borrow), (made[1], Mode::Borrow)]);
            }
            TestKind::Asking { calls, written, answers } => {
                let made = self.all(&[calls, written, answers]);
                self.run(call!("ask_out", "number", Code::Arg(0), Code::Arg(1), Code::Arg(2)), made.into_iter().map(|var| (var, Mode::Borrow)).collect());
            }
            TestKind::ForAny(names) => self.for_any(test, names),
            TestKind::Speed { gives, .. } => self.speed(test, gives),
        }
    }

    /// Runs a function of its own, which should end the program.
    // @spec ACCESS-016
    fn exits(&mut self, test: &Test, code: i64) {
        let work = format!("{}_work", self.name);
        let owner = Owner { file: self.owner.file, purpose: String::new(), counted: None };
        let fill = Fill::default();
        let mut writer = Writer::new(self.maker, &test.code, &fill, owner, &work);
        writer.result = Type::Nothing;
        writer.testing = true;
        let handler = writer.label();
        (writer.fail, writer.out) = (handler, handler);
        let steps = writer.steps(|writer| {
            let made = writer.body(&test.code.body, false);
            let mut args = vec![];
            let gave = writer.shown(made, &mut args);
            writer.tell("worked", vec![gave], args);
            writer.push(Op::Return(None));
        });
        writer.push(Op::Block(handler, steps));
        writer.run(call!("gave_back", "number"), vec![]);
        let body = writer.finish(&[], &[]);
        let function = Function::new(None, vec![(Of::Int, "number".into())], body);
        self.maker.shapes.items.insert(work.clone(), Item::Function(function));
        self.run(call!("should_exit", "number", code, work), vec![]);
    }

    /// Times a function of its own, whose result nobody uses but has to be made all the same.
    // @spec TESTLIB-020
    fn speed(&mut self, test: &Test, gives: &Type) {
        let (work, once) = (format!("{}_work", self.name), format!("{}_once", self.name));
        let owner = Owner { file: self.owner.file, purpose: String::new(), counted: None };
        let gives = if *gives == Type::Never { &Type::Nothing } else { gives };
        self.maker.plain_function(&work, "speed", &test.code, &Fill::default(), gives, owner);
        let body = if is_nothing(gives) {
            vec![Line::Do(call!(&work))]
        } else {
            let of = self.maker.shapes.name(gives);
            let drop = call!(format!("drop_{of}"), "made");
            vec![let_("made", code::of(of), call!(&work)), when("failed", vec![Line::Return(None)]), Line::Used(name("made").place()), Line::Do(drop)]
        };
        self.maker.shapes.items.insert(once.clone(), Item::Function(Function::new(None, vec![], body)));
        self.run(call!("speed_of", once), vec![]);
        self.push(Op::If { test: "failed".into(), args: vec![], then: vec![Op::Jump(self.fail)], other: vec![] });
        self.passed();
    }

    /// Tries many values, and tells about the simplest that fail, if any do.
    // @spec STR-064, STR-066, STR-068
    fn for_any(&mut self, test: &Test, names: &[(LocalId, Option<Value>)]) {
        let name = self.name.clone();
        let mut makes = Vec::new();
        for (at, (local, from)) in names.iter().enumerate() {
            let of = self.types[*local].clone();
            let own = self.type_name(&of);
            let Some(from) = from else {
                makes.push(call!(self.maker.any(&test.code.locals[*local].of)));
                continue;
            };
            let made = self.value(from, false);
            let whole = self.vars[made].of.clone();
            let held = format!("{name}_from{at}");
            self.maker.shapes.items.insert(held.clone(), Item::Cell(code::of(whole)));
            let from = || code::name(&held);
            let (first, last, make) = match self.types[made] {
                Type::Range(_) => {
                    let last = || from().part("end").minus(from().part("whole").not());
                    (from().part("from"), last(), call!("any_int", from().part("from"), last()).cast(code::of(own)))
                }
                _ => (Code::from(0), from().through("count").minus(1), call!(self.maker.shapes.native("any_item", &[of]), from())),
            };
            self.act(vec![set(from(), Code::Arg(0))], vec![(made, Mode::Own)]);
            let shown = &test.code.locals[*local].name;
            let nothing = call!("bug", code::name("nowhere").place(), letters(format!("there is nothing to pick {shown} from")), letters(""));
            self.act(vec![when(last.less(first), vec![Line::Do(nothing)])], vec![]);
            makes.push(make);
        }
        // One function says whether the test holds for some values, another makes them.
        let (holds, attempt) = (format!("{name}_holds"), format!("{name}_try"));
        let owner = Owner { file: self.owner.file, purpose: String::new(), counted: None };
        self.maker.plain_function(&holds, "test", &test.code, &Fill::default(), &Type::Bool, owner);
        let mut body: Vec<Line> = names.iter().zip(&makes).enumerate().map(|(at, ((local, _), make))| let_(format!("a{at}"), code::of(&self.vars[*local].of), make)).collect();
        body.push(give(Code::Call(holds, numbered("a", names.len()))));
        self.maker.shapes.items.insert(attempt.clone(), Item::Function(Function::new(Some(Of::Bool), vec![], body)));
        self.act(vec![let_("found", Of::Small, call!("for_any", attempt))], vec![]);
        self.block(|writer, done| {
            let passes = writer.steps(|writer| {
                writer.passed();
                writer.push(Op::Jump(done));
            });
            writer.push(Op::If { test: code::name("found").is(1), args: vec![], then: passes, other: vec![] });
            let none = writer.steps(|writer| {
                writer.tell("unfit", vec![], vec![]);
                writer.push(Op::Jump(done));
            });
            writer.push(Op::If { test: code::name("found").not(), args: vec![], then: none, other: vec![] });
            let mut args = vec![];
            let mut shown = call!("text_room", 0);
            for (at, ((local, _), make)) in names.iter().zip(&makes).enumerate() {
                writer.put(*local, make, vec![], How::New);
                let value = Self::spelled(&writer.spot_of(*local), &mut args);
                let before = if at > 0 { ", " } else { "" };
                let named = call!("text_say", shown, letters(format!("{before}{} = ", test.code.locals[*local].name)));
                shown = call!(format!("show_{}", writer.vars[*local].of), named, value);
            }
            writer.tell("with", vec![shown, call!("any_seed")], args);
            writer.holds(&test.code.body);
        });
    }

    /// Runs the rules of something known while building. Tells which it breaks.
    // @spec DATA-008, TYPE-026
    fn known(&mut self, value: &Value) {
        let (fields, id, inside) = match (&value.kind, &value.of) {
            (Kind::Record { fields, .. }, Type::Made(id, inside)) => (self.all(&fields.iter().collect::<Vec<_>>()), *id, inside.clone()),
            (Kind::Wrap(inner, _), Type::Made(id, inside)) => (vec![self.value(inner, false)], *id, inside.clone()),
            (Kind::Copy { of, fields, .. }, Type::Made(id, inside)) => {
                let whole = self.value(of, false);
                let plain = self.maker.shapes.is_plain(&value.of);
                let count = self.maker.shapes.world.fields(*id, inside).map_or(0, |fields| fields.len());
                let made = (0..count)
                    .map(|index| match fields.iter().find(|(field, _)| *field == index) {
                        Some((_, value)) => self.value(value, false),
                        None => self.read(&self.spot_of(whole).with(|whole| whole.field(plain, format!("f{index}"))), &self.maker.shapes.field(&value.of, index)),
                    })
                    .collect();
                (made, *id, inside.clone())
            }
            _ => return,
        };
        self.block(|writer, done| {
            for at in 0..writer.maker.shapes.world.types[id].rules.len() {
                let holds = writer.rule_holds(id, at, &inside, &fields);
                let broken = writer.steps(|writer| {
                    writer.tell("broke", vec![call!("text_say", call!("text_room", 0), letters(at.to_string()))], vec![]);
                    writer.push(Op::Jump(done));
                });
                writer.push(Op::If { test: Code::Var(holds).not(), args: vec![], then: broken, other: vec![] });
            }
            writer.passed();
        });
    }
}

/// Lines that take over the error that turned up.
fn take_failed() -> Vec<Line> {
    vec![set(Code::To, "failed"), set("failed", Code::None)]
}

/// A number in a pattern, which may start with a minus.
fn written(digits: &str, num: Num) -> Code {
    digits.strip_prefix('-').map_or_else(|| number(digits, false, num), |digits| number(digits, true, num))
}

/// Takes `|` and `as` apart, so that each way to a branch stands alone.
fn each_way<'p>(pattern: &'p Pattern, branch: usize, names: Vec<Var>, ways: &mut Vec<Way<'p>>) {
    match pattern {
        Pattern::Either(patterns) => patterns.iter().for_each(|pattern| each_way(pattern, branch, names.clone(), ways)),
        Pattern::As(inner, name) => each_way(inner, branch, [names, vec![*name]].concat(), ways),
        _ => ways.push(Way { branch, pattern, names }),
    }
}
