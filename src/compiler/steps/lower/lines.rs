//! Turns the lines of a function into steps.

use super::*;

impl<'m, 'w> Writer<'m, 'w> {
    /// Writes all the code of a function, and gives back its value.
    pub(super) fn whole(&mut self, body: &Body) {
        let made = self.body(body, true);
        let value = self.leaves_with(Some(made));
        self.give_back();
        self.push(Op::Return(value));
    }

    /// What a function gives back when it ends with this value: for an action the
    /// state, and for a view's action also the action to run next.
    pub(super) fn leaves_with(&mut self, made: Option<Var>) -> Option<Var> {
        if let Some((kept, state)) = self.kept {
            // @spec TEST-031
            let of = self.types[state].clone();
            let put = self.maker.shapes.native("locked_put", &[of]);
            self.run(call!(put, Code::Arg(0), Code::Arg(1), name("nowhere").place()), vec![(kept, Mode::Borrow), (state, Mode::Own)]);
            return made.filter(|_| !is_nothing(&self.result));
        }
        let (Some(state), Some(case)) = (self.state, self.memory) else {
            return self.state.or(made).filter(|_| !is_nothing(&self.result));
        };
        let world = self.maker.shapes.world;
        let span = Span::default();
        let memory = Type::Made(world.known.memory, vec![]);
        let next = world.option(Type::Made(world.known.action, vec![]));
        let local = |var, of: &Type| Value::new(Kind::Local(var), of.clone(), span);
        let kept = Value::new(Kind::Case { case, fields: vec![local(state, &self.types[state].clone())] }, memory, span);
        let given = made.map(|made| (made, self.types[made].clone())).filter(|(_, of)| !is_nothing(of));
        let then = match given {
            None => Value::new(Kind::Case { case: 0, fields: vec![] }, next, span),
            Some((made, of)) if of == next => local(made, &of),
            Some((made, of)) => Value::new(Kind::Case { case: 1, fields: vec![local(made, &of)] }, next, span),
        };
        let acted = Value::new(Kind::Record { fields: vec![kept, then], rules: Rules::None }, self.result.clone(), span);
        Some(self.value(&acted, false))
    }

    /// Writes lines, and gives the value of the last. `last` says whether the
    /// function ends right after them.
    pub(super) fn body(&mut self, body: &Body, last: bool) -> Var {
        let mut value = None;
        for (at, line) in body.lines.iter().enumerate() {
            value = self.line(line, last && at + 1 == body.lines.len());
        }
        value.unwrap_or_else(|| self.new_var(&Type::Nothing))
    }

    pub(super) fn line(&mut self, line: &Lined, last: bool) -> Option<Var> {
        self.from(self.place(line.span));
        self.seen(What::Line, line.span);
        match &line.kind {
            LineKind::Set(name, value) => {
                let made = self.value(value, false);
                if let Some(name) = name {
                    self.set(*name, made);
                }
                None
            }
            LineKind::Change { name, path, value } => {
                self.change(line.span, *name, path, value);
                None
            }
            LineKind::For { names, over, body, .. } => {
                self.each(names, over, body);
                None
            }
            LineKind::While { test, body } => {
                self.repeat(|writer, end| writer.test(test, end), |_, _| {}, body);
                None
            }
            LineKind::Value(value) => Some(self.value(value, last)),
            LineKind::Check(value) => {
                self.must_hold(value);
                None
            }
            LineKind::Swap(swaps) => {
                for (id, value) in swaps {
                    let made = self.value(value, false);
                    let by = name(format!("{}_by", self.maker.function(*id, &[])));
                    self.run(call!("swap_function", by.place(), Code::Arg(0)), vec![(made, Mode::Own)]);
                }
                None
            }
            LineKind::Step(words) => {
                self.run(call!("step", letters(words)), vec![]);
                None
            }
        }
    }

    /// Notes which line of the program uses the library, for a bug found in there.
    pub(super) fn calls_library(&mut self, span: Span) {
        let site = self.site(span);
        self.act(vec![set("caller", site)], vec![]);
    }

    /// Opens what a `with` names, runs its block, and closes it all.
    // @spec FLOW-050, FLOW-051, FLOW-055, FLOW-056
    pub(super) fn with(&mut self, opens: &[(LocalId, Value)], body: &Body, of: &Type) -> Var {
        let result = self.new_var(of);
        let before = self.give(&Type::INT, name("opened").cast(Of::Int), vec![]);
        let (fail, out) = (self.fail, self.out);
        self.block(|writer, done| {
            // An error goes on to where it was going, once everything is closed.
            (writer.fail, writer.out) = (writer.label(), writer.label());
            let closers = [(writer.fail, fail), (writer.out, out)];
            let inner = writer.steps(|writer| {
                for (name, value) in opens {
                    let made = writer.value(value, false);
                    writer.set(*name, made);
                }
                let names = opens.iter().map(|(name, _)| *name).collect();
                writer.withs.push((names, writer.fail, writer.loops.len()));
                let handler = std::mem::replace(&mut writer.fail, writer.out);
                let made = writer.body(body, false);
                writer.set(result, made);
                writer.fail = handler;
                writer.close(writer.withs.len() - 1);
                writer.withs.pop();
                writer.push(Op::Jump(done));
            });
            let mut steps = inner;
            for (label, target) in closers {
                steps = vec![Op::Block(label, steps)];
                let closes = call!("close_down", Code::Var(before).cast(native("openable")));
                steps.push(Op::Do { to: None, lines: vec![Line::Do(closes)], args: vec![], fail: None });
                steps.push(Op::Jump(target));
            }
            steps.into_iter().for_each(|step| writer.push(step));
            (writer.fail, writer.out) = (fail, out);
        });
        result
    }

    /// Closes what every `with` from this one on has opened, the last first.
    pub(super) fn close(&mut self, from: usize) {
        for (names, fail, _) in self.withs[from..].to_vec().into_iter().rev() {
            for name in names.into_iter().rev() {
                let Some(close) = self.maker.shapes.world.closing(&self.types[name]) else { continue };
                let info = &self.maker.shapes.world.functions[close];
                let (closes, mode) = match &info.tree.native {
                    Some(native) => (native.to_string(), Mode::Borrow),
                    None => (self.maker.function(close, &[]), Mode::Own),
                };
                let fail = Some(fail).filter(|_| !info.fails.is_empty());
                self.push(Op::Do { to: None, lines: vec![Line::Do(call!(closes, Code::Arg(0)))], args: vec![(name, mode)], fail });
            }
        }
    }

    // @spec EXPR-060, LANG-050, DATA-010, DATA-020, DATA-021, DATA-022, MEM-010, MEM-011
    pub(super) fn change(&mut self, span: Span, on: LocalId, path: &[Step], value: &Value) {
        if path.is_empty() {
            let made = self.value(value, false);
            self.set(on, made);
            return;
        }
        let written = &self.maker.shapes.world.files.of(span).text[span.start as usize..(value.span.start.max(span.start)) as usize];
        let target = written.trim_end().trim_end_matches(['=', '+', '-', '*', '/', ' ']).split_whitespace().collect::<Vec<_>>().join(" ");
        let site = self.site_of(span, &target);
        let keys: Vec<Option<Var>> = path
            .iter()
            .map(|step| match step {
                Step::Item(_, key) => Some(self.value(key, false)),
                Step::Field(..) => None,
            })
            .collect();
        let made = match self.lifted(on, path, &keys, value, &site) {
            Some(made) => made,
            None => self.value(value, false),
        };
        let mut args = vec![(on, Mode::Own)];
        let mut lines = self.opened(on, path, &keys, &site, &mut args);
        let last = path.len() - 1;
        let of = self.vars[made].of.clone();
        args.push((made, Mode::Own));
        let made = Code::Arg(args.len() - 1);
        match &path[last] {
            Step::Item(owner, _) if self.is_map(owner) => {
                let put = self.owner_native("map_put", owner);
                args.push((keys[last].unwrap_or_default(), Mode::Own));
                let place = || name(format!("p{last}")).there();
                lines.push(set(place(), call!(put, place(), Code::Arg(args.len() - 1), made)));
            }
            step => {
                lines.extend(self.stepped(step, last, keys[last], &site, "p", &mut args));
                let place = || name("p").there();
                lines.extend([let_("old", code::of(&of), place()), set(place(), made), Line::Do(call!(format!("drop_{of}"), "old"))]);
            }
        }
        self.fill_in(on, vec![Line::Scope(lines)], args);
    }
}
