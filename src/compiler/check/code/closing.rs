//! What must be closed, such as an open file: only `with` opens and names it.

use crate::compiler::check::checker::Checker;
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

impl World<'_> {
    /// The function of Lidra's library that closes a value of this type, if it must be closed.
    pub fn closing(&self, of: &Type) -> Option<FunctionId> {
        let Type::Made(id, _) = of else { return None };
        let info = &self.types[*id];
        if info.file != 0 {
            return None;
        }
        match self.names[0].get(&format!("close_{}", info.name.to_lowercase())) {
            Some(Meaning::Function(id)) => Some(*id),
            _ => None,
        }
    }

    /// Something in `< >` of a type that must be closed.
    fn holds_open<'t>(&self, of: &'t Type) -> Option<&'t Type> {
        let Type::Made(_, inside) = of else { return None };
        inside.iter().find_map(|inner| if self.closing(inner).is_some() { Some(inner) } else { self.holds_open(inner) })
    }
}

impl<'a> Checker<'a> {
    // @spec FLOW-054, FLOW-056
    pub fn with(&mut self, span: Span, opens: &'a [(tree::Name, tree::Expr)], block: &'a tree::Block, wanted: Option<&Type>) -> Value {
        let visible = self.place.scope.len();
        let mut opened = Vec::new();
        for (name, tree) in opens {
            let value = self.named_value(name, None, tree);
            let of = self.settled(&value.of);
            if name.text != "_" {
                self.case_of("a with", name, false);
            }
            if let Some(close) = self.world.closing(&of) {
                let fails = self.world.functions[close].fails.clone();
                self.can_fail_as(name.span, &format!("closing {}", name.text), &fails);
            } else if of.is_value() {
                let given = self.world.a(&of);
                self.problems.push(Problem::new(tree.span, format!("with is for what must be closed, and this gives {given}")).note(format!("try: const {} = {}", name.text, self.written(tree.span))));
            }
            let id = self.local(&name.text, name.span, of, crate::compiler::check::checker::LocalKind::Const);
            opened.push((id, value));
        }
        if block.lines.is_empty() {
            self.report(span, "this with does nothing");
        }
        let (body, of) = self.body(block, wanted);
        self.place.scope.truncate(visible);
        Value::new(Kind::With { opens: opened, body }, of, span)
    }

    /// Reports every place that opens something, or keeps it, without a `with`.
    /// `result` says whether the value of the last line is what a function gives.
    // @spec FLOW-052, FLOW-053
    pub fn closed_well(&mut self, body: &mut Body, result: bool) {
        let count = body.lines.len();
        for (at, line) in body.lines.iter_mut().enumerate() {
            match &mut line.kind {
                LineKind::Set(name, value) => {
                    if self.world.closing(&value.of).is_some() {
                        let of = self.world.a(&value.of);
                        let name = name.map_or("_".to_string(), |_| self.written(line.span).split_whitespace().nth(1).unwrap_or("this").trim_end_matches(':').to_string());
                        self.report(line.span, format!("{name} holds {of}, which must be closed, so only a with can name it"));
                    } else {
                        self.opened_well(value, false);
                    }
                }
                LineKind::Change { path, value, .. } => {
                    path.iter_mut().for_each(|step| if let Step::Item(_, key) = step { self.opened_well(key, false) });
                    self.opened_well(value, false);
                }
                LineKind::For { over, body, .. } => {
                    self.opened_well(over, false);
                    self.closed_well(body, false);
                }
                LineKind::While { test, body } => {
                    self.opened_well(test, false);
                    self.closed_well(body, false);
                }
                LineKind::Value(value) => self.opened_well(value, result && at + 1 == count),
                LineKind::Check(value) => self.opened_well(value, false),
                LineKind::Swap(swaps) => swaps.iter_mut().for_each(|(_, value)| self.opened_well(value, false)),
                LineKind::Step(_) => {}
            }
        }
    }

    fn opened_well(&mut self, value: &mut Value, may: bool) {
        if let Some(inner) = self.world.holds_open(&value.of) {
            let (of, inner) = (self.world.a(&value.of), self.world.a(inner));
            self.report(value.span, format!("{of} would hold {inner}, which must be closed, and only a with can hold that"));
            return;
        }
        if !may && self.world.closing(&value.of).is_some() && matches!(value.kind, Kind::Call { .. } | Kind::CallValue { .. }) {
            let (what, of) = (self.written(value.span), self.world.a(&value.of));
            self.report(value.span, format!("{what} gives {of}, which must be closed, so only a with can open it"));
            return;
        }
        match &mut value.kind {
            Kind::Try(inner) => self.opened_well(inner, may),
            Kind::Return(Some(inner)) => self.opened_well(inner, true),
            Kind::If { test, then, other } => {
                self.opened_well(test, false);
                self.closed_well(then, may);
                other.iter_mut().for_each(|other| self.closed_well(other, may));
            }
            Kind::Match(found) => {
                self.opened_well(&mut found.on, false);
                for branch in &mut found.branches {
                    branch.test.iter_mut().for_each(|test| self.opened_well(test, false));
                    self.closed_well(&mut branch.body, may);
                }
            }
            Kind::With { opens, body } => {
                opens.iter_mut().for_each(|(_, value)| self.opened_well(value, true));
                self.closed_well(body, may);
            }
            Kind::Function(closure) => {
                let mut body = closure.body.clone();
                self.closed_well(&mut body, true);
            }
            kind => kind.each_mut(&mut |part| match part {
                Part::Value(value) => self.opened_well(value, false),
                Part::Body(body) => self.closed_well(body, false),
            }),
        }
    }
}
