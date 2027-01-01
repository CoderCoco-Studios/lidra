//! Checks tests: what each one claims.

use crate::compiler::check::checker::{home, promise, Checker, LocalKind, PlaceKind};
use crate::compiler::ast::layout::exit_codes;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, ExprKind, ItemKind, Name, Role};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

impl<'a> Checker<'a> {
    // @spec APP-040, STR-060, LANG-043
    pub fn all_tests(&mut self) {
        let trees = self.world.trees;
        for (file, tree) in trees.iter().enumerate().skip(1) {
            self.file = file;
            for item in &tree.items {
                let ItemKind::Test(test) = &item.kind else { continue };
                let before = self.problems.len();
                if let Some(why) = &test.skipped {
                    self.is_reason(why, "the skipped test");
                }
                let skipped = test.skipped.as_ref().map(|why| self.world.why(why));
                self.enter(PlaceKind::Test, "");
                let proves = test.proves.as_ref().and_then(|name| promise(trees, file, &name.text)).map(|(file, promise)| (file, promise.name.text.clone()));
                self.proves.clone_from(&proves);
                let claimed = self.claim(item.span, &test.claim);
                self.proves = None;
                let calls = self.place.calls.iter().copied().collect();
                let mut code = self.leave();
                if let Some((mut kind, params, body)) = claimed {
                    (code.params, code.body) = (params, body);
                    self.settle_code(&mut code);
                    self.settle_test(&mut kind);
                    let steps = steps(&test.claim);
                    let test = Test { span: item.span, file, proves, skipped, kind, code, calls, steps };
                    if let TestKind::Speed { .. } = test.kind {
                        // What it leans on is not what the next test leans on.
                        let next = self.tests.len();
                        self.stands.retain(|stand| stand.by.is_some() || stand.within != next);
                        self.library_swaps.retain(|swap| swap.by.is_some() || swap.within != next);
                        self.speeds.push(test);
                    } else {
                        self.tests.push(test);
                    }
                }
                let reasons = self.reasons(test.proves.as_slice());
                self.because(before, &reasons);
            }
        }
    }

    fn claim(&mut self, span: Span, claim: &'a tree::Claim) -> Option<(TestKind, Vec<LocalId>, Body)> {
        match claim {
            tree::Claim::Holds(expr) => Some((TestKind::Holds, vec![], self.holds(expr))),
            tree::Claim::Fails { call, error } => self.failing(call, error),
            // @spec ACCESS-016
            tree::Claim::Exits { call, code } => {
                let value = self.expr(call, None);
                self.line_done();
                if !self.can_end_with(code) {
                    let what = self.written(call.span);
                    self.report(code.span, format!("{what} cannot end the program with {}", exit_codes(code)));
                }
                if code.first != code.last {
                    self.report(code.span, "a test expects one exit code");
                }
                let body = Body { lines: vec![Line { span: call.span, kind: LineKind::Value(value) }] };
                Some((TestKind::Exits { code: code.first }, vec![], body))
            }
            tree::Claim::After { actions, span, holds } => self.after(actions, *span, holds),
            tree::Claim::Typing { lines, answers } => {
                let count = |tree: &tree::Expr| if let ExprKind::List(items) = &tree.kind { Some(items.len()) } else { None };
                if let (Some(typed), Some(shown)) = (count(lines), count(answers)) {
                    if typed != shown {
                        let typed = if typed == 1 { "1 line".to_string() } else { format!("{typed} lines") };
                        self.report(span, format!("typing has {typed}, but shows has {shown}"));
                    }
                }
                let text = Type::Text;
                let [lines, answers] = self.both(span, "typing", (lines, text), answers);
                Some((TestKind::Typing { lines, answers }, vec![], Body::default()))
            }
            tree::Claim::Doing { steps, lines } => {
                let step = if let Some(Meaning::Type(id)) = self.world.names[0].get("Step") { Type::Made(*id, vec![]) } else { Type::Wrong };
                let [steps, lines] = self.both(span, "doing", (steps, step), lines);
                Some((TestKind::Doing { steps, lines }, vec![], Body::default()))
            }
            // @spec AGENT-034
            tree::Claim::Asking { calls, answers } => {
                if let ExprKind::List(shown) = &answers.kind {
                    if shown.len() != calls.len() {
                        let count = if calls.len() == 1 { "1 call".to_string() } else { format!("{} calls", calls.len()) };
                        self.report(span, format!("asking has {count}, but shows has {}", shown.len()));
                    }
                }
                self.needs_main(span, "asking");
                let texts = self.world.list(Type::Text);
                let as_text = |of: String, span: Span| Value::new(Kind::Text(vec![TextPart::Plain(of)]), Type::Text, span);
                let written = calls.iter().map(|call| as_text(self.written(call.span), call.span)).collect();
                let lines: Vec<Value> = calls.iter().map(|call| self.asked(call)).collect();
                self.line_done();
                let answers = self.texts("asking", answers, &texts);
                let [calls, written] = [lines, written].map(|items| Value::new(Kind::List(items), texts.clone(), span));
                Some((TestKind::Asking { calls, written, answers }, vec![], Body::default()))
            }
            // @spec TESTLIB-020
            tree::Claim::Speed { words, body } => {
                let Some(words) = words.plain() else {
                    self.report(words.span, "what is timed is said in plain words, without { }");
                    return None;
                };
                let (body, gives) = self.body(body, None);
                Some((TestKind::Speed { words, gives }, vec![], body))
            }
            tree::Claim::Block(block) => Some((TestKind::Holds, vec![], self.test_block(span, block))),
            tree::Claim::ForAny { names, body } => {
                let names: Vec<_> = names.iter().map(|any| self.any(any)).collect();
                let params = names.iter().map(|(id, _)| *id).collect();
                let body = self.test_block(span, body);
                Some((TestKind::ForAny(names), params, body))
            }
        }
    }

    fn holds(&mut self, expr: &'a tree::Expr) -> Body {
        let value = self.expr(expr, Some(&Type::Bool));
        self.line_done();
        if !self.unify(&value.of, &Type::Bool) {
            let given = self.a(&value.of);
            self.report(expr.span, format!("a test needs something that holds or not, but this gives {given}"));
        }
        Body { lines: vec![Line { span: expr.span, kind: LineKind::Value(value) }] }
    }

    // @spec STR-061
    fn failing(&mut self, call: &'a tree::Expr, error: &'a tree::Expr) -> Option<(TestKind, Vec<LocalId>, Body)> {
        let value = self.expr(call, None);
        self.line_done();
        let sure = !self.place.unsure && self.settled(&value.of) != Type::Wrong;
        let given = self.place.given.clone();
        let (name, args) = error_name(self.world.files, error);
        let id = self.error_named(&name)?;
        if sure && !given.contains(&Fail::Known(id)) {
            let what = self.written(call.span);
            self.report(error.span, format!("{what} cannot fail with {}", name.text));
        }
        let fields = args.map(|args| {
            let params = self.error_params(id);
            let fields = self.values(error.span, &name.text, &params, args, None);
            self.line_done();
            fields
        });
        let body = Body { lines: vec![Line { span: call.span, kind: LineKind::Value(value) }] };
        Some((TestKind::Fails { error: id, fields }, vec![], body))
    }

    // @spec APP-040, APP-044
    fn after(&mut self, actions: &'a [tree::Expr], written: Span, holds: &'a tree::Expr) -> Option<(TestKind, Vec<LocalId>, Body)> {
        let Some(app) = self.world.app.filter(|app| app.file == home(self.world.trees, self.file)) else {
            self.report(written, "after needs an app, and this file has a module");
            return None;
        };
        let action = Type::Made(app.action, vec![]);
        let mut given = Vec::new();
        for tree in actions {
            let value = self.expr(tree, Some(&action));
            self.line_done();
            if !self.unify(&value.of, &action) {
                let given = self.a(&value.of);
                self.report(tree.span, format!("after needs actions, but this gives {given}"));
            }
            given.push(value);
        }
        let now = self.hidden_state(app.state);
        let body = self.holds(holds);
        Some((TestKind::After { actions: given, written }, vec![now], body))
    }

    /// What is done to a program, and the texts it answers with.
    // @spec APP-043, STR-063, VIEW-071, VIEW-076
    fn both(&mut self, span: Span, word: &str, given: (&'a tree::Expr, Type), answers: &'a tree::Expr) -> [Value; 2] {
        self.needs_main(span, word);
        [given, (answers, Type::Text)].map(|(tree, of)| {
            let wanted = self.world.list(of);
            self.texts(word, tree, &wanted)
        })
    }

    /// A list that a test does or looks for.
    fn texts(&mut self, word: &str, tree: &'a tree::Expr, wanted: &Type) -> Value {
        let value = self.expr(tree, Some(wanted));
        self.line_done();
        self.fit(value, wanted).unwrap_or_else(|value| {
            let (wanted, given) = (self.a(wanted), self.a(&value.of));
            self.report(tree.span, format!("{word} and shows need {wanted} here, but this gives {given}"));
            value
        })
    }

    fn needs_main(&mut self, span: Span, word: &str) {
        if !self.world.functions.iter().any(|function| function.name == "main" && function.file == home(self.world.trees, self.file) && function.tree.role == Role::Function) {
            self.report(span, format!("{word} needs a main to run"));
        } else if word == "doing" && !self.asks_for(self.world.known.screen) {
            self.report(span, "doing needs a main that asks for a Screen");
        } else if word == "asking" && !self.asks_for(self.world.known.agents) {
            self.report(span, "asking needs a main that asks for Agents");
        }
    }

    /// Whether the program's `main` is given this access.
    // @spec VIEW-076
    fn asks_for(&self, access: TypeId) -> bool {
        self.world.main().is_some_and(|main| main.params.iter().any(|param| param.of == Type::Made(access, vec![])))
    }

    // @spec STR-064, STR-066
    fn any(&mut self, any: &'a tree::Any) -> (LocalId, Option<Value>) {
        let kind = any.kind.as_ref().map(|kind| self.type_of(kind));
        let from = any.from.as_ref().map(|from| self.expr(from, None));
        self.line_done();
        let picked = from.as_ref().map(|from| match self.settled(&from.of) {
            Type::Range(num) => Type::Num(num),
            Type::Wrong | Type::Never => Type::Wrong,
            of => match self.world.inside(&of, self.world.known.list) {
                Some([inner]) => inner.clone(),
                _ => {
                    let given = self.world.a(&of);
                    self.report(from.span, format!("for any picks from a range or a list, but this gives {given}"));
                    Type::Wrong
                }
            },
        });
        let of = kind.or(picked).unwrap_or(Type::Wrong);
        if from.is_none() {
            if let Some(why) = self.world.broken(&of, Promise::Data) {
                self.report(any.name.span, format!("for any makes only data, and {why}"));
            }
        }
        (self.local(&any.name.text, any.name.span, of, LocalKind::Param), from)
    }

    /// The lines of a test, which holds if every check in it does.
    // @spec STR-061, STR-062, TEST-010, TEST-011
    fn test_block(&mut self, span: Span, block: &'a tree::Block) -> Body {
        let (mut body, of) = self.body(block, None);
        let given = self.settled(&of);
        let checked = body.lines.last_mut().is_some_and(|last| self.checks(last, &given));
        if !checked && !matches!(given, Type::Nothing | Type::Never) {
            let unknown = matches!(given, Type::Wrong | Type::Open(_));
            if !unknown {
                let given = self.a(&given);
                let span = body.lines.last().map_or(block.span, |last| last.span);
                self.report(span, format!("the last line of a test holds or not, but this gives {given}"));
            }
        } else if self.place.checks == 0 {
            self.report(span, "nothing in this test holds or not, so it proves nothing");
        }
        body.lines.push(Line { span: block.span, kind: LineKind::Value(Value::new(Kind::Bool(true), Type::Bool, block.span)) });
        body
    }
}

/// What the steps of a test say, in order.
fn steps(claim: &tree::Claim) -> Vec<String> {
    let (tree::Claim::Block(block) | tree::Claim::ForAny { body: block, .. }) = claim else { return vec![] };
    let words = block.lines.iter().filter_map(|line| if let tree::LineKind::Step { words, .. } = &line.kind { words.plain() } else { None });
    words.collect()
}

/// The name of an error in code, and the values after it if there are any.
pub fn error_name<'a>(files: &crate::compiler::ast::source::Files, tree: &'a tree::Expr) -> (Name, Option<&'a [tree::Arg]>) {
    let named = |tree: &tree::Expr| {
        // A library's functions are not written anywhere, so their names are not either.
        let text = if let ExprKind::Name(name) = &tree.kind { name.clone() } else { files.written(tree.span) };
        Name { text, span: tree.span }
    };
    match &tree.kind {
        ExprKind::Call { on, args } => (named(on), Some(args)),
        _ => (named(tree), None),
    }
}
