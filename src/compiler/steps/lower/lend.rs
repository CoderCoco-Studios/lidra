//! Lending places to calls, and giving back what a function was lent. A place is the
//! address of whoever calls' variable, or of a part of it. While a function runs it
//! holds the value itself, so a list that nothing else holds is changed where it is.

use super::*;

/// What a call is given.
pub(super) struct Given {
    /// Lines that find the places.
    pub before: Vec<Line>,
    pub codes: Vec<Code>,
    pub args: Args,
}

impl Writer<'_, '_> {
    /// Works out what a call is given, in order.
    // @spec PTR-002, PTR-003, PTR-009
    pub(super) fn given(&mut self, values: &[&Value]) -> Given {
        let mut parts: Vec<&Value> = Vec::new();
        for value in values {
            if let Kind::Lend { path, .. } = &value.kind {
                parts.extend(path.iter().filter_map(|step| if let Step::Item(_, key) = step { Some(key) } else { None }));
            } else {
                parts.push(value);
            }
        }
        let mut made = self.all(&parts).into_iter();
        let (mut before, mut codes, mut args) = (Vec::new(), Vec::new(), Vec::new());
        for value in values {
            let Kind::Lend { name: on, path } = &value.kind else {
                args.extend(made.next().map(|var| (var, Mode::Own)));
                codes.push(Code::Arg(args.len() - 1));
                continue;
            };
            args.push((*on, Mode::Borrow));
            let first = Code::Arg(args.len() - 1).place();
            if path.is_empty() {
                codes.push(first);
                continue;
            }
            let site = self.site_of(value.span, self.maker.shapes.world.files.written(value.span).trim_start_matches("shared").trim_start());
            let (of, all) = (self.maker.shapes.of(&self.fill.of_type(&value.of)), code::of(&self.vars[*on].of));
            let place = format!("s{}", codes.len());
            let mut finds = vec![let_("p0", all.at(), first)];
            for (at, step) in path.iter().enumerate() {
                let key = if let Step::Item(..) = step { made.next() } else { None };
                finds.extend(self.stepped(step, at, key, &site, &format!("p{}", at + 1), &mut args));
            }
            finds.push(set(&place, format!("p{}", path.len())));
            before.extend([later(&place, of.at()), Line::Scope(finds)]);
            codes.push(place.into());
        }
        Given { before, codes, args }
    }

    /// Writes the code of a function that may be lent something. If it gives back an
    /// error, each place holds what it held before.
    // @spec PTR-002, PTR-008, PTR-011
    pub(super) fn borrowing(&mut self, code: &Written, fails: bool, write: impl FnOnce(&mut Self)) {
        self.lent = code.params.iter().copied().filter(|id| code.locals[*id].lent).collect();
        if self.lent.is_empty() {
            return write(self);
        }
        for var in self.lent.clone() {
            self.put(var, lent_place(var), vec![], How::New);
        }
        if !fails {
            return write(self);
        }
        // What cannot be needed again is not held, since that would cost a copy.
        let old: Vec<Var> = self
            .lent
            .clone()
            .into_iter()
            .map(|var| {
                if !Order::of(var).fails_later(&code.body) {
                    return var;
                }
                let old = self.new_var(&self.types[var].clone());
                self.put(old, Code::Arg(0), vec![(var, Mode::Borrow)], How::Part);
                old
            })
            .collect();
        let handler = self.label();
        let (fail, out) = (self.fail, self.out);
        (self.fail, self.out) = (handler, handler);
        let steps = self.steps(write);
        (self.fail, self.out) = (fail, out);
        self.push(Op::Block(handler, steps));
        for (var, old) in self.lent.clone().into_iter().zip(old) {
            self.act(vec![set(lent_place(var), Code::Arg(0))], vec![(old, Mode::Own)]);
        }
        self.push(Op::Jump(out));
    }

    /// Puts what the function was lent back where it came from.
    pub(super) fn give_back(&mut self) {
        for var in self.lent.clone() {
            self.act(vec![set(lent_place(var), Code::Arg(0))], vec![(var, Mode::Own)]);
        }
    }
}

/// The place that a parameter of a function was lent.
fn lent_place(var: Var) -> Code {
    name(format!("s{var}")).there()
}

/// Goes through code in the order it runs, to see whether it can give back an error
/// after it changed what it was lent.
struct Order {
    lent: LocalId,
    changed: bool,
    found: bool,
}

impl Order {
    fn of(lent: LocalId) -> Order {
        Order { lent, changed: false, found: false }
    }

    fn fails_later(mut self, body: &Body) -> bool {
        self.body(&mut body.clone(), false);
        self.found
    }

    fn fail(&mut self) {
        self.found |= self.changed;
    }

    fn body(&mut self, body: &mut Body, tried: bool) {
        for line in &mut body.lines {
            match &mut line.kind {
                LineKind::Set(_, value) | LineKind::Value(value) | LineKind::Check(value) => self.value(value, tried),
                LineKind::Change { name, path, value } => {
                    path.iter_mut().for_each(|step| if let Step::Item(_, key) = step { self.value(key, tried) });
                    self.value(value, tried);
                    self.changed |= *name == self.lent;
                }
                // A turn also comes after the one before it.
                LineKind::For { over, body, .. } => {
                    self.value(over, tried);
                    let read = matches!(over.kind, Kind::Try(_));
                    for _ in 0..2 {
                        // The next line of a file may fail to be read.
                        self.found |= read && self.changed;
                        self.body(body, tried);
                    }
                }
                LineKind::While { test, body } => {
                    for _ in 0..2 {
                        self.value(test, tried);
                        self.body(body, tried);
                    }
                }
                LineKind::Swap(swaps) => swaps.iter_mut().for_each(|(_, value)| self.value(value, tried)),
                LineKind::Step(_) => {}
            }
        }
    }

    /// `tried` says whether an error in here leaves the function.
    fn value(&mut self, value: &mut Value, tried: bool) {
        match &mut value.kind {
            Kind::If { test, then, other } => {
                self.value(test, tried);
                let start = self.changed;
                self.body(then, tried);
                let after = std::mem::replace(&mut self.changed, start);
                other.iter_mut().for_each(|other| self.body(other, tried));
                self.changed |= after;
            }
            Kind::Match(found) => {
                self.value(&mut found.on, tried);
                let mut start = self.changed;
                let mut after = start;
                for branch in &mut found.branches {
                    self.changed = start;
                    branch.test.iter_mut().for_each(|test| self.value(test, tried));
                    start = self.changed;
                    self.body(&mut branch.body, tried);
                    after |= self.changed;
                }
                self.changed = after;
            }
            kind => {
                let tried = tried || matches!(kind, Kind::Try(_));
                // What a call is lent changes only once it has ended well.
                let mut lends = false;
                let lent = self.lent;
                kind.each_mut(&mut |part| match part {
                    Part::Value(value) => {
                        self.value(value, tried);
                        lends |= matches!(value.kind, Kind::Lend { name, .. } if name == lent);
                    }
                    Part::Body(body) => self.body(body, tried),
                });
                if tried || matches!(kind, Kind::Fail(_) | Kind::With { .. } | Kind::Together(_)) {
                    self.fail();
                }
                self.changed |= lends;
            }
        }
    }
}
