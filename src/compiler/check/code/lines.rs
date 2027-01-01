//! Checks lines of code: names, changes and loops.

use crate::compiler::check::checker::{Checker, LocalKind, PlaceKind};
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, ExprKind, Name};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::collections::HashSet;

impl<'a> Checker<'a> {
    /// Checks lines of code, and gives the type of the last.
    // @spec LANG-023, LANG-025, FLOW-045
    pub fn body(&mut self, block: &'a tree::Block, wanted: Option<&Type>) -> (Body, Type) {
        let visible = self.place.scope.len();
        let cover = std::mem::take(&mut self.place.cover);
        let made = std::mem::replace(&mut self.place.names_made, false);
        let mut lines = Vec::new();
        let mut last = Type::Nothing;
        let showing = self.place.showing;
        let before = std::mem::take(&mut self.place.before);
        // What the line around this block still has to settle waits until that line ends.
        let waiting = (std::mem::take(&mut self.unsettled), std::mem::take(&mut self.asked));
        // The names made in a step are for the steps after it too, so its lines stand
        // among the others.
        let mut all: Vec<(Option<&'a tree::Words>, &'a tree::Line)> = Vec::new();
        let mut ends = Vec::new();
        for line in &block.lines {
            match &line.kind {
                tree::LineKind::Step { words, body } => {
                    self.step_says(line.span, words, body);
                    all.extend(body.lines.iter().enumerate().map(|(at, line)| (Some(words).filter(|_| at == 0), line)));
                    ends.push(all.len());
                }
                _ => all.push((None, line)),
            }
        }
        for (number, (step, line)) in all.iter().copied().enumerate() {
            let is_last = number + 1 == all.len();
            if let Some(words) = step {
                lines.push(Line { span: words.span, kind: LineKind::Step(words.plain().unwrap_or_default()) });
            } else if ends.contains(&number) {
                lines.push(Line { span: line.span, kind: LineKind::Step(String::new()) });
            }
            let (mut checked, of, key) = self.line(line, wanted.filter(|_| is_last), showing);
            self.line_done();
            if showing {
                lines.append(&mut self.place.before);
                self.show_line(checked, &of, key, &mut lines);
                continue;
            }
            last = of;
            if !is_last {
                if self.settled(&last) == Type::Never {
                    let word = leaving_word(line);
                    self.report(all[number + 1].1.span, format!("this never runs, because {word} always leaves before it"));
                    lines.push(checked);
                    break;
                }
                self.unused_value(&mut checked, &last);
            }
            lines.push(checked);
        }
        self.place.scope.truncate(visible);
        (self.place.cover, self.place.names_made) = (cover, made);
        (self.place.showing, self.place.before) = (showing, before);
        self.unsettled.splice(0..0, waiting.0);
        self.asked.splice(0..0, waiting.1);
        (Body { lines }, last)
    }

    /// Checks one line. `showing` says whether a view shows what it gives, which
    /// the lines inside an `if`, a `match` or a `for` then do too.
    fn line(&mut self, line: &'a tree::Line, wanted: Option<&Type>, showing: bool) -> (Line, Type, Option<Value>) {
        let span = line.span;
        let mut key = None;
        self.place.showing = showing && match &line.kind {
            tree::LineKind::For { .. } => true,
            tree::LineKind::Expr(expr) => matches!(expr.kind, ExprKind::If { .. } | ExprKind::Match { .. }),
            _ => false,
        };
        let (kind, of) = match &line.kind {
            tree::LineKind::Name { var, name, kind, value } => {
                if *var && self.place.kind == PlaceKind::View {
                    self.report(span, "a view says what to show, so a var belongs in a function");
                }
                let wanted = kind.as_ref().map(|kind| self.type_of(kind));
                let value = self.named_value(name, wanted.as_ref(), value);
                let never = self.settled(&value.of) == Type::Never;
                let after = if never { Type::Never } else { Type::Nothing };
                if name.text == "_" {
                    return (Line { span, kind: LineKind::Set(None, value) }, after, None);
                }
                let of = wanted.unwrap_or_else(|| value.of.clone());
                self.case_of(if *var { "a var" } else { "a const" }, name, false);
                let not_zero = self.not_zero(&value);
                let id = self.local(&name.text, name.span, of, if *var { LocalKind::Var } else { LocalKind::Const });
                if not_zero {
                    self.place.not_zero.insert(id);
                }
                (LineKind::Set(Some(id), value), after)
            }
            tree::LineKind::Change { to, sign, value } => self.change(span, to, *sign, value),
            tree::LineKind::For { names, tried, over, keyed, body } => self.each(span, names, *tried, over, keyed.as_ref(), body),
            tree::LineKind::While { .. } if self.not_in_a_view(span, "while") => (LineKind::Value(Value::wrong(span)), Type::Wrong),
            tree::LineKind::While { test, body } => (self.repeat(span, test, body), Type::Nothing),
            tree::LineKind::View { view, keyed, children } => {
                let (value, given) = self.view_line(view, keyed.as_ref(), children.as_ref());
                key = given;
                let of = value.of.clone();
                (LineKind::Value(value), of)
            }
            tree::LineKind::Step { .. } => unreachable!("the lines of a step stand among those around it"),
            tree::LineKind::Swap { what, with, why } => (self.swap(span, what, with, why.as_ref()), Type::Nothing),
            tree::LineKind::Expr(expr) => {
                let value = self.expr(expr, wanted);
                let of = value.of.clone();
                (LineKind::Value(value), of)
            }
        };
        (Line { span, kind }, of, key)
    }

    /// Checks what the words of a step say.
    // @spec TEST-014
    fn step_says(&mut self, span: Span, words: &'a tree::Words, body: &'a tree::Block) {
        if words.is_empty() {
            self.report(words.span, "a step says what happens in it");
        } else if words.plain().is_none() {
            self.report(words.span, "a step is only words, so it has nothing to insert. For a plain brace, write \\{");
        }
        if body.lines.is_empty() {
            self.report(span, "this step does nothing");
        }
    }

    /// Makes a line of a test that gives a `Bool` a check. Says whether it did.
    // @spec TEST-010
    pub fn checks(&mut self, line: &mut Line, of: &Type) -> bool {
        if self.place.kind != PlaceKind::Test || self.settled(of) != Type::Bool {
            return false;
        }
        let LineKind::Value(value) = &mut line.kind else { return false };
        line.kind = LineKind::Check(std::mem::replace(value, Value::wrong(line.span)));
        self.place.checks += 1;
        true
    }

    /// Reports a line whose value goes nowhere.
    pub fn unused_value(&mut self, line: &mut Line, of: &Type) {
        if self.checks(line, of) {
            return;
        }
        let of = self.settled(of);
        if of.is_value() && !self.lost(Some(line)) {
            let of = self.world.a(&of);
            self.report(line.span, format!("this gives {of} that nothing uses"));
        }
    }

    /// Reports a new form of something that is made and then lost.
    // @spec DATA-030
    pub fn lost(&mut self, line: Option<&Line>) -> bool {
        let Some(Line { kind: LineKind::Value(value), span }) = line else { return false };
        let Kind::Call { function, args, .. } = &value.kind else { return false };
        if self.world.functions[*function].file != 0 || args.first().is_none_or(|on| self.settled(&on.of) != self.settled(&value.of)) {
            return false;
        }
        let (what, of) = (self.written(*span), self.world.name(&self.settled(&value.of)));
        self.report(*span, format!("{what} gives a new {of}, and nothing keeps it"));
        true
    }

    /// The value given to a name.
    pub fn named_value(&mut self, name: &Name, wanted: Option<&Type>, tree: &'a tree::Expr) -> Value {
        self.place.defining = vec![name.text.clone()];
        let value = self.expr(tree, wanted);
        self.place.defining.clear();
        let Some(wanted) = wanted else {
            if self.settled(&value.of) == Type::Nothing {
                self.report(tree.span, format!("{} gives nothing, so there is nothing to name", self.written(tree.span)));
                return Value::wrong(tree.span);
            }
            return value;
        };
        self.fit(value, wanted).unwrap_or_else(|value| {
            let (wants, given) = (self.a(wanted), self.a(&value.of));
            let problem = Problem::new(value.span, format!("{} holds {wants}, but this gives {given}", name.text));
            self.mismatch(problem, wanted, &value);
            value
        })
    }

    // ---- Loops ----

    // @spec FLOW-035, FLOW-019
    fn repeat(&mut self, span: Span, test: &'a tree::Expr, block: &'a tree::Block) -> LineKind {
        let visible = self.place.scope.len();
        self.forget_changed(block);
        let before = self.place.not_zero.clone();
        let test = self.test(test, "while");
        self.learn(&test, true);
        if block.lines.is_empty() {
            self.report(span, "this while does nothing");
        }
        let body = self.turn(block);
        self.place.scope.truncate(visible);
        self.place.not_zero = before;
        LineKind::While { test, body }
    }

    /// The lines that a loop repeats.
    fn turn(&mut self, block: &'a tree::Block) -> Body {
        self.place.loops += 1;
        let (mut body, of) = self.body(block, None);
        self.place.loops -= 1;
        if let Some(last) = body.lines.last_mut() {
            self.unused_value(last, &of);
        }
        body
    }

    // @spec FLOW-030, FLOW-031, FLOW-033, FLOW-034, FLOW-037
    fn each(&mut self, span: Span, names: &'a [Name], tried: Option<Span>, over: &'a tree::Expr, keyed: Option<&'a tree::Expr>, block: &'a tree::Block) -> (LineKind, Type) {
        let showing = std::mem::replace(&mut self.place.showing, false);
        let mut value = if let Some(tried) = tried { self.tried(tried, over, None) } else { self.expr(over, None) };
        let of = self.settled(&value.of);
        let known = self.world.known;
        // What one name takes, what two take, and what this is called.
        let (first, second, what) = match &of {
            Type::Range(num) => (Type::Num(*num), None, "a range"),
            Type::Made(id, inside) if *id == known.list => (inside[0].clone(), Some((Type::INT, inside[0].clone())), "a list"),
            Type::Made(id, inside) if *id == known.map => (inside[0].clone(), Some((inside[0].clone(), inside[1].clone())), "a map"),
            // @spec PTR-024
            Type::Made(id, inside) if *id == known.pool => (inside[0].clone(), Some((Type::Made(known.reference, inside.clone()), inside[0].clone())), "a pool"),
            Type::Made(id, inside) if *id == known.set => (inside[0].clone(), None, "a set"),
            Type::Made(id, inside) if *id == known.queue => (inside[0].clone(), None, "a queue"),
            _ if self.world.steps_of(&of).is_some() => {
                if let (Some(step), None) = (self.world.steps_of(&of), tried) {
                    self.can_fail(over.span, &self.world.functions[step].fails.clone());
                }
                (Type::Text, Some((Type::INT, Type::Text)), "these lines")
            }
            other => {
                if *other == Type::Text {
                    let written = self.written(over.span);
                    self.report(over.span, format!("for cannot go through a Text. Its characters can be, with {written}.characters"));
                } else if !matches!(other, Type::Wrong | Type::Never) {
                    let other = self.world.a(other);
                    self.report(over.span, format!("for cannot go through {other}"));
                }
                value.of = Type::Wrong;
                (Type::Wrong, Some((Type::Wrong, Type::Wrong)), "")
            }
        };
        let types = match (names, second) {
            ([_, _], Some((first, second))) => vec![first, second],
            ([_, extra], None) => {
                self.report(extra.span, format!("{what} gives one name, not two"));
                vec![Type::Wrong, Type::Wrong]
            }
            _ => vec![first],
        };
        let visible = self.place.scope.len();
        self.forget_changed(block);
        let before = self.place.not_zero.clone();
        let mut locals = Vec::new();
        for (name, of) in names.iter().zip(types) {
            if name.text == "_" {
                locals.push(None);
                continue;
            }
            self.case_of("a name", name, false);
            locals.push(Some(self.local(&name.text, name.span, of, LocalKind::Name)));
        }
        if let (false, Some(keyed)) = (showing, keyed) {
            self.report(keyed.span, "keyed is for a view, where each line keeps its own memory");
        }
        let key = keyed.filter(|_| showing).map(|tree| {
            let key = self.view_key(tree);
            self.line_done();
            key
        });
        if showing && key.is_none() {
            let name = names.last().map_or("item", |name| name.text.as_str());
            let first = format!("try: for {} in {} keyed {name}", names.iter().map(|name| name.text.as_str()).collect::<Vec<_>>().join(", "), self.written(over.span));
            self.problems.push(Problem::new(over.span, "a for in a view ends with keyed, so that each line keeps its own memory").note(first));
        }
        let mut before_loop = std::mem::take(&mut self.place.before);
        let mut lines = key.map_or(vec![], |key| self.turn_place(key, &mut before_loop));
        self.place.showing = showing;
        if block.lines.is_empty() {
            self.report(span, "this for does nothing");
        }
        let body = self.turn(block);
        self.place.before = before_loop;
        lines.extend(body.lines);
        self.place.scope.truncate(visible);
        self.place.not_zero = before;
        (LineKind::For { names: locals, over: value, body: Body { lines } }, Type::Nothing)
    }

    /// Forgets that the names a loop changes are not zero, since the start of a
    /// turn also comes after the end of the one before.
    fn forget_changed(&mut self, block: &tree::Block) {
        let mut changed = HashSet::new();
        changes(block, &mut changed);
        let locals = &self.place.locals;
        self.place.not_zero.retain(|id| !changed.contains(locals[*id].name.as_str()));
    }

    // ---- Changing ----

    // @spec EXPR-060, EXPR-062, LANG-050, DATA-010, DATA-020, APP-003
    fn change(&mut self, span: Span, to: &'a tree::Expr, sign: Option<char>, tree: &'a tree::Expr) -> (LineKind, Type) {
        let Some((id, path, whole)) = self.target(to, Some(tree)) else {
            self.expr(tree, None);
            return (LineKind::Value(Value::wrong(span)), Type::Nothing);
        };
        let of = whole.of.clone();
        // What a position or key gives is an Option to read, and what it holds to write.
        let of = match (&whole.kind, &of) {
            (Kind::Item(..), Type::Made(_, inside)) => inside[0].clone(),
            _ => of,
        };
        let what = self.written(to.span);
        let mut value = self.expr(tree, Some(&of));
        if let Some(sign) = sign {
            if matches!(whole.kind, Kind::Item(..)) {
                let by = self.written(tree.span);
                self.problems.push(Problem::new(span, format!("{what} may not be there to change")).note(format!("try: {what} = ({what} else 0) {sign} {by}")));
                return (LineKind::Value(Value::wrong(span)), Type::Nothing);
            }
            let float = self.settled(&of).num().is_some_and(Num::is_float);
            if sign == '/' && !float && !self.not_zero(&value) && self.settled(&value.of) != Type::Wrong {
                let by = self.written(tree.span);
                self.problems.push(Problem::new(tree.span, format!("{by} may be 0 here, and /= cannot fail")).note(format!("try: {what} = try {what} / {by}")));
            }
            value = self.sum(span, sign, whole, value, true);
        }
        let value = self.fit(value, &of).unwrap_or_else(|value| {
            let (wants, given) = (self.a(&of), self.a(&value.of));
            let problem = Problem::new(tree.span, format!("{what} holds {wants}, but this gives {given}"));
            self.mismatch(problem, &of, &value);
            value
        });
        if path.is_empty() {
            if self.not_zero(&value) {
                self.place.not_zero.insert(id);
            } else {
                self.place.not_zero.remove(&id);
            }
        }
        let after = if self.settled(&value.of) == Type::Never { Type::Never } else { Type::Nothing };
        (LineKind::Change { name: id, path, value }, after)
    }

    /// What a line changes to a value, or a call lends if there is none: the name, the
    /// way to the part, and the part as it is now.
    fn target(&mut self, to: &'a tree::Expr, value: Option<&tree::Expr>) -> Option<(LocalId, Vec<Step>, Value)> {
        let mut parts = Vec::new();
        let mut at = to;
        let name = loop {
            match &at.kind {
                ExprKind::Name(name) => break name,
                ExprKind::Field { on, .. } | ExprKind::Item { on, .. } => {
                    parts.push((at, on));
                    at = on;
                }
                _ => {
                    let what = if value.is_some() { "= gives a new value to a var, a state or a part of one" } else { "only a var, a state or a part of one can be lent" };
                    self.report(to.span, what);
                    return None;
                }
            }
        };
        // @spec TEST-032
        let mock = self.place.scope.iter().rev().find(|id| self.place.locals[**id].name == *name).and_then(|id| if let Type::Made(of, _) = &self.place.locals[*id].of { self.world.mock_of(*of) } else { None });
        if let (Some(mock), Some((tree::Expr { kind: ExprKind::Field { name: state, .. }, .. }, _))) = (mock, parts.last()) {
            let of = &self.world.mocks[mock].tree.name.text;
            self.report(to.span, format!("only an action of {of} changes {}", state.text));
            return None;
        }
        let (id, state) = self.changeable(at.span, name)?;
        let mut whole = Value::new(Kind::Local(id), self.place.locals[id].of.clone(), at.span);
        let mut path = Vec::new();
        if let Some((owner, index, of)) = state {
            whole = Value::new(Kind::Field(Box::new(whole), index), of, at.span);
            path.push(Step::Field(owner, index));
        }
        for (part, on) in parts.into_iter().rev() {
            let mut owner = self.settled(&whole.of);
            // @spec REUSE-010
            if let (Type::Generic(id), ExprKind::Field { name: field, .. }) = (&owner, &part.kind) {
                if self.world.part_fields(*id).iter().any(|known| known.name == field.text) {
                    let (what, whole) = (self.world.a(&owner), self.written(on.span));
                    let to = value.map_or("...".to_string(), |value| self.written(value.span));
                    let problem = Problem::new(part.span, format!("{what} may have rules, so a part of it cannot be changed alone"));
                    self.problems.push(problem.note(format!("try: {whole} = try {whole}.copy({}: {to})", field.text)));
                    return None;
                }
            }
            if let (Kind::Item(..), Type::Made(_, inside)) = (&whole.kind, &owner) {
                owner = inside[0].clone();
            }
            match &part.kind {
                ExprKind::Field { name: field, .. } => {
                    let record = match &owner {
                        Type::Made(id, inside) if !self.is_sealed(field.span, *id) => self.world.fields(*id, inside).map(|fields| (*id, fields)),
                        _ => None,
                    };
                    let Some((record, fields)) = record else {
                        if owner != Type::Wrong {
                            let owner = self.world.a(&owner);
                            self.report(field.span, format!("{owner} has no part called {} to change", field.text));
                        }
                        return None;
                    };
                    let Some(index) = fields.iter().position(|known| known.name == field.text) else {
                        self.no_field(field, &owner, &fields);
                        return None;
                    };
                    if !self.world.types[record].rules.is_empty() {
                        let (what, whole) = (self.world.a(&owner), self.written(on.span));
                        let problem = Problem::new(part.span, format!("{what} has rules, so a part of it cannot be changed alone"));
                        // @spec PTR-010
                        let note = match value {
                            Some(value) => format!("try: {whole} = try {whole}.copy({}: {})", field.text, self.written(value.span)),
                            None => format!("try: lend a var of its own, and then {whole} = try {whole}.copy({}: ...)", field.text),
                        };
                        self.problems.push(problem.note(note));
                        return None;
                    }
                    path.push(Step::Field(owner, index));
                    whole = Value::new(Kind::Field(Box::new(whole), index), fields[index].of.clone(), part.span);
                }
                ExprKind::Item { at: key, .. } => {
                    let Some((wanted, inner)) = self.looked_up(&owner) else {
                        if owner != Type::Wrong {
                            let owner = self.world.a(&owner);
                            self.report(part.span, format!("{owner} has no items to change"));
                        }
                        return None;
                    };
                    let key = self.key(key, &wanted, &owner);
                    path.push(Step::Item(owner, key.clone()));
                    whole = Value::new(Kind::Item(Box::new(whole), Box::new(key)), self.world.option(inner), part.span);
                }
                _ => unreachable!("only fields and items are parts"),
            }
        }
        Some((id, path, whole))
    }

    /// Lends a place to a call.
    // @spec PTR-003, PTR-010
    pub fn lend(&mut self, span: Span, to: &'a tree::Expr) -> Option<Value> {
        let (id, path, whole) = self.target(to, None)?;
        let of = match (&whole.kind, &whole.of) {
            (Kind::Item(..), Type::Made(_, inside)) => inside[0].clone(),
            (_, of) => of.clone(),
        };
        self.place.about[id].used = true;
        self.place.not_zero.remove(&id);
        Some(Value::new(Kind::Lend { name: id, path }, of, span))
    }

    /// Reports a place that a call lends while something else in the call uses it.
    // @spec PTR-005, PTR-006
    pub fn lent_once(&mut self, called: &str, values: &[Value]) {
        for (at, value) in values.iter().enumerate() {
            let Kind::Lend { name, path } = &value.kind else { continue };
            let what = self.written(value.span).trim_start_matches("shared").trim_start().to_string();
            for (other_at, other) in values.iter().enumerate().filter(|(other, _)| *other != at) {
                if let Kind::Lend { name: second, path: others } = &other.kind {
                    if other_at > at && name == second {
                        let also = self.written(other.span).trim_start_matches("shared").trim_start().to_string();
                        let problem = match meets(path, others) {
                            Meets::Never => continue,
                            Meets::Whole if path.len() == others.len() => format!("{called} is lent {what} twice"),
                            Meets::Whole if path.len() < others.len() => format!("{called} is lent {what} and a part of it, {also}"),
                            Meets::Whole => format!("{called} is lent {also} and a part of it, {what}"),
                            Meets::Maybe => format!("{called} is lent {what} and {also}, which may be the same place"),
                        };
                        self.report(other.span, problem);
                        return;
                    }
                }
                if uses(&mut other.clone(), *name, path) {
                    let also = self.written(other.span);
                    self.problems.push(Problem::new(other.span, format!("{called} is lent {what}, so nothing else in the call can use it")).note(format!("try: give {also} to a const first")));
                    return;
                }
            }
        }
    }

    /// What a position or key must be, and what it finds.
    pub fn looked_up(&self, owner: &Type) -> Option<(Type, Type)> {
        match owner {
            Type::Made(id, inside) if *id == self.world.known.list => Some((Type::INT, inside[0].clone())),
            Type::Made(id, inside) if *id == self.world.known.map => Some((inside[0].clone(), inside[1].clone())),
            Type::Made(id, inside) if *id == self.world.known.pool => Some((Type::Made(self.world.known.reference, inside.clone()), inside[0].clone())),
            _ => None,
        }
    }

    /// The name whose value a line changes: a var, or the state with one of its parts.
    fn changeable(&mut self, span: Span, name: &str) -> Option<(LocalId, Option<(Type, usize, Type)>)> {
        if let Some(id) = self.place.scope.iter().rev().find(|id| self.place.locals[**id].name == name).copied() {
            let what = match self.place.about[id].kind {
                LocalKind::Var => {
                    self.place.about[id].changed = true;
                    return Some((id, None));
                }
                LocalKind::Lent => {
                    // Whoever lent it reads it.
                    self.place.about[id].used = true;
                    return Some((id, None));
                }
                LocalKind::Param => "is a parameter",
                LocalKind::Const => "is a const",
                LocalKind::State => {
                    let view = self.place.name.clone();
                    self.report(span, format!("only an action of {view} can change {name}"));
                    return None;
                }
                _ => "got its value from a pattern or a loop",
            };
            // A line of a `together` that read it already has it as it was.
            let taken = self.place.takes.iter().find(|(_, inside)| *inside == id).map(|(from, _)| *from);
            if let (true, Some(from), Some(outer)) = (self.place.task, taken, &self.place.outer) {
                if [LocalKind::Var, LocalKind::Lent].contains(&outer.about[from].kind) {
                    self.report(span, format!("{name} is outside this together, and its lines cannot change it"));
                    return None;
                }
            }
            // Reading it here would only be reported as never happening.
            self.place.about[id].used = true;
            self.report(span, format!("{name} {what}, so it never changes"));
            return None;
        }
        if let (Some((now, state)), true) = (self.place.state, self.place.kind.acts()) {
            let fields = self.world.fields(state, &[]).unwrap_or_default();
            if let Some(index) = fields.iter().position(|field| field.name == name) {
                return Some((now, Some((Type::Made(state, vec![]), index, fields[index].of.clone()))));
            }
        }
        let lent = || self.place.outer.as_ref().is_some_and(|outer| outer.scope.iter().any(|id| outer.locals[*id].name == name && outer.about[*id].kind == LocalKind::Lent));
        if self.place.task && (lent() || self.taken(name).is_some_and(|(what, _)| ["a var", "a state"].contains(&what))) {
            self.report(span, format!("{name} is outside this together, and its lines cannot change it"));
        } else if self.place.outer.is_some() && self.taken(name).is_some_and(|(what, _)| what != "a function") {
            self.report(span, format!("{name} is outside this function value, which cannot change it"));
        } else if self.state_named(self.file, name) {
            let whose = if self.in_a_view() { "an action of the app" } else { "an action" };
            self.report(span, format!("only {whose} can change {name}"));
        } else if let Some(meaning) = self.world.names[self.file].get(name).copied() {
            let what = self.what(meaning);
            self.report(span, format!("{name} is {what}, so it never changes"));
        } else {
            let what = if self.place.kind.acts() { "state" } else { "var" };
            let mut known: Vec<String> = self.place.scope.iter().map(|id| self.place.locals[*id].name.clone()).collect();
            if let Some((_, state)) = self.place.state {
                known.extend(self.world.fields(state, &[]).unwrap_or_default().into_iter().map(|field| field.name));
            }
            let problem = Problem::new(span, format!("there is no {what} called {name}"));
            self.problems.push(problem.suggest(name, known.iter().map(String::as_str)));
        }
        None
    }

    pub fn no_field(&mut self, field: &Name, owner: &Type, fields: &[Field]) {
        let what = self.world.a(owner);
        let app = matches!(owner, Type::Made(id, _) if self.world.is_app(*id));
        let kind = if app { "state" } else { "field" };
        let problem = Problem::new(field.span, format!("{what} has no {kind} called {}", field.text));
        self.problems.push(problem.suggest(&field.text, fields.iter().map(|field| field.name.as_str())));
    }
}

/// Whether two parts of one name share something.
#[derive(PartialEq)]
enum Meets {
    Never,
    Maybe,
    Whole,
}

fn meets(one: &[Step], other: &[Step]) -> Meets {
    let mut found = Meets::Whole;
    for steps in one.iter().zip(other) {
        match steps {
            (Step::Field(_, a), Step::Field(_, b)) if a != b => return Meets::Never,
            (Step::Item(_, a), Step::Item(_, b)) => match (fixed(a), fixed(b)) {
                (Some(a), Some(b)) if a != b => return Meets::Never,
                (Some(_), Some(_)) => {}
                _ => found = Meets::Maybe,
            },
            _ => {}
        }
    }
    found
}

/// A position or key that is written in the code.
fn fixed(key: &Value) -> Option<String> {
    match &key.kind {
        Kind::Number(digits) => Some(digits.clone()),
        Kind::Text(parts) => match &parts[..] {
            [] => Some(String::new()),
            [TextPart::Plain(text)] => Some(text.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Whether working out a value uses a part of a name, or something around or in it.
fn uses(value: &mut Value, name: LocalId, path: &[Step]) -> bool {
    /// The name that this is a part of, and the way to it.
    fn way(value: &Value) -> Option<(LocalId, Vec<Step>)> {
        let (on, step) = match &value.kind {
            Kind::Local(id) => return Some((*id, vec![])),
            Kind::Lend { name, path } => return Some((*name, path.clone())),
            Kind::Field(on, index) => (on, Step::Field(on.of.clone(), *index)),
            Kind::Item(on, key) => (on, Step::Item(on.of.clone(), Value::clone(key))),
            _ => return None,
        };
        let (name, mut steps) = way(on)?;
        steps.push(step);
        Some((name, steps))
    }
    fn keys(value: &mut Value, name: LocalId, path: &[Step]) -> bool {
        match &mut value.kind {
            Kind::Field(on, _) => keys(on, name, path),
            Kind::Item(on, key) => keys(on, name, path) || uses(key, name, path),
            Kind::Lend { path: steps, .. } => steps.iter_mut().any(|step| if let Step::Item(_, key) = step { uses(key, name, path) } else { false }),
            _ => false,
        }
    }
    if let Some((used, steps)) = way(value) {
        return used == name && meets(path, &steps) != Meets::Never || keys(value, name, path);
    }
    if let Kind::Function(closure) = &value.kind {
        return closure.takes.iter().any(|(outside, _)| *outside == name);
    }
    let mut found = false;
    value.kind.each_mut(&mut |part| match part {
        Part::Value(value) => found |= uses(value, name, path),
        Part::Body(body) => found |= used_in(body, name, path),
    });
    found
}

fn used_in(body: &mut Body, name: LocalId, path: &[Step]) -> bool {
    body.lines.iter_mut().any(|line| match &mut line.kind {
        LineKind::Set(_, value) | LineKind::Value(value) | LineKind::Check(value) => uses(value, name, path),
        LineKind::Change { name: changed, value, .. } => *changed == name || uses(value, name, path),
        LineKind::For { over, body, .. } => uses(over, name, path) || used_in(body, name, path),
        LineKind::While { test, body } => uses(test, name, path) || used_in(body, name, path),
        LineKind::Swap(swaps) => swaps.iter_mut().any(|(_, value)| uses(value, name, path)),
        LineKind::Step(_) => false,
    })
}

/// The names that some lines give new values to, or lend.
fn changes(block: &tree::Block, found: &mut HashSet<String>) {
    fn in_expr(expr: &tree::Expr, found: &mut HashSet<String>) {
        if let ExprKind::Shared(value) = &expr.kind {
            found.extend(value.named().cloned());
        }
        match &expr.kind {
            ExprKind::If { test, then, other } => {
                in_expr(test, found);
                changes(then, found);
                other.iter().for_each(|other| changes(other, found));
            }
            ExprKind::Match { on, branches } => {
                in_expr(on, found);
                for branch in branches {
                    branch.test.iter().for_each(|test| in_expr(test, found));
                    changes(&branch.body, found);
                }
            }
            ExprKind::With { opens, body } => {
                opens.iter().for_each(|(_, value)| in_expr(value, found));
                changes(body, found);
            }
            ExprKind::Together(body) => changes(body, found),
            ExprKind::Text(words) | ExprKind::Bug(words) => {
                words.parts.iter().for_each(|part| if let tree::Part::Insert(value) = part { in_expr(value, found) });
            }
            ExprKind::List(items) => items.iter().for_each(|item| in_expr(item, found)),
            ExprKind::Map(pairs) => {
                for (key, value) in pairs {
                    in_expr(key, found);
                    in_expr(value, found);
                }
            }
            ExprKind::Call { on, args } => {
                in_expr(on, found);
                args.iter().for_each(|arg| in_expr(&arg.value, found));
            }
            ExprKind::Item { on: a, at: b } | ExprKind::Two { left: a, right: b, .. } | ExprKind::Else { value: a, other: b } => {
                in_expr(a, found);
                in_expr(b, found);
            }
            ExprKind::Field { on: inner, .. }
            | ExprKind::Negative(inner)
            | ExprKind::Not(inner)
            | ExprKind::Is { value: inner, .. }
            | ExprKind::Try(inner)
            | ExprKind::Parens(inner)
            | ExprKind::Shared(inner)
            | ExprKind::Fail(inner)
            | ExprKind::Return(Some(inner)) => in_expr(inner, found),
            // A function value can change only names of its own.
            ExprKind::Function { .. } | ExprKind::Number(_) | ExprKind::Bool(_) | ExprKind::Name(_) | ExprKind::Return(None) | ExprKind::Break | ExprKind::Continue => {}
        }
    }
    for line in &block.lines {
        match &line.kind {
            tree::LineKind::Change { to, value, .. } => {
                if let ExprKind::Name(name) = &to.kind {
                    found.insert(name.clone());
                }
                in_expr(value, found);
            }
            tree::LineKind::For { over, body, .. } => {
                in_expr(over, found);
                changes(body, found);
            }
            tree::LineKind::While { test, body } => {
                in_expr(test, found);
                changes(body, found);
            }
            tree::LineKind::Name { value, .. } => in_expr(value, found),
            tree::LineKind::Expr(expr) => in_expr(expr, found),
            tree::LineKind::Step { body, .. } => changes(body, found),
            tree::LineKind::Swap { with, .. } => in_expr(with, found),
            tree::LineKind::View { .. } => {}
        }
    }
}

/// The word that makes a line always leave.
fn leaving_word(line: &tree::Line) -> &'static str {
    const OTHER: &str = "the line before it";
    fn of(expr: &tree::Expr) -> &'static str {
        match &expr.kind {
            ExprKind::Return(_) => "return",
            ExprKind::Break => "break",
            ExprKind::Continue => "continue",
            ExprKind::Fail(_) => "fail",
            ExprKind::Bug(_) => "bug",
            ExprKind::Call { on, .. } if matches!(&on.kind, ExprKind::Field { on, name } if name.text == "exit" && matches!(&on.kind, ExprKind::Name(name) if name == tree::SYSTEM)) => "system.exit",
            ExprKind::If { then, .. } => then.lines.last().map_or(OTHER, leaving_word),
            ExprKind::Match { branches, .. } => branches.first().and_then(|branch| branch.body.lines.last()).map_or(OTHER, leaving_word),
            ExprKind::Try(inner) | ExprKind::Parens(inner) => of(inner),
            _ => OTHER,
        }
    }
    match &line.kind {
        tree::LineKind::Expr(expr) | tree::LineKind::Name { value: expr, .. } => of(expr),
        _ => OTHER,
    }
}
