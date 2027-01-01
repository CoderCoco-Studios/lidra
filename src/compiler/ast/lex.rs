//! Splits a file into words, numbers, texts and signs.

use crate::compiler::ast::problem::{visible, Problem};
use crate::compiler::ast::source::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Name(String),
    /// Digits without `_`.
    Number(String),
    /// Pieces of a text, and whether it stands between `"""` marks.
    Text(Vec<Piece>),
    Sign(&'static str),
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Plain(String),
    /// What stands between braces.
    Insert(Span),
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: Kind,
    pub span: Span,
    /// How many line breaks stand before it.
    pub breaks: u32,
}

pub const WORDS: [&str; 45] = [
    "goal", "rule", "choice", "module", "app", "state", "action", "fn", "type", "error", "const", "var", "test", "import", "export",
    "keeps", "fails", "fail", "try", "match", "if", "else", "for", "in", "while", "break", "continue", "return", "with", "together", "bug",
    "and", "or", "not", "is", "to", "until", "as", "true", "false", "recursive", "ends", "view", "keyed", "native",
];

/// Whether this is one of Lidra's words. `native` is one only in its own library.
pub fn is_word(name: &str) -> bool {
    name != "native" && WORDS.contains(&name)
}

const SIGNS: [&str; 30] = [
    "->", "=>", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "..", "(", ")", "{", "}", "[", "]", "<", ">", ",", ":", ".", "|", "=", "+", "-",
    "*", "/", "\"\"\"", "\"",
];

/// Other languages' signs, and what Lidra writes.
const FOREIGN: [(&str, &str); 13] = [
    ("&&", "Lidra writes && as and"),
    ("||", "Lidra writes || as or"),
    ("**", "Lidra writes a ** b as a.power(b)"),
    ("++", "Lidra writes n++ as n += 1"),
    ("--", "Lidra writes n-- as n -= 1"),
    ("??", "Lidra writes a ?? b as a else b"),
    ("<<", "Lidra writes a << b as a.shift_left(b)"),
    ("?", "Lidra writes a ? b : c as if a { b } else { c }"),
    ("!", "Lidra writes ! as not"),
    ("%", "Lidra writes a % b as a.remainder(b)"),
    ("&", "Lidra writes a & b as a.bit_and(b)"),
    ("^", "Lidra writes a ^ b as a.bit_xor(b)"),
    ("~", "Lidra writes ~a as a.bit_not()"),
];

pub const IN_BRACES: &str = "braces in a text hold a value, without quotes. For a plain brace, write \\{ or \\}";

pub struct Lexer<'a> {
    text: &'a str,
    file: usize,
    at: usize,
    end: usize,
}

/// The tokens in one stretch of a file, with an `End` after them.
// @spec LANG-006, LANG-007, EXPR-001, EXPR-017
pub fn lex(text: &str, file: usize, from: usize, to: usize) -> Result<Vec<Token>, Problem> {
    let mut lexer = Lexer { text, file, at: from, end: to };
    if from == 0 && text.starts_with('\u{feff}') {
        lexer.at = 3;
    }
    let mut tokens = Vec::new();
    loop {
        let token = lexer.token()?;
        let last = token.kind == Kind::End;
        tokens.push(token);
        if last {
            return Ok(tokens);
        }
    }
}

impl Lexer<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..self.end]
    }

    fn next(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn problem(&self, at: usize, what: impl Into<String>) -> Problem {
        Problem::new(Span::new(self.file, at, at), what)
    }

    fn token(&mut self) -> Result<Token, Problem> {
        let mut breaks = 0;
        while let Some(letter) = self.next().filter(|letter| matches!(letter, ' ' | '\t' | '\r' | '\n')) {
            breaks += u32::from(letter == '\n');
            self.at += 1;
        }
        let start = self.at;
        let kind = self.kind()?;
        Ok(Token { kind, span: Span::new(self.file, start, self.at), breaks })
    }

    fn kind(&mut self) -> Result<Kind, Problem> {
        let Some(letter) = self.next() else { return Ok(Kind::End) };
        let start = self.at;
        if self.rest().starts_with("//") || letter == '#' {
            return Err(self.problem(start, "Lidra has no comments. Put the reason in a goal, rule or choice, where it is checked"));
        }
        if letter.is_ascii_digit() {
            return self.number();
        }
        if letter.is_alphabetic() || letter == '_' {
            return self.name();
        }
        if let Some((sign, form)) = FOREIGN.iter().find(|(sign, _)| self.rest().starts_with(sign) && !self.rest().starts_with("!=")) {
            let _ = sign;
            return Err(self.problem(start, *form));
        }
        let Some(sign) = SIGNS.iter().find(|sign| self.rest().starts_with(**sign)) else {
            return Err(self.problem(start, format!("Lidra does not use {}", visible(letter))));
        };
        self.at += sign.len();
        match *sign {
            "\"" => self.text(start),
            "\"\"\"" => self.lines(start),
            sign => Ok(Kind::Sign(sign)),
        }
    }

    fn name(&mut self) -> Result<Kind, Problem> {
        let start = self.at;
        while let Some(letter) = self.next().filter(|letter| letter.is_alphanumeric() || *letter == '_') {
            if !letter.is_ascii() {
                return Err(self.problem(self.at, format!("names use only the letters a to z, digits and _, not {letter}")));
            }
            self.at += 1;
        }
        Ok(Kind::Name(self.text[start..self.at].to_string()))
    }

    fn digits(&mut self, allowed: fn(&char) -> bool) -> Result<String, Problem> {
        let start = self.at;
        while self.next().is_some_and(|letter| allowed(&letter) || letter == '_') {
            self.at += 1;
        }
        let digits = &self.text[start..self.at];
        if let Some(at) = digits.find("__").or(if digits.ends_with('_') { Some(digits.len() - 1) } else { None }) {
            return Err(self.problem(start + at, "_ in a number stands between two digits"));
        }
        Ok(digits.replace('_', ""))
    }

    fn number(&mut self) -> Result<Kind, Problem> {
        let start = self.at;
        for (mark, allowed, name, base) in [("0x", char::is_ascii_hexdigit as fn(&char) -> bool, "hexadecimal", 16), ("0b", |letter: &char| matches!(letter, '0' | '1'), "binary", 2)] {
            if self.rest().starts_with(mark) {
                self.at += 2;
                let digits = self.digits(allowed)?;
                if digits.is_empty() || self.next().is_some_and(|letter| letter.is_alphanumeric()) {
                    return Err(self.problem(start, format!("{mark} is followed by {name} digits")));
                }
                let value = u128::from_str_radix(&digits, base).map_err(|_| self.problem(start, format!("{} is too big for an Int", &self.text[start..self.at])))?;
                return Ok(Kind::Number(value.to_string()));
            }
        }
        let mut number = self.digits(char::is_ascii_digit)?;
        let after = |lexer: &Lexer, skip: usize| lexer.rest().chars().nth(skip).is_some_and(|letter| letter.is_ascii_digit());
        if self.next() == Some('.') && after(self, 1) {
            self.at += 1;
            number = format!("{number}.{}", self.digits(char::is_ascii_digit)?);
        }
        if self.next() == Some('e') && (after(self, 1) || self.rest().starts_with("e-") && after(self, 2)) {
            let minus = self.rest().starts_with("e-");
            self.at += 1 + usize::from(minus);
            number = format!("{number}e{}{}", if minus { "-" } else { "" }, self.digits(char::is_ascii_digit)?);
        }
        if self.next().is_some_and(|letter| letter.is_alphanumeric()) {
            return Err(self.problem(start, format!("a name cannot start with a digit: {}", self.text[start..].split(|letter: char| !letter.is_alphanumeric()).next().unwrap_or(""))));
        }
        Ok(Kind::Number(number))
    }

    // @spec LANG-032, LANG-033
    fn text(&mut self, start: usize) -> Result<Kind, Problem> {
        let mut pieces = Vec::new();
        loop {
            if self.piece(&mut pieces, start, "\"")? {
                return Ok(Kind::Text(pieces));
            }
        }
    }

    /// A text between `"""` marks.
    // @spec EXPR-003
    fn lines(&mut self, start: usize) -> Result<Kind, Problem> {
        let first = self.rest().find('\n').unwrap_or(self.rest().len());
        if !self.rest()[..first].trim().is_empty() {
            return Err(self.problem(start, "a text between \"\"\" marks starts on the line after them"));
        }
        let from = self.at + first + 1;
        let end = self.text[from.min(self.end)..self.end].find("\"\"\"").map(|at| from + at);
        let Some(end) = end else { return Err(self.problem(start, "this text has no closing \"\"\"")) };
        let body = &self.text[from..end];
        let Some(last) = body.rfind('\n').filter(|at| body[*at..].trim().is_empty()).or(if body.trim().is_empty() { Some(0) } else { None }) else {
            return Err(self.problem(end, "the closing \"\"\" stand on a line of their own"));
        };
        let body = &body[..last];
        let spaces = |line: &str| line.len() - line.trim_start_matches(' ').len();
        let shared = body.lines().filter(|line| !line.trim().is_empty()).map(spaces).min().unwrap_or(0);
        let whole_end = self.end;
        let mut pieces = Vec::new();
        let mut at = from;
        for (number, line) in body.split('\n').enumerate() {
            if number > 0 {
                add(&mut pieces, "\n");
            }
            let line = line.strip_suffix('\r').unwrap_or(line);
            self.at = at + shared.min(spaces(line));
            self.end = at + line.len();
            while self.at < self.end {
                self.piece(&mut pieces, start, "")?;
            }
            at = self.text[at..].find('\n').map_or(end, |next| at + next + 1);
        }
        self.end = whole_end;
        self.at = end + 3;
        Ok(Kind::Text(pieces))
    }

    /// Reads one letter, escape or insert. Gives `true` at the closing mark.
    // @spec EXPR-002
    fn piece(&mut self, pieces: &mut Vec<Piece>, start: usize, close: &str) -> Result<bool, Problem> {
        let at = self.at;
        let Some(letter) = self.next().filter(|letter| *letter != '\n') else {
            return Err(self.problem(start, "this text has no closing quote on its line"));
        };
        self.at += letter.len_utf8();
        match letter {
            '"' if !close.is_empty() => return Ok(true),
            '\\' => {
                let Some(escape) = self.next().filter(|letter| *letter != '\n') else {
                    return Err(self.problem(start, "this text has no closing quote on its line"));
                };
                self.at += escape.len_utf8();
                match escape {
                    'n' => add(pieces, "\n"),
                    't' => add(pieces, "\t"),
                    'r' => add(pieces, "\r"),
                    '"' | '\\' | '{' | '}' => add(pieces, &escape.to_string()),
                    'u' if self.next() == Some('{') => {
                        let digits = self.rest()[1..].split('}').next().unwrap_or("").to_string();
                        let letter = u32::from_str_radix(&digits, 16).ok().and_then(char::from_u32);
                        let Some(letter) = letter else {
                            return Err(self.problem(at, format!("there is no Unicode character with the number {digits}")));
                        };
                        self.at += digits.len() + 2;
                        add(pieces, &letter.to_string());
                    }
                    other => {
                        let what = format!("a text cannot hold \\{other}. It can hold \\\", \\\\, \\n, \\t, \\r, \\{{, \\}} and \\u{{...}}");
                        return Err(self.problem(at, what));
                    }
                }
            }
            '{' => {
                let end = self.rest().find(['}', '"', '{', '\n']).filter(|end| self.rest()[*end..].starts_with('}'));
                let Some(end) = end else { return Err(self.problem(at, IN_BRACES)) };
                pieces.push(Piece::Insert(Span::new(self.file, self.at, self.at + end)));
                self.at += end + 1;
            }
            '}' => return Err(self.problem(at, IN_BRACES)),
            letter => add(pieces, letter.encode_utf8(&mut [0; 4])),
        }
        Ok(false)
    }
}

fn add(pieces: &mut Vec<Piece>, text: &str) {
    if let Some(Piece::Plain(last)) = pieces.last_mut() {
        last.push_str(text);
    } else {
        pieces.push(Piece::Plain(text.to_string()));
    }
}
