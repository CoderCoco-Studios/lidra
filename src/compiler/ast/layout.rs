//! Writes a file in Lidra's one layout.

use crate::compiler::ast::lex::{lex, Kind};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::*;
use std::rc::Rc;

const WIDE: usize = 80;

/// A piece of the file that may stand on one line or on several.
#[derive(Clone)]
struct Doc {
    kind: DocKind,
    /// Whether it takes more than one line however wide the file is.
    many: bool,
    /// Whether it holds a block.
    blocks: bool,
}

#[derive(Clone)]
enum DocKind {
    Text(String),
    /// A place for a line break, and what stands there without one.
    Line(&'static str),
    /// A line break, after a blank line if `true`.
    Break(bool),
    /// Something only where the lines around it are split.
    Split(&'static str),
    In(Rc<Doc>),
    All(Rc<[Doc]>),
    /// All of its lines are split, or none.
    Group(Rc<Doc>),
    /// The first if its first line fits, and the second otherwise.
    Either(Rc<Doc>, Rc<Doc>),
}

fn text(text: impl Into<String>) -> Doc {
    Doc { kind: DocKind::Text(text.into()), many: false, blocks: false }
}

fn line(flat: &'static str) -> Doc {
    Doc { kind: DocKind::Line(flat), many: false, blocks: false }
}

fn new_line(blank: bool) -> Doc {
    Doc { kind: DocKind::Break(blank), many: true, blocks: false }
}

fn split(only: &'static str) -> Doc {
    Doc { kind: DocKind::Split(only), many: false, blocks: false }
}

fn further_in(doc: Doc) -> Doc {
    Doc { many: doc.many, blocks: doc.blocks, kind: DocKind::In(Rc::new(doc)) }
}

fn all(docs: Vec<Doc>) -> Doc {
    Doc { many: docs.iter().any(|doc| doc.many), blocks: docs.iter().any(|doc| doc.blocks), kind: DocKind::All(docs.into()) }
}

fn group(doc: Doc) -> Doc {
    Doc { many: doc.many, blocks: doc.blocks, kind: DocKind::Group(Rc::new(doc)) }
}

/// Puts something between each two.
fn between(docs: Vec<Doc>, sign: Doc) -> Doc {
    let mut parts = Vec::new();
    for doc in docs {
        if !parts.is_empty() {
            parts.push(sign.clone());
        }
        parts.push(doc);
    }
    all(parts)
}

/// Writes pieces to a file, splitting those that do not fit.
struct Writer {
    out: String,
    /// How many letters the line being written has.
    wide: usize,
}

type Piece<'a> = (usize, bool, &'a Doc);

impl Writer {
    fn write(&mut self, doc: &Doc) {
        let mut left: Vec<Piece> = vec![(0, true, doc)];
        while let Some((inside, split, doc)) = left.pop() {
            match &doc.kind {
                DocKind::Text(text) => self.add(inside, text),
                DocKind::Line(_) if split => self.next_line(false),
                DocKind::Line(flat) => self.add(inside, flat),
                DocKind::Break(blank) => self.next_line(*blank),
                DocKind::Split(only) if split => self.add(inside, only),
                DocKind::Split(_) => {}
                DocKind::In(doc) => left.push((if split { inside + 2 } else { inside }, split, doc)),
                DocKind::All(docs) => left.extend(docs.iter().rev().map(|doc| (inside, split, doc))),
                DocKind::Group(inner) => {
                    let split = inner.many || !self.fits(&left, (inside, false, inner));
                    left.push((inside, split, inner));
                }
                DocKind::Either(first, second) => {
                    let fits = self.fits(&left, (inside, true, first));
                    left.push((inside, true, if fits { first } else { second }));
                }
            }
        }
    }

    fn add(&mut self, inside: usize, text: &str) {
        if text.is_empty() {
            return;
        }
        if self.out.is_empty() || self.out.ends_with('\n') {
            self.out.extend(std::iter::repeat_n(' ', inside));
            self.wide = inside;
        }
        self.out += text;
        self.wide += text.chars().count();
    }

    fn next_line(&mut self, blank: bool) {
        self.out += if blank { "\n\n" } else { "\n" };
        self.wide = 0;
    }

    /// Whether the line stays short enough up to the next place it may end.
    fn fits(&self, after: &[Piece], doc: Piece) -> bool {
        let mut wide = self.wide;
        if self.out.is_empty() || self.out.ends_with('\n') {
            wide = doc.0;
        }
        let mut after = after.iter().rev();
        let mut left = vec![doc];
        loop {
            let Some((inside, split, doc)) = left.pop().or_else(|| after.next().copied()) else { return true };
            match &doc.kind {
                DocKind::Text(text) => wide += text.chars().count(),
                DocKind::Line(_) if split => return true,
                DocKind::Line(flat) => wide += flat.len(),
                DocKind::Break(_) => return true,
                DocKind::Split(only) if split => wide += only.len(),
                DocKind::Split(_) => {}
                DocKind::In(doc) => left.push((inside, split, doc)),
                DocKind::All(docs) => left.extend(docs.iter().rev().map(|doc| (inside, split, doc))),
                DocKind::Group(inner) => left.push((inside, split || inner.many, inner)),
                DocKind::Either(first, _) => left.push((inside, split, first)),
            }
            if wide > WIDE {
                return false;
            }
        }
    }
}

/// The file's text in Lidra's layout.
// @spec LANG-061, LANG-062, LANG-063, LANG-065, LANG-066, LANG-067
pub fn layout(code: &str, file: &File) -> String {
    let layout = Layout { code, reasons: &file.reasons };
    let mut writer = Writer { out: String::new(), wide: 0 };
    writer.write(&layout.file(file));
    writer.out.push('\n');
    writer.out
}

/// A type as declared, in Lidra's layout.
pub fn type_shown(code: &str, def: &TypeDef) -> String {
    shown(&Layout { code, reasons: &[] }.type_def(def))
}

/// What a function's declaration says to those who call it.
pub fn heading(code: &str, function: &Function) -> String {
    let layout = Layout { code, reasons: &[] };
    let mut parts = vec![layout.first_line(function, "fn ")];
    if !function.fails.is_empty() {
        parts.extend([text(" fails "), layout.names(&function.fails)]);
    }
    if !function.exits.is_empty() {
        parts.extend([text(" "), layout.exits(function)]);
    }
    shown(&all(parts))
}

/// An exit code, or a range of them, as code writes it.
pub fn exit_codes(codes: &Exits) -> String {
    if codes.first == codes.last {
        codes.first.to_string()
    } else {
        format!("{} to {}", codes.first, codes.last)
    }
}

fn shown(doc: &Doc) -> String {
    let mut writer = Writer { out: String::new(), wide: 0 };
    writer.write(&group(doc.clone()));
    writer.out
}

/// How many lines differ between two texts.
// @spec LANG-060
pub fn changed(before: &str, after: &str) -> usize {
    let (before, after): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
    let same = before.iter().zip(&after).take_while(|(a, b)| a == b).count();
    let (before, after) = (&before[same..], &after[same..]);
    let same = before.iter().rev().zip(after.iter().rev()).take_while(|(a, b)| a == b).count();
    let (before, after) = (&before[..before.len() - same], &after[..after.len() - same]);
    // The most lines that both have in the same order.
    let mut row = vec![0; after.len() + 1];
    for a in before {
        let mut corner = 0;
        for (at, b) in after.iter().enumerate() {
            let above = row[at + 1];
            row[at + 1] = if a == b { corner + 1 } else { above.max(row[at]) };
            corner = above;
        }
    }
    let kept = row[after.len()];
    (before.len().max(after.len()) - kept).max(1)
}

struct Layout<'a> {
    code: &'a str,
    reasons: &'a [Reasons],
}

impl Layout<'_> {
    fn written(&self, span: Span) -> &str {
        &self.code[span.start as usize..span.end as usize]
    }

    fn name(&self, name: &Name) -> Doc {
        text(&name.text)
    }

    /// Names and signs that are never split, with one space where one belongs.
    fn tight(&self, span: Span) -> Doc {
        let tokens = lex(self.code, span.file as usize, span.start as usize, span.end as usize).unwrap_or_default();
        let mut out = String::new();
        let mut last = "(".to_string();
        for (at, token) in tokens.iter().enumerate().filter(|(_, token)| token.kind != Kind::End) {
            let here = self.written(token.span);
            let next = tokens.get(at + 1).map_or("", |next| self.written(next.span));
            if here == "," && matches!(next, ")" | "]") {
                continue;
            }
            let joined = matches!(last.as_str(), "(" | "[" | "<" | "." | ".." | "-") || matches!(here, ")" | "]" | ">" | "," | ":" | "." | "<") || here == "(" && last != "," && last != "|";
            if !joined {
                out.push(' ');
            }
            out += here;
            last = here.to_string();
        }
        text(out)
    }

    /// A text as written. One of many lines moves with the code around it.
    fn words(&self, span: Span) -> Doc {
        let written = self.written(span);
        if !written.starts_with("\"\"\"") {
            return text(written);
        }
        let lines: Vec<&str> = written.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)).collect();
        let body = &lines[1..lines.len() - 1];
        let spaces = |line: &str| line.len() - line.trim_start_matches(' ').len();
        let shared = body.iter().filter(|line| !line.trim().is_empty()).map(|line| spaces(line)).min().unwrap_or(0);
        let mut docs = vec![text("\"\"\""), new_line(false)];
        for line in body {
            docs.push(text(&line[shared.min(spaces(line))..]));
            docs.push(new_line(false));
        }
        docs.push(text("\"\"\""));
        all(docs)
    }

    // ---- Files ----

    fn file(&self, file: &File) -> Doc {
        let mut parts = Vec::new();
        for goal in &file.goals {
            let mut lines = vec![text("goal "), self.name(&goal.name)];
            if let Some(above) = &goal.above {
                lines.extend([text(" in "), self.name(above)]);
            }
            lines.extend([text(" "), self.words(goal.why.span)]);
            for promise in &goal.promises {
                lines.push(further_in(all(vec![new_line(false), self.promise(promise)])));
            }
            parts.push(all(lines));
        }
        if let Some(name) = &file.tests_of {
            parts.push(all(vec![text("tests for "), self.name(name)]));
        }
        if let Some(module) = &file.module {
            let mut lines = vec![text(if module.app { "app " } else { "module " }), self.name(&module.name), text(" for "), self.name(&module.goal)];
            for (at, layer) in module.layers.iter().enumerate() {
                lines.extend([text(if at == 0 { " on " } else { ", " }), self.name(layer)]);
            }
            lines.extend(module.states.iter().map(|state| further_in(all(vec![new_line(false), self.state(state)]))));
            parts.push(all(lines));
        }
        if !file.imports.is_empty() {
            parts.push(between(file.imports.iter().map(|import| self.import(import)).collect(), new_line(false)));
        }
        let mut whole = vec![between(parts, new_line(true))];
        let mut last: Option<Doc> = None;
        for item in &file.items {
            let doc = self.item(item);
            let test = matches!(item.kind, ItemKind::Test(_));
            let blank = last.as_ref().is_none_or(|last| item.apart || !test && (many_lines(last) || many_lines(&doc)));
            whole.push(new_line(blank));
            whole.push(doc.clone());
            last = Some(doc);
        }
        all(whole)
    }

    fn state(&self, state: &State) -> Doc {
        all(vec![text("state "), self.name(&state.name), text(": "), self.tight(state.kind.span), text(" = "), self.expr(&state.start, false), self.below(&state.name)])
    }

    fn import(&self, import: &Import) -> Doc {
        let names = import.names.iter().map(|(name, other)| match other {
            Some(other) => text(format!("{} as {}", name.text, other.text)),
            None => self.name(name),
        });
        let names = further_in(between(names.collect(), all(vec![text(","), line(" ")])));
        let from = match &import.from {
            From::Module(name) => self.name(name),
            From::Tests(name) => all(vec![text("tests "), self.name(name)]),
            From::Packed(words) => all(vec![text("file "), self.words(words.span)]),
            From::Library { language, goal, says, .. } | From::Package { language, goal, says, .. } => {
                let first = text(self.written(language.to(goal.span)).split_whitespace().collect::<Vec<_>>().join(" "));
                let mut says: Vec<&Says> = says.iter().collect();
                // @spec IMP-009
                says.sort_by_key(|says| says.kind.place());
                all(std::iter::once(first).chain(says.into_iter().map(|says| further_in(all(vec![new_line(false), self.words(says.span)])))).collect())
            }
        };
        all(vec![group(all(vec![text("import "), names, text(" from ")])), from])
    }

    fn item(&self, item: &Item) -> Doc {
        let doc = match &item.kind {
            ItemKind::Function(function) => self.function(function),
            ItemKind::Type(def) => self.type_def(def),
            ItemKind::Error(error) => {
                let mut fields = if error.fields.is_empty() { text("") } else { self.params(&error.fields) };
                // Splitting them would not make long words shorter.
                if let Some(short) = flat(&fields).filter(|fields| fields.chars().count() + error.name.text.len() < WIDE / 2) {
                    fields = text(short);
                }
                all(vec![text("error "), self.name(&error.name), fields, text(" "), self.words(error.words.span)])
            }
            ItemKind::Const(Const { name, kind, value }) => self.named("const ", name, kind, value),
            ItemKind::Test(test) => self.test(test),
            ItemKind::Mock(mock) => self.mock(mock),
        };
        if item.export.is_some() { all(vec![text("export "), doc]) } else { doc }
    }

    // @spec TEST-031
    fn mock(&self, mock: &Mock) -> Doc {
        let of = match &mock.of {
            Mocks::Service { at, like } => {
                let like = like.as_ref().map_or(text(""), |like| all(vec![text(" like "), self.words(like.span)]));
                all(vec![text(" at "), self.words(at.span), like])
            }
            Mocks::Library { span, .. } => all(vec![text(" for "), self.words(*span)]),
        };
        let states = mock.states.iter().map(|state| (false, self.state(state)));
        let actions = mock.actions.iter().map(|action| {
            let owner = action.owner.as_ref().map_or(String::new(), |owner| format!("{}.", owner.text));
            (false, self.function_as(&action.function, &format!("action {owner}")))
        });
        let mut parts = vec![text("mock "), self.name(&mock.name), of, text(" {")];
        let mut last = false;
        for (at, (_, doc)) in states.chain(actions).enumerate() {
            let many = at >= mock.states.len();
            parts.push(further_in(all(vec![new_line(at > 0 && many && (last || many_lines(&doc) || at == mock.states.len())), doc.clone()])));
            last = many && many_lines(&doc);
        }
        parts.extend([new_line(false), text("}")]);
        all(parts)
    }

    fn named(&self, word: &'static str, name: &Name, kind: &Option<TypeRef>, value: &Expr) -> Doc {
        let kind = kind.as_ref().map_or(text(""), |kind| all(vec![text(": "), self.tight(kind.span)]));
        all(vec![text(word), self.name(name), kind, text(" = "), self.expr(value, false), self.below(name)])
    }

    /// The reasons that stand on what has this name, each as a line.
    // @spec STR-080, STR-081
    fn reasons_on(&self, name: &Name) -> Vec<Doc> {
        let Some(on) = self.reasons.iter().find(|on| on.name.span == name.span) else { return vec![] };
        let goal = on.goal.iter().map(|goal| all(vec![text("goal "), self.words(goal.span)]));
        goal.chain(on.promises.iter().map(|promise| self.promise(promise))).collect()
    }

    fn below(&self, name: &Name) -> Doc {
        all(self.reasons_on(name).into_iter().map(|reason| further_in(all(vec![new_line(false), reason]))).collect())
    }

    fn promise(&self, promise: &Promise) -> Doc {
        all(vec![text(promise.kind), text(" "), self.name(&promise.name), text(" "), self.words(promise.why.span)])
    }

    /// The names after `keeps`, without those that stand on it.
    fn kept(&self, name: &Name, keeps: &[Name]) -> Vec<Name> {
        let own = self.reasons.iter().find(|on| on.name.span == name.span).map_or(&[][..], |on| &on.promises);
        keeps.iter().filter(|kept| !own.iter().any(|own| own.name.span == kept.span)).cloned().collect()
    }

    // ---- Functions and types ----

    fn function(&self, function: &Function) -> Doc {
        if let Some(brought) = &function.brought {
            let first = all(vec![text("import view "), self.name(&function.name), self.params(&function.params), text(" from file "), self.words(brought.file.span), text(" for "), self.name(&brought.goal)]);
            let device = |device: &Device| further_in(all(vec![new_line(false), text("device "), self.words(device.name.span), text(" "), self.words(device.why.span)]));
            return all(std::iter::once(first).chain(brought.devices.iter().map(device)).collect());
        }
        self.function_as(
            function,
            match function.role {
                Role::Function if function.test => "test fn ",
                Role::Function => "fn ",
                Role::Action => "action ",
                Role::View => "view ",
            },
        )
    }

    fn first_line(&self, function: &Function, word: &str) -> Doc {
        let result = function.result.as_ref().map_or(text(""), |result| all(vec![text(" -> "), self.tight(result.span)]));
        let recursive = text(if function.recursive.is_some() { "recursive " } else { "" });
        all(vec![recursive, text(word), self.name(&function.name), self.generics(&function.generics), self.params(&function.params), result])
    }

    fn function_as(&self, function: &Function, word: &str) -> Doc {
        let first = self.first_line(function, word);
        let mut clauses = self.reasons_on(&function.name);
        let kept = self.kept(&function.name, &function.keeps);
        if !kept.is_empty() {
            clauses.push(all(vec![text("keeps "), self.names(&kept)]));
        }
        if let Some(ends) = &function.ends {
            clauses.push(all(vec![text("ends "), self.words(ends.span)]));
        }
        if let Some(untested) = &function.untested {
            clauses.push(all(vec![text("untested "), self.words(untested.span)]));
        }
        let lines = function.states.iter().map(|state| (false, self.state(state)));
        let lines = lines.chain(function.actions.iter().map(|action| (false, self.function(action))));
        let block = self.block_of(lines.collect(), &function.body, false);
        let whole = |fails_above: bool| {
            let mut parts = vec![first.clone()];
            let mut below = clauses.clone();
            let fails = (!function.fails.is_empty()).then(|| all(vec![text("fails "), self.names(&function.fails)]));
            let exits = (!function.exits.is_empty()).then(|| self.exits(function));
            let ways = fails.into_iter().chain(exits);
            if fails_above {
                parts.extend(ways.flat_map(|way| [text(" "), way]));
            } else {
                below.splice(0..0, ways);
            }
            if below.is_empty() {
                return all([parts, vec![text(" "), group(block.clone())]].concat());
            }
            parts.extend(below.into_iter().map(|clause| further_in(all(vec![new_line(false), clause]))));
            // The block is open, since its brace has a line of its own.
            let open = self.block_of(function.states.iter().map(|state| (false, self.state(state))).chain(function.actions.iter().map(|action| (false, self.function(action)))).collect(), &function.body, true);
            all([parts, vec![new_line(false), group(open)]].concat())
        };
        if function.fails.is_empty() && function.exits.is_empty() {
            return whole(true);
        }
        // Splitting the parameters does not make room for `fails` and `exits`.
        let mut ways = Vec::new();
        if !function.fails.is_empty() {
            ways.extend([text(" fails "), self.names(&function.fails)]);
        }
        if !function.exits.is_empty() {
            ways.extend([text(" "), self.exits(function)]);
        }
        let fails = all(vec![all(ways), text(if clauses.is_empty() { " {" } else { "" })]);
        if flat_wide(&all(vec![first.clone(), fails])).is_some_and(|wide| wide <= WIDE) { whole(true) } else { whole(false) }
    }

    // @spec ACCESS-008
    fn exits(&self, function: &Function) -> Doc {
        let codes: Vec<String> = function.exits.iter().map(exit_codes).collect();
        text(format!("exits {}", codes.join(", ")))
    }

    fn names(&self, names: &[Name]) -> Doc {
        text(names.iter().map(|name| name.text.as_str()).collect::<Vec<_>>().join(", "))
    }

    fn generics(&self, generics: &[Generic]) -> Doc {
        if generics.is_empty() {
            return text("");
        }
        let names = generics.iter().map(|generic| match &generic.promises[..] {
            [] => generic.name.text.clone(),
            promises => format!("{}: {}", generic.name.text, promises.iter().map(|promise| promise.text.as_str()).collect::<Vec<_>>().join(" + ")),
        });
        text(format!("<{}>", names.collect::<Vec<_>>().join(", ")))
    }

    fn params(&self, params: &[Param]) -> Doc {
        self.listed("(", params.iter().map(|param| self.param(param)).collect(), ")", false)
    }

    fn param(&self, param: &Param) -> Doc {
        let mut parts = vec![text(if param.shared { "shared " } else { "" }), self.name(&param.name)];
        if let Some(kind) = &param.kind {
            parts.extend([text(": "), self.tight(kind.span)]);
        }
        if let Some(start) = &param.start {
            parts.extend([text(" = "), self.expr(start, true)]);
        }
        all(parts)
    }

    fn type_def(&self, def: &TypeDef) -> Doc {
        let mut parts = vec![text("type "), self.name(&def.name), self.generics(&def.generics)];
        let kept = self.kept(&def.name, &def.keeps);
        let has_reasons = self.reasons.iter().any(|on| on.name.span == def.name.span);
        let is_named = matches!(def.kind, TypeDefKind::Named { .. });
        if !is_named {
            parts.push(self.below(&def.name));
        }
        // What follows the reasons starts a line.
        let has_reasons = has_reasons && !is_named;
        let before = if has_reasons { new_line(false) } else { text(" ") };
        if !kept.is_empty() {
            let kept = all(vec![text("keeps "), self.names(&kept)]);
            parts.push(if has_reasons { further_in(all(vec![new_line(false), kept])) } else { all(vec![text(" "), kept]) });
        }
        let rules = def.rules.iter().map(|rule| {
            let block = group(self.block(&rule.body));
            all(vec![new_line(false), text("rule "), self.name(&rule.name), text(" "), self.words(rule.why.span), text(" "), block])
        });
        let rules: Vec<Doc> = rules.collect();
        match &def.kind {
            TypeDefKind::Record(fields) if fields.is_empty() && rules.is_empty() && def.includes.is_empty() => parts.extend([before, text("{}")]),
            TypeDefKind::Record(fields) => {
                parts.extend([before, text("{")]);
                let includes = |at: usize| def.includes.iter().filter(move |(before, _)| *before == at).map(|(_, name)| all(vec![new_line(false), text("include "), self.name(name)]));
                let mut lines: Vec<Doc> = Vec::new();
                for (at, field) in fields.iter().enumerate() {
                    lines.extend(includes(at));
                    lines.push(all(vec![new_line(false), self.param(field)]));
                }
                lines.extend(includes(fields.len()));
                parts.push(further_in(all(lines.into_iter().chain(rules).collect())));
                parts.extend([new_line(false), text("}")]);
            }
            TypeDefKind::Cases(cases) => {
                let cases = cases.iter().map(|case| {
                    let fields = if case.fields.is_empty() { text("") } else { self.params(&case.fields) };
                    all(vec![self.name(&case.name), fields])
                });
                let cases = between(cases.collect(), all(vec![line(" "), text("| ")]));
                parts.push(before);
                parts.push(group(all(vec![text("="), further_in(all(vec![line(" "), split("| "), cases]))])));
            }
            TypeDefKind::Named { base, why } => {
                parts.extend([text(": "), self.tight(base.span)]);
                if let Some(why) = why {
                    parts.extend([text(" "), self.words(why.span)]);
                }
                parts.push(self.below(&def.name));
                parts.push(further_in(all(rules)));
            }
            TypeDefKind::Native => parts.push(text(" native")),
        }
        all(parts)
    }

    // ---- Tests ----

    fn test(&self, test: &Test) -> Doc {
        if let Claim::Speed { words, body } = &test.claim {
            return all(vec![text("speed "), self.words(words.span), text(" "), group(self.block(body))]);
        }
        let mut parts = vec![text("test")];
        if let Some(rule) = &test.proves {
            parts.push(text(format!(" {}{}", rule.text, if matches!(test.claim, Claim::Block(_)) || test.skipped.is_some() { "" } else { ":" })));
        }
        if let Some(why) = &test.skipped {
            parts.extend([text(" skipped "), self.words(why.span), text(if matches!(test.claim, Claim::Block(_)) { "" } else { ":" })]);
        }
        parts.push(text(" "));
        match &test.claim {
            Claim::Holds(value) => parts.push(self.expr(value, false)),
            Claim::Fails { call, error } => parts.extend([self.expr(call, false), text(" fails "), self.expr(error, false)]),
            Claim::Exits { call, code } => parts.extend([self.expr(call, false), text(format!(" exits {}", exit_codes(code)))]),
            Claim::After { actions, holds, .. } => {
                let actions = self.listed("[", actions.iter().map(|action| self.expr(action, true)).collect(), "]", false);
                parts.extend([text("after "), actions, text(" "), self.expr(holds, false)]);
            }
            Claim::Typing { lines, answers } => parts.extend([text("typing "), self.expr(lines, false), text(" shows "), self.expr(answers, false)]),
            Claim::Asking { calls, answers } => {
                let calls: Vec<Doc> = calls.iter().map(|call| self.expr(call, false)).collect();
                parts.extend([text("asking "), self.listed("[", calls, "]", false), text(" shows "), self.expr(answers, false)]);
            }
            Claim::Doing { steps, lines } => parts.extend([text("doing "), self.expr(steps, false), text(" shows "), self.expr(lines, false)]),
            Claim::Speed { .. } => {}
            Claim::Block(block) => parts.push(group(self.block(block))),
            Claim::ForAny { names, body } => {
                let names = names.iter().map(|any| {
                    let kind = any.kind.as_ref().map_or(text(""), |kind| all(vec![text(": "), self.tight(kind.span)]));
                    let from = any.from.as_ref().map_or(text(""), |from| all(vec![text(" in "), self.expr(from, false)]));
                    all(vec![self.name(&any.name), kind, from])
                });
                parts.extend([text("for any "), between(names.collect(), text(", ")), text(" "), group(self.block(body))]);
            }
        }
        all(parts)
    }

    // ---- Lines of code ----

    /// A block whose lines split with the group around it.
    fn block(&self, block: &Block) -> Doc {
        self.block_of(Vec::new(), block, false)
    }

    /// A block with lines before its own, and on lines of its own if `open`.
    fn block_of(&self, mut lines: Vec<(bool, Doc)>, block: &Block, open: bool) -> Doc {
        lines.extend(block.lines.iter().map(|line| (line.apart, self.line(line))));
        if lines.is_empty() {
            return text("{}");
        }
        let open = open || lines.len() > 1 || lines[0].1.blocks || lines[0].1.many;
        let mut inside = Vec::new();
        for (at, (apart, doc)) in lines.into_iter().enumerate() {
            inside.push(if at > 0 { new_line(apart) } else if open { new_line(false) } else { line(" ") });
            inside.push(doc);
        }
        let end = if open { new_line(false) } else { line(" ") };
        Doc { blocks: true, ..all(vec![text("{"), further_in(all(inside)), end, text("}")]) }
    }

    fn line(&self, line: &Line) -> Doc {
        match &line.kind {
            LineKind::Name { var, name, kind, value } => self.named(if *var { "var " } else { "const " }, name, kind, value),
            LineKind::Change { to, sign, value } => self.change(to, *sign, value),
            LineKind::For { names, tried, over, keyed, body } => {
                let tried = text(if tried.is_some() { " in try " } else { " in " });
                let block = group(self.block(body));
                all(vec![text("for "), self.names(names), tried, self.expr(over, false), self.keyed(keyed), text(" "), block])
            }
            LineKind::While { test, body } => all(vec![text("while "), self.expr(test, false), text(" "), group(self.block(body))]),
            LineKind::View { view, keyed, children } => {
                let children = children.as_ref().map_or(text(""), |block| all(vec![text(" "), group(self.block_of(Vec::new(), block, true))]));
                all(vec![self.expr(view, false), self.keyed(keyed), children])
            }
            LineKind::Swap { what, with, why } => {
                let what = match what {
                    Swapped::Function(name) => self.name(name),
                    Swapped::Library { span, .. } => self.words(*span),
                };
                let why = why.as_ref().map_or(text(""), |why| all(vec![text(" "), self.words(why.span)]));
                all(vec![text("swap "), what, text(" with "), self.expr(with, false), why])
            }
            LineKind::Step { words, body } => all(vec![text("step "), self.words(words.span), text(" "), group(self.block(body))]),
            LineKind::Expr(value) => self.expr(value, false),
        }
    }

    fn keyed(&self, keyed: &Option<Expr>) -> Doc {
        keyed.as_ref().map_or(text(""), |value| all(vec![text(" keyed "), self.expr(value, false)]))
    }

    // @spec EXPR-063
    fn change(&self, to: &Expr, sign: Option<char>, value: &Expr) -> Doc {
        if let (None, ExprKind::Two { op, left, right }) = (sign, &value.kind) {
            let short = match op {
                Op::Plus | Op::Minus | Op::Times => true,
                Op::Over => matches!(&right.kind, ExprKind::Number(digits) if digits.chars().take_while(|digit| *digit != 'e').any(|digit| matches!(digit, '1'..='9'))),
                _ => false,
            };
            let place = |expr| flat(&self.expr(expr, false));
            if short && is_place(to) && place(to) == place(left) {
                return all(vec![self.expr(to, false), text(format!(" {}= ", op.sign())), self.expr(right, false)]);
            }
        }
        let sign = sign.map(String::from).unwrap_or_default();
        all(vec![self.expr(to, false), text(format!(" {sign}= ")), self.expr(value, false)])
    }

    // ---- Values ----

    /// A value. `inside` says whether brackets stand around it, where a line may end
    /// after a sign.
    fn expr(&self, expr: &Expr, inside: bool) -> Doc {
        let word = |word: &'static str, value: &Expr| all(vec![text(word), self.expr(value, inside)]);
        match &expr.kind {
            ExprKind::Number(_) | ExprKind::Bool(_) => text(self.written(expr.span)),
            ExprKind::Name(name) => text(name),
            ExprKind::Text(words) => self.words(words.span),
            ExprKind::List(items) => self.listed("[", items.iter().map(|item| self.expr(item, true)).collect(), "]", lone(items.iter())),
            ExprKind::Map(pairs) if pairs.is_empty() => text("[:]"),
            ExprKind::Map(pairs) => {
                let pairs = pairs.iter().map(|(key, value)| all(vec![self.expr(key, true), text(": "), self.expr(value, true)]));
                self.listed("[", pairs.collect(), "]", false)
            }
            ExprKind::Call { .. } | ExprKind::Field { .. } | ExprKind::Item { .. } => self.chain(expr, inside),
            ExprKind::Negative(value) => {
                // Two signs in a row would be another language's.
                word(if matches!(value.kind, ExprKind::Negative(_)) { "- " } else { "-" }, value)
            }
            ExprKind::Not(value) => word("not ", value),
            ExprKind::Two { op, .. } => {
                let mut parts = Vec::new();
                self.signs(expr, *op, inside, &mut parts);
                group(all(parts))
            }
            ExprKind::Is { value, pattern } => all(vec![self.expr(value, inside), text(" is "), self.tight(pattern.span)]),
            ExprKind::Else { value, other } => all(vec![self.expr(value, inside), text(" else "), self.expr(other, inside)]),
            ExprKind::Parens(value) => {
                let inner = self.expr(value, true);
                group(all(vec![text("("), further_in(all(vec![line(""), inner])), line(""), text(")")]))
            }
            ExprKind::Try(value) => word("try ", value),
            ExprKind::Fail(value) => word("fail ", value),
            ExprKind::Bug(words) => all(vec![text("bug "), self.words(words.span)]),
            ExprKind::If { .. } => group(self.condition(expr)),
            ExprKind::Match { on, branches } => {
                let branches = branches.iter().map(|branch| {
                    let test = branch.test.as_ref().map_or(text(""), |test| all(vec![text(" if "), self.expr(test, false)]));
                    let body = if branch.braces { group(self.block(&branch.body)) } else { self.line(&branch.body.lines[0]) };
                    all(vec![new_line(false), self.tight(branch.pattern.span), test, text(" => "), body])
                });
                let branches = further_in(all(branches.collect()));
                Doc { blocks: true, ..all(vec![text("match "), self.expr(on, false), text(" {"), branches, new_line(false), text("}")]) }
            }
            ExprKind::Function { params, body } => all(vec![text("fn"), self.params(params), text(" "), group(self.block(body))]),
            ExprKind::With { opens, body } => {
                let opens = opens.iter().map(|(name, value)| all(vec![self.name(name), text(" = "), self.expr(value, false)]));
                all(vec![text("with "), between(opens.collect(), text(", ")), text(" "), group(self.block(body))])
            }
            ExprKind::Together(body) => all(vec![text("together "), group(self.block(body))]),
            ExprKind::Shared(value) => word("shared ", value),
            ExprKind::Return(None) => text("return"),
            ExprKind::Return(Some(value)) => word("return ", value),
            ExprKind::Break => text("break"),
            ExprKind::Continue => text("continue"),
        }
    }

    /// Signs of one strength, which are split together.
    fn signs(&self, expr: &Expr, like: Op, inside: bool, parts: &mut Vec<Doc>) {
        match &expr.kind {
            ExprKind::Two { op, left, right } if strength(*op) == strength(like) => {
                self.signs(left, like, inside, parts);
                parts.push(text(format!(" {}", op.sign())));
                parts.push(if inside && !matches!(op, Op::To | Op::Until) { line(" ") } else { text(" ") });
                parts.push(self.expr(right, inside));
            }
            _ => parts.push(self.expr(expr, inside)),
        }
    }

    fn condition(&self, expr: &Expr) -> Doc {
        let ExprKind::If { test, then, other } = &expr.kind else { return self.expr(expr, false) };
        let mut parts = vec![text("if "), self.expr(test, false), text(" "), self.block(then)];
        if let Some(other) = other {
            parts.push(text(" else "));
            let more = !self.written(other.span).starts_with('{');
            parts.push(match &other.lines[..] {
                [Line { kind: LineKind::Expr(next), .. }] if more => self.condition(next),
                _ => self.block(other),
            });
        }
        all(parts)
    }

    /// Values between brackets. `lone` says that there is one, which can be split
    /// instead of these brackets.
    // @spec LANG-061, LANG-062
    fn listed(&self, open: &'static str, items: Vec<Doc>, close: &'static str, lone: bool) -> Doc {
        if items.is_empty() {
            return text(format!("{open}{close}"));
        }
        let several = items.len() > 1;
        let here = lone.then(|| all(vec![text(open), items[0].clone(), text(close)]));
        let many = several && items.iter().any(|item| item.many || item.blocks);
        let values = between(items, all(vec![text(","), line(" ")]));
        let apart = all(vec![text(open), further_in(all(vec![line(""), values])), split(","), line(""), text(close)]);
        let apart = group(Doc { many, ..apart });
        match here {
            Some(here) => Doc { many: here.many, blocks: here.blocks, kind: DocKind::Either(Rc::new(here), Rc::new(apart)) },
            None => Doc { many, ..apart },
        }
    }

    /// Calls, fields and items, one after another.
    // @spec LANG-065
    fn chain(&self, expr: &Expr, inside: bool) -> Doc {
        let mut links = Vec::new();
        let mut first = expr;
        loop {
            links.push(first);
            first = match &first.kind {
                ExprKind::Call { on, .. } | ExprKind::Field { on, .. } | ExprKind::Item { on, .. } => on,
                _ => break,
            };
        }
        links.reverse();
        let mut parts = vec![self.expr(first, inside)];
        let is_call = |link: Option<&&Expr>| matches!(link.map(|link| &link.kind), Some(ExprKind::Call { .. }));
        let calls = (1..links.len()).filter(|at| matches!(links[*at].kind, ExprKind::Field { .. }) && is_call(links.get(at + 1))).collect::<Vec<_>>();
        let mut later = Vec::new();
        for at in 1..links.len() {
            let doc = match &links[at].kind {
                ExprKind::Field { name, .. } => text(format!(".{}", name.text)),
                ExprKind::Item { at, .. } => all(vec![text("["), self.expr(at, true), text("]")]),
                ExprKind::Call { args, .. } => {
                    let values = args.iter().map(|arg| self.arg(arg));
                    self.listed("(", values.collect(), ")", lone(args.iter().map(|arg| &arg.value)))
                }
                _ => unreachable!("only these stand after a value"),
            };
            if calls.len() < 2 || at <= calls[0] + 1 {
                parts.push(doc);
                continue;
            }
            if calls.contains(&at) {
                later.push(line(""));
            }
            later.push(doc);
        }
        if later.is_empty() {
            return all(parts);
        }
        // Many lines at the end of a chain do not split it, but those before do.
        let split = parts.iter().chain(&later[..later.len() - 1]).any(|part| part.many);
        parts.push(further_in(all(later)));
        let whole = all(parts);
        let (many, blocks) = (whole.many, whole.blocks);
        Doc { many, blocks, ..group(Doc { many: split, ..whole }) }
    }

    // @spec EXPR-077
    fn arg(&self, arg: &Arg) -> Doc {
        match &arg.name {
            Some(name) if arg.value.named().is_none_or(|value| *value != name.text) => {
                all(vec![self.name(name), text(": "), self.expr(&arg.value, true)])
            }
            _ => self.expr(&arg.value, true),
        }
    }
}

/// Whether there is one value, and it can be split itself.
fn lone<'a>(mut values: impl Iterator<Item = &'a Expr>) -> bool {
    let only = values.next().filter(|_| values.next().is_none());
    only.is_some_and(|value| match &value.kind {
        ExprKind::List(items) => !items.is_empty(),
        ExprKind::Map(pairs) => !pairs.is_empty(),
        ExprKind::Call { args, .. } => !args.is_empty(),
        ExprKind::Function { .. } | ExprKind::Match { .. } | ExprKind::If { .. } => true,
        ExprKind::Text(_) => true,
        _ => false,
    })
}

/// How strongly a sign holds its two sides. Signs alike in this are read in a row.
fn strength(op: Op) -> u8 {
    match op {
        Op::Times | Op::Over => 5,
        Op::Plus | Op::Minus => 4,
        Op::To | Op::Until => 3,
        Op::Equal | Op::Differs | Op::Less | Op::AtMost | Op::More | Op::AtLeast => 2,
        Op::And => 1,
        Op::Or => 0,
    }
}

/// Whether working this out twice is the same as once.
fn is_place(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Name(_) | ExprKind::Number(_) => true,
        ExprKind::Text(words) => words.plain().is_some(),
        ExprKind::Field { on, .. } => is_place(on),
        ExprKind::Item { on, at } => is_place(on) && is_place(at),
        _ => false,
    }
}

/// The piece on one line, if it can stand on one.
fn flat(doc: &Doc) -> Option<String> {
    match &doc.kind {
        DocKind::Text(text) => Some(text.clone()),
        DocKind::Line(flat) => Some(flat.to_string()),
        DocKind::Break(_) => None,
        DocKind::Split(_) => Some(String::new()),
        DocKind::In(doc) | DocKind::Group(doc) => if doc.many { None } else { flat(doc) },
        DocKind::All(docs) => docs.iter().map(flat).collect(),
        DocKind::Either(first, _) => flat(first),
    }
}

fn flat_wide(doc: &Doc) -> Option<usize> {
    flat(doc).map(|text| text.chars().count())
}

fn many_lines(doc: &Doc) -> bool {
    let mut writer = Writer { out: String::new(), wide: 0 };
    writer.write(doc);
    writer.out.contains('\n')
}
