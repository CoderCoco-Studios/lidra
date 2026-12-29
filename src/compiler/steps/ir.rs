//! The steps of one function, and where each value's memory is let go.
//!
//! Every counted value has one owner. Going backwards through the steps shows
//! where each variable is used for the last time: there it is handed on, or let go
//! right after. A use that is not the last keeps the value once more.

use crate::compiler::steps::code::*;
use std::collections::{BTreeSet, HashMap};

pub type Var = usize;
pub type Label = usize;

/// What a step does with a variable it uses.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    /// Takes over its value.
    Own,
    /// Only looks at it.
    Borrow,
}

pub type Args = Vec<(Var, Mode)>;

/// In the code of a step, `Code::Arg` is one of its `args` and `Code::To` is where its value goes.
#[derive(Debug)]
pub enum Op {
    /// Gives a variable a value.
    Give { to: Var, value: Code, args: Args, fail: Option<Label>, how: How },
    /// Lines that may give `to` a value themselves.
    Do { to: Option<Var>, lines: Vec<Line>, args: Args, fail: Option<Label> },
    /// Tests something that only looks at what it uses.
    If { test: Code, args: Args, then: Vec<Op>, other: Vec<Op> },
    Switch { on: Code, args: Args, arms: Vec<(usize, Vec<Op>)>, other: Vec<Op> },
    /// Steps that `Jump` can leave.
    Block(Label, Vec<Op>),
    /// Steps that repeat until `Jump` leaves them. `Again` starts the next turn.
    Loop(Label, Vec<Op>),
    Jump(Label),
    Again(Label),
    Return(Option<Var>),
    /// The next steps come from this line.
    From(Place),
    /// A line that never comes back.
    Stop { line: Line, args: Args },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    /// The value is new, and `to` owns it.
    New,
    /// The value is still held by something else, so `to` must keep it.
    Part,
}

/// The label of a function's end when it gives back an error.
pub const FAILED: Label = 0;

pub struct Variable {
    /// The name of its type.
    pub of: String,
    pub counted: bool,
    /// Whether it has a name in the source, by which a debugger shows it.
    pub named: bool,
}

type Live = BTreeSet<Var>;

struct Writer<'a> {
    vars: &'a [Variable],
    /// What is still needed at each label.
    live: HashMap<Label, Live>,
    /// What is still needed at the start of each loop.
    again: HashMap<Label, Live>,
    /// Whether to write lines, or only to find what is needed.
    writes: bool,
    ends: &'a [Line],
}

fn mark(label: Label) -> String {
    format!("l{label}")
}

fn turn(label: Label) -> String {
    format!("again{label}")
}

/// Writes the body of a function, with what keeps and drops its values. `ends` runs before it returns.
pub fn write(vars: &[Variable], params: &[Var], ops: &[Op], result: Option<&str>, ends: &[Line]) -> Vec<Line> {
    let mut writer = Writer { vars, live: HashMap::from([(FAILED, Live::new())]), again: HashMap::new(), writes: true, ends };
    let (needed, mut steps) = writer.block(ops, Live::new());
    let used = crate::compiler::steps::code::vars(&mut steps);
    let named = vars.iter().enumerate().filter(|(var, _)| !params.contains(var) && used.contains(var));
    let mut lines: Vec<Line> = named.map(|(var, about)| later(Code::Var(var), of(&about.of))).collect();
    lines.extend(params.iter().filter(|var| vars[**var].counted && !needed.contains(var)).map(|var| writer.drop(*var)));
    lines.extend(steps);
    if goes_to(&lines, &mark(FAILED)) {
        lines.push(Line::Mark(mark(FAILED)));
    }
    lines.extend(ends.iter().cloned());
    lines.push(Line::Return(result.map(|result| Code::Empty(of(result)))));
    lines
}

impl Writer<'_> {
    fn counted(&self, var: Var) -> bool {
        self.vars[var].counted
    }

    fn drop(&self, var: Var) -> Line {
        Line::Do(call!(format!("drop_{}", self.vars[var].of), Code::Var(var)))
    }

    fn keep(&self, var: Var) -> Line {
        Line::Do(call!(format!("keep_{}", self.vars[var].of), Code::Var(var)))
    }

    /// Says that a value which is let go or handed on can't be shown any more.
    // @spec LLVM-031
    fn gone(&self, var: Var) -> Option<Line> {
        self.vars[var].named.then_some(Line::Gone(var))
    }

    fn drops<'v>(&self, vars: impl IntoIterator<Item = &'v Var>) -> Vec<Line> {
        vars.into_iter().flat_map(|var| std::iter::once(self.drop(*var)).chain(self.gone(*var))).collect()
    }

    /// Goes backwards through steps, given what is needed after them. Gives what is
    /// needed before them, and their lines.
    fn block(&mut self, ops: &[Op], after: Live) -> (Live, Vec<Line>) {
        let mut live = after;
        let mut pieces = Vec::new();
        for op in ops.iter().rev() {
            let (before, piece) = self.op(op, live);
            live = before;
            if self.writes {
                pieces.push(piece);
            }
        }
        (live, pieces.into_iter().rev().flatten().collect())
    }

    /// The lines of a branch, which first lets go of what only other ways need.
    fn branch(&self, whole: &Live, own: &Live, lines: Vec<Line>) -> Vec<Line> {
        let mut all = self.drops(whole.difference(own));
        all.extend(lines);
        all
    }

    fn uses(&self, args: &Args) -> Live {
        args.iter().map(|(var, _)| *var).filter(|var| self.counted(*var)).collect()
    }

    /// Lines, and the mark after them that `Jump` goes to, if any does.
    fn marked(mut lines: Vec<Line>, label: Label) -> Vec<Line> {
        if goes_to(&lines, &mark(label)) {
            lines.push(Line::Mark(mark(label)));
        }
        lines
    }

    fn op(&mut self, op: &Op, after: Live) -> (Live, Vec<Line>) {
        match op {
            Op::Give { to, value, args, fail, how } => self.step(Some(*to), &[set(Code::To, value)], args, *fail, *how, after),
            Op::Do { to, lines, args, fail } => self.step(*to, lines, args, *fail, How::New, after),
            Op::Stop { line, args } => (self.uses(args), filled(vec![line.clone()], &places(args), None)),
            Op::From(place) => (after, vec![Line::From(*place)]),
            Op::Jump(label) => (self.live[label].clone(), vec![Line::Go(mark(*label))]),
            Op::Again(label) => (self.again[label].clone(), vec![Line::Go(turn(*label))]),
            Op::Return(value) => {
                let live = value.iter().copied().filter(|var| self.counted(*var)).collect();
                (live, [self.ends, &[Line::Return(value.map(Code::Var))]].concat())
            }
            Op::If { test, args, then, other } => {
                let (then_live, then) = self.block(then, after.clone());
                let (other_live, other) = self.block(other, after);
                let mut live = self.uses(args);
                live.extend(then_live.iter().chain(&other_live));
                let then = self.branch(&live, &then_live, then);
                let other = self.branch(&live, &other_live, other);
                (live, vec![Line::If(test.clone().filled(&places(args), None), then, other)])
            }
            Op::Switch { on, args, arms, other } => {
                let mut live = self.uses(args);
                let mut parts = Vec::new();
                for (tag, arm) in arms {
                    let (arm_live, arm) = self.block(arm, after.clone());
                    live.extend(&arm_live);
                    parts.push((*tag, arm_live, arm));
                }
                let (other_live, other_lines) = self.block(other, after);
                if !matches!(other.last(), Some(Op::Stop { .. })) {
                    live.extend(&other_live);
                }
                let arms = parts.into_iter().map(|(tag, arm_live, arm)| (tag, self.branch(&live, &arm_live, arm))).collect();
                let other = Some(self.branch(&live, &other_live, other_lines));
                (live, vec![Line::Switch { on: on.clone().filled(&places(args), None), arms, other }])
            }
            Op::Block(label, ops) => {
                self.live.insert(*label, after.clone());
                let (live, lines) = self.block(ops, after);
                (live, Self::marked(lines, *label))
            }
            Op::Loop(label, ops) => {
                self.live.insert(*label, after);
                // What the next turn needs is needed at the end of this one.
                let writes = std::mem::replace(&mut self.writes, false);
                let mut live = Live::new();
                loop {
                    self.again.insert(*label, live.clone());
                    let (found, _) = self.block(ops, live.clone());
                    if found == live {
                        break;
                    }
                    live = found;
                }
                self.writes = writes;
                let (live, lines) = self.block(ops, live);
                let mut whole = vec![Line::Mark(turn(*label)), Line::Turn];
                whole.extend(lines);
                whole.push(Line::Go(turn(*label)));
                (live, Self::marked(whole, *label))
            }
        }
    }

    fn step(&mut self, to: Option<Var>, code: &[Line], args: &Args, fail: Option<Label>, how: How, after: Live) -> (Live, Vec<Line>) {
        let mut later = after.clone();
        if let Some(to) = to {
            later.remove(&to);
        }
        let handler = fail.map(|label| self.live[&label].clone()).unwrap_or_default();
        let still: Live = later.union(&handler).copied().collect();
        let used = self.uses(args);
        let live: Live = still.union(&used).copied().collect();
        if !self.writes {
            return (live, vec![]);
        }
        let mut lines = Vec::new();
        let (mut gone, mut handed) = (Live::new(), Live::new());
        for var in &used {
            let owned = args.iter().filter(|(arg, mode)| arg == var && *mode == Mode::Own).count();
            let borrowed = args.iter().any(|(arg, mode)| arg == var && *mode == Mode::Borrow);
            let stays = still.contains(var) || borrowed || owned == 0;
            lines.extend((0..if stays { owned } else { owned - 1 }).map(|_| self.keep(*var)));
            if stays && !still.contains(var) {
                gone.insert(*var);
            } else if !stays && to != Some(*var) {
                handed.insert(*var);
            }
        }
        lines.extend(filled(code.to_vec(), &places(args), to));
        if how == How::Part {
            lines.extend(to.filter(|to| self.counted(*to)).map(|to| self.keep(to)));
        }
        lines.extend(handed.iter().filter_map(|var| self.gone(*var)));
        lines.extend(self.drops(&gone));
        if let Some(label) = fail {
            let mut leaves = self.drops(later.difference(&handler));
            leaves.push(Line::Go(mark(label)));
            lines.push(when("failed", leaves));
            lines.extend(self.drops(handler.difference(&later)));
        }
        lines.extend(to.filter(|to| self.counted(*to) && !after.contains(to)).map(|to| self.drop(to)));
        (live, lines)
    }
}

fn places(args: &Args) -> Vec<Var> {
    args.iter().map(|(var, _)| *var).collect()
}
