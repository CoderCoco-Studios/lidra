//! Reads a file's tokens into a tree. Stops at the first thing it cannot read.

use crate::compiler::ast::lex::{is_word, lex, Kind, Piece, Token, IN_BRACES};
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::*;

pub mod typings;
pub use typings::{camel, typings, Mark, Renaming, Shape, Typings, is_native};

mod file;
mod functions;
mod lines;
mod patterns;
mod tests;
mod types;
mod values;

type Read<T> = Result<T, Problem>;

struct Reader<'a> {
    text: &'a str,
    file: usize,
    tokens: Vec<Token>,
    at: usize,
    /// Whether this is Lidra's own library.
    own: bool,
    /// Whether the lines being read may be views.
    view: bool,
    /// Whether this is a tests file.
    tests: bool,
    /// Whether the line being read stands straight in a test, where steps may be.
    straight: bool,
    /// The reasons read so far that stand on something.
    reasons: Vec<Reasons>,
    /// The function whose lines are being read.
    within: Option<Span>,
}

/// What to say about something that a program's own file cannot hold.
// @spec TEST-004
fn only_in_tests(what: &str) -> String {
    format!("{what} stands only in a tests file, which is shop.tests.lid for shop.lid")
}

/// Reads a whole file. What was read before a problem comes back with it.
pub fn read(text: &str, file: usize, own: bool) -> (File, Option<Problem>) {
    read_as(text, file, own, false)
}

/// Reads the tests of a program's file.
pub fn read_tests(text: &str, file: usize) -> (File, Option<Problem>) {
    read_as(text, file, false, true)
}

fn read_as(text: &str, file: usize, own: bool, tests: bool) -> (File, Option<Problem>) {
    let mut tree = File::default();
    let problem = match lex(text, file, 0, text.len()) {
        Ok(tokens) => Reader { text, file, tokens, at: 0, own, view: false, tests, straight: false, reasons: vec![], within: None }.whole(&mut tree).err(),
        Err(problem) => {
            // What stands before may be wrong too, and holds the goals.
            let mut place = problem.span.start;
            let tokens = loop {
                match lex(text, file, 0, place as usize) {
                    Ok(tokens) => break tokens,
                    Err(sooner) if sooner.span.start < place => place = sooner.span.start,
                    Err(_) => return (tree, Some(problem)),
                }
            };
            let earlier = Reader { text, file, tokens, at: 0, own, view: false, tests, straight: false, reasons: vec![], within: None }.whole(&mut tree).err();
            Some(earlier.filter(|earlier| earlier.span.start < place && !tree_ended(text, earlier.span, place)).unwrap_or(problem))
        }
    };
    (tree, problem)
}

/// Whether a problem is only that the code was cut off where the other one is.
fn tree_ended(text: &str, span: Span, cut: u32) -> bool {
    text.get(span.start as usize..cut as usize).is_none_or(|between| between.trim().is_empty())
}

const START_WORDS: [&str; 10] = ["try", "fail", "bug", "if", "match", "with", "together", "return", "break", "continue"];

impl Reader<'_> {
    // ---- Tokens ----

    fn token(&self) -> &Token {
        &self.tokens[self.at]
    }

    fn ahead(&self, count: usize) -> &Kind {
        &self.tokens[(self.at + count).min(self.tokens.len() - 1)].kind
    }

    fn here(&self) -> Span {
        self.token().span
    }

    fn last(&self) -> Span {
        self.tokens[self.at.saturating_sub(1)].span
    }

    fn is(&self, what: &str) -> bool {
        matches!(self.kind(), Kind::Sign(sign) if *sign == what) || matches!(self.kind(), Kind::Name(name) if name == what)
    }

    fn kind(&self) -> &Kind {
        &self.token().kind
    }

    /// Whether the next token starts a new line.
    fn fresh(&self) -> bool {
        self.token().breaks > 0 || *self.kind() == Kind::End
    }

    fn step(&mut self) -> Span {
        let span = self.here();
        if self.at + 1 < self.tokens.len() {
            self.at += 1;
        }
        span
    }

    fn eat(&mut self, what: &str) -> bool {
        let found = self.is(what);
        if found {
            self.step();
        }
        found
    }

    /// Takes this, unless a new line starts first.
    fn eat_here(&mut self, what: &str) -> bool {
        !self.fresh() && self.eat(what)
    }

    fn need(&mut self, what: &str) -> Read<Span> {
        if self.is(what) { Ok(self.step()) } else { Err(self.expected(what)) }
    }

    fn need_here(&mut self, what: &str) -> Read<Span> {
        if self.fresh() { Err(self.expected(what)) } else { self.need(what) }
    }

    fn expected(&self, wanted: &str) -> Problem {
        let written = |span: Span| &self.text[span.start as usize..span.end as usize];
        // A line that ends too soon is the problem, not the line after it.
        if self.at > 0 && self.fresh() {
            let end = self.last().end as usize;
            let (found, at) = match self.kind() {
                Kind::End => ("the end of the file", self.here().start as usize),
                _ => ("the end of the line", end),
            };
            return Problem::new(Span::new(self.file, at, at), format!("expected {wanted}, but found {found}"));
        }
        let found = match self.kind() {
            Kind::End => "the end of the file".to_string(),
            _ => written(self.here()).split('\n').next().unwrap_or("").to_string(),
        };
        Problem::new(self.here(), format!("expected {wanted}, but found {found}"))
    }

    // @spec LANG-007
    fn name(&mut self, wanted: &str) -> Read<Name> {
        let Kind::Name(name) = self.kind().clone() else { return Err(self.expected(wanted)) };
        if is_word(&name) && !(self.own && matches!(name.as_str(), "type" | "with" | "to" | "as")) {
            let place = if matches!(name.as_str(), "goal" | "rule" | "choice") { ". Reasons stand above the { of what they are about, or at the top of the file" } else { "" };
            return Err(Problem::new(self.here(), format!("{name} is a Lidra word, so it cannot be a name{place}")));
        }
        let span = self.step();
        Ok(Name { text: name, span })
    }

    fn words(&mut self, wanted: &str) -> Read<Words> {
        let Kind::Text(pieces) = self.kind().clone() else { return Err(self.expected(wanted)) };
        let span = self.step();
        let mut parts = Vec::new();
        for piece in pieces {
            parts.push(match piece {
                Piece::Plain(text) => Part::Plain(text),
                Piece::Insert(span) => Part::Insert(self.insert(span)?),
            });
        }
        Ok(Words { span, parts })
    }

    /// What stands in the braces of a text.
    // @spec EXPR-004, LANG-031
    fn insert(&self, span: Span) -> Read<Expr> {
        let wrong = || Problem::new(Span::new(self.file, span.start as usize - 1, span.end as usize), IN_BRACES);
        let tokens = lex(self.text, self.file, span.start as usize, span.end as usize).map_err(|_| wrong())?;
        let mut inside = Reader { text: self.text, file: self.file, tokens, at: 0, own: self.own, view: false, tests: self.tests, straight: false, reasons: vec![], within: None };
        let value = inside.expr().map_err(|_| wrong())?;
        if *inside.kind() == Kind::End { Ok(value) } else { Err(wrong()) }
    }

    // ---- Files ----

    // ---- Tests ----

    // ---- Lines of code ----

    // ---- Expressions ----
}

impl Span {
    /// The last letter of this.
    fn end_only(self) -> Span {
        Span { start: self.end.saturating_sub(1).max(self.start), ..self }
    }
}
