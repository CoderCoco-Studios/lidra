//! Checks work that is done at once: the lines of a `together`, and `Locked` values.

use crate::compiler::check::checker::{About, Checker, Cover, LocalKind, Place, PlaceKind};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, ExprKind};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

impl<'a> Checker<'a> {
    // @spec TOG-002, TOG-003, TOG-004, TOG-005, TOG-006
    pub fn together(&mut self, span: Span, block: &'a tree::Block) -> Value {
        if block.lines.is_empty() {
            self.report(span, "this together does nothing");
        }
        let names: Vec<Option<&str>> = block.lines.iter().map(|line| if let tree::LineKind::Name { name, .. } = &line.kind { Some(name.text.as_str()) } else { None }).collect();
        let mut works = Vec::new();
        for (at, line) in block.lines.iter().enumerate() {
            let siblings = names.iter().enumerate().filter(|(other, _)| *other != at).filter_map(|(_, name)| *name).filter(|name| *name != "_").map(String::from).collect();
            works.push(self.task(line, siblings));
        }
        let mut lines = Vec::new();
        for (line, work) in block.lines.iter().zip(works) {
            let id = match &line.kind {
                tree::LineKind::Name { name, .. } if name.text != "_" => {
                    self.case_of("a const", name, false);
                    let Type::Function(function) = &work.of else { continue };
                    if self.world.closing(&function.result).is_some() {
                        let of = self.world.a(&function.result);
                        self.report(line.span, format!("{} holds {of}, which must be closed, so only a with can name it", name.text));
                    }
                    Some(self.local(&name.text, name.span, function.result.clone(), LocalKind::Const))
                }
                _ => None,
            };
            lines.push((id, work));
        }
        Value::new(Kind::Together(lines), Type::Nothing, span)
    }

    /// One line, as a function that takes what it uses from around it.
    fn task(&mut self, line: &'a tree::Line, siblings: Vec<String>) -> Value {
        let waiting = (std::mem::take(&mut self.unsettled), std::mem::take(&mut self.asked));
        let outer = std::mem::take(&mut self.place);
        self.enter(PlaceKind::Value, "this line");
        (self.place.outer, self.place.task, self.place.siblings) = (Some(Box::new(outer)), true, siblings);
        let value = match &line.kind {
            tree::LineKind::Name { var: false, name, kind, value } => {
                let wanted = kind.as_ref().map(|kind| self.type_of(kind));
                let value = self.named_value(name, wanted.as_ref(), value);
                Value { of: wanted.unwrap_or_else(|| value.of.clone()), ..value }
            }
            tree::LineKind::Expr(expr) if is_call(expr) => {
                let value = self.expr(expr, None);
                let of = value.of.clone();
                self.unused_value(&mut Line { span: line.span, kind: LineKind::Value(value.clone()) }, &of);
                value
            }
            _ => {
                self.report(line.span, "each line of a together is a const, or a call that gives nothing");
                self.place.unsure = true;
                Value::wrong(line.span)
            }
        };
        self.line_done();
        let result = self.settled(&value.of);
        let mut place = std::mem::take(&mut self.place);
        let outer = place.outer.take();
        self.unused_names(&place);
        self.place = *outer.unwrap_or_default();
        self.place.calls.extend(&place.calls);
        self.place.meets.extend(&place.meets);
        self.place.unsure |= place.unsure;
        (self.unsettled, self.asked) = waiting;
        // An error leaves the block, and so the function, as if a try were before it.
        let cover = std::mem::replace(&mut self.place.cover, Cover::Try(false));
        self.can_fail(value.span, &place.given);
        self.place.cover = cover;
        let span = value.span;
        let of = Type::Function(FunctionType { params: vec![], result: result.clone(), fails: place.given }.into());
        let body = Body { lines: vec![Line { span, kind: LineKind::Value(value) }] };
        let closure = Closure { takes: place.takes, params: vec![], result, locals: place.locals, body };
        Value::new(Kind::Function(closure.into()), of, span)
    }

    /// Reports a name that another line of the same `together` makes.
    pub fn made_beside(&mut self, span: Span, name: &str) -> bool {
        let mut place = Some(&self.place);
        while let Some(here) = place {
            if here.siblings.iter().any(|sibling| sibling == name) {
                self.report(span, format!("{name} is made by another line of this together, so it may not be there yet. Put this line after the block"));
                return true;
            }
            place = here.outer.as_deref();
        }
        false
    }

    /// Takes a name of the place around this one, and gives what it is here.
    pub fn take(&mut self, id: LocalId, outer: &Place) -> LocalId {
        if let Some((_, inside)) = self.place.takes.iter().find(|(from, _)| *from == id) {
            return *inside;
        }
        self.place.locals.push(Local { lent: false, ..outer.locals[id].clone() });
        self.place.about.push(About { ..outer.about[id].clone() });
        let inside = self.place.locals.len() - 1;
        self.place.takes.push((id, inside));
        inside
    }

    /// Checks that a `Locked` says why, in words that can be listed.
    // @spec TOG-035
    pub fn locked_reason(&mut self, made: &Value) {
        let Kind::Call { args, .. } = &made.kind else { return };
        let Some(why) = args.last() else { return };
        match &why.kind {
            Kind::Text(parts) if parts.iter().all(|part| matches!(part, TextPart::Plain(_))) => {
                let words: String = parts.iter().map(|part| if let TextPart::Plain(text) = part { text.as_str() } else { "" }).collect();
                if words.trim().is_empty() {
                    self.report(made.span, "this Locked does not say why its data must be shared");
                }
                self.shares.push((made.span, words));
            }
            Kind::Wrong => {}
            _ => self.report(why.span, "a Locked says why in quotes, so that lidra intent can list it"),
        }
    }

    /// Checks that the function that changes a `Locked` can do nothing but compute.
    // @spec TOG-038
    pub fn only_computes(&mut self, change: &Value) {
        let Kind::Call { args, .. } = &change.kind else { return };
        let Some(by) = args.last() else { return };
        match &by.kind {
            Kind::Function(closure) => {
                for (_, inside) in &closure.takes {
                    let Local { name, of, .. } = &closure.locals[*inside];
                    let of = self.settled(of);
                    if self.world.broken(&of, Promise::Data).is_some() {
                        let what = self.world.a(&of);
                        self.report(by.span, format!("a change only computes, and this one uses {name}, {what}"));
                    }
                }
            }
            Kind::Named(..) | Kind::Wrong => {}
            _ => self.report(by.span, "write the function of a change here, or give one by its name, so that what it uses can be seen"),
        }
    }
}

fn is_call(tree: &tree::Expr) -> bool {
    match &tree.kind {
        ExprKind::Call { .. } => true,
        ExprKind::Try(inner) | ExprKind::Parens(inner) => is_call(inner),
        _ => false,
    }
}
