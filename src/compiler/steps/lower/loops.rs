//! Turns loops into steps.

use super::*;

impl<'m, 'w> Writer<'m, 'w> {
    /// Writes a loop: what starts a turn or leaves, the turn, and what ends it.
    // @spec FLOW-035, FLOW-036
    pub(super) fn repeat(&mut self, start: impl FnOnce(&mut Self, Label), end: impl FnOnce(&mut Self, Label), body: &Body) {
        let whole = self.label();
        let steps = self.steps(|writer| {
            start(writer, whole);
            writer.block(|writer, turn| {
                writer.loops.push((whole, turn));
                writer.body(body, false);
                writer.loops.pop();
            });
            end(writer, whole);
        });
        self.push(Op::Loop(whole, steps));
    }

    // @spec FLOW-030, FLOW-031, FLOW-032, DATA-024
    pub(super) fn each(&mut self, names: &[Option<LocalId>], over: &Value, body: &Body) {
        let of = self.of(over);
        if let Type::Range(_) = of {
            let (from, end, whole) = if let Kind::Range { from, end, whole } = &over.kind {
                let ends = self.all(&[from, end]);
                (ends[0], ends[1], Code::from(*whole))
            } else {
                let range = self.value(over, false);
                {
                    let part = |part: &str| Code::Var(range).part(part);
                    (self.give(&Type::INT, part("from"), vec![]), self.give(&Type::INT, part("end"), vec![]), part("whole"))
                }
            };
            let at = self.give(&Type::INT, Code::Var(from), vec![]);
            let name = names.first().copied().flatten();
            // The last number may be the largest there is, so it is not passed.
            self.repeat(
                |writer, done| {
                    let (at_now, end) = (Code::Var(at), Code::Var(end));
                    writer.jump_if(whole.choose(at_now.clone().more(&end), at_now.by(By::AtLeast, end)), vec![], done);
                    if let Some(name) = name {
                        writer.set(name, at);
                    }
                },
                |writer, done| {
                    writer.jump_if(Code::Var(at).is(Code::Var(end)), vec![], done);
                    writer.act(vec![one_more(at)], vec![]);
                },
                body,
            );
            return;
        }
        if !matches!(of, Type::Made(..)) {
            return;
        }
        let list = self.value(over, false);
        if let Some(next) = self.maker.shapes.world.steps_of(&of) {
            self.each_line(next, names, over.span, list, body);
            return;
        }
        if self.maker.shapes.world.inside(&of, self.maker.shapes.world.known.queue).is_some() {
            self.each_queued(names.first().copied().flatten(), over.span, list, body);
            return;
        }
        if self.is_pool(&of) {
            self.each_placed(&of, names, list, body);
            return;
        }
        // The loop goes through what it was given, even if its name changes.
        let held = self.new_var(&of);
        self.put(held, Code::Arg(0), vec![(list, Mode::Borrow)], How::Part);
        let at = self.give(&Type::INT, 0, vec![]);
        let is_list = self.maker.shapes.world.inside(&of, self.maker.shapes.world.known.list).is_some();
        let item = || Code::Arg(0).through("items").item(Code::Var(at));
        let entry = || Code::Arg(0).through("entries").item(Code::Var(at));
        let parts = match (is_list, names.len()) {
            (true, 1) => vec![item()],
            (true, _) => vec![Code::Var(at), item()],
            (false, 1) => vec![entry().part("key")],
            (false, _) => vec![entry().part("key"), entry().part("value")],
        };
        self.repeat(
            |writer, done| {
                if !is_list {
                    let gone = Code::Var(at).less(Code::Arg(0).through("used")).and(entry().part("live").not());
                    writer.act(vec![Line::While(gone, vec![one_more(at)])], vec![(held, Mode::Borrow)]);
                }
                let end = Code::Arg(0).through(if is_list { "count" } else { "used" });
                writer.jump_if(Code::Var(at).by(By::AtLeast, end), vec![(held, Mode::Borrow)], done);
                for (name, part) in names.iter().zip(parts) {
                    if let Some(name) = name {
                        writer.put(*name, part, vec![(held, Mode::Borrow)], How::Part);
                    }
                }
            },
            |writer, _| writer.act(vec![one_more(at)], vec![]),
            body,
        );
    }

    /// Goes through a pool in the order its items were placed.
    // @spec PTR-024
    pub(super) fn each_placed(&mut self, of: &Type, names: &[Option<LocalId>], pool: Var, body: &Body) {
        let held = self.new_var(of);
        self.put(held, Code::Arg(0), vec![(pool, Mode::Borrow)], How::Part);
        let next = self.finder("next", of);
        let at = self.give(&Type::INT, call!(&next, Code::Arg(0), Code::Arg(0).through("f3")), vec![(held, Mode::Borrow)]);
        // One that was read from JSON may go round in a circle.
        let turns = self.give(&Type::INT, 0, vec![]);
        let (ref_name, item) = match names {
            [ref_name, item] => (*ref_name, *item),
            _ => (None, names.first().copied().flatten()),
        };
        let link = || Code::Arg(0).through("f2").through("items").item(Code::Var(at));
        self.repeat(
            |writer, done| {
                let over = Code::Var(turns).next().by(By::AtLeast, Code::Arg(0).through("f0"));
                writer.jump_if(Code::Var(at).less(0).or(over), vec![(held, Mode::Borrow)], done);
                if let Some(name) = ref_name {
                    let of = writer.types[name].clone();
                    let placed = made(writer.maker.shapes.of(&of), vec![Code::Var(at), link().part("f0")]);
                    writer.put(name, placed, vec![(held, Mode::Borrow)], How::New);
                }
                if let Some(name) = item {
                    let item = Code::Arg(0).through("f1").through("items").item(Code::Var(at));
                    writer.put(name, item.part("value"), vec![(held, Mode::Borrow)], How::Part);
                }
            },
            |writer, _| writer.act(vec![set(Code::Var(at), call!(&next, Code::Arg(0), link().part("f2")))], vec![(held, Mode::Borrow)]),
            body,
        );
    }

    /// Goes through the lines of a file, any of which may fail to be read.
    // @spec FLOW-034
    pub(super) fn each_line(&mut self, next: FunctionId, names: &[Option<LocalId>], span: Span, lines: Var, body: &Body) {
        let fails = !self.maker.shapes.world.functions[next].fails.is_empty();
        let next = self.maker.function(next, &[]);
        let held = self.read(&self.spot_of(lines), &self.types[lines].clone());
        let at = self.give(&Type::INT, 0, vec![]);
        let line = self.new_var(&self.maker.shapes.world.option(Type::Text));
        let (count, name) = match names {
            [count, name] => (*count, *name),
            _ => (None, names.first().copied().flatten()),
        };
        let fail = fails.then_some(self.out);
        self.repeat(
            |writer, done| {
                writer.calls_library(span);
                writer.push(Op::Give { to: line, value: call!(&next, Code::Arg(0)), args: vec![(held, Mode::Own)], fail, how: How::New });
                writer.jump_if(Code::Arg(0).part("has").not(), vec![(line, Mode::Borrow)], done);
                if let Some(count) = count {
                    writer.set(count, at);
                }
                if let Some(name) = name {
                    writer.put(name, Code::Arg(0).part("value"), vec![(line, Mode::Own)], How::New);
                }
            },
            |writer, _| writer.act(vec![one_more(at)], vec![]),
            body,
        );
    }
}

fn one_more(var: Var) -> Line {
    set(Code::Var(var), Code::Var(var).plus(1))
}
