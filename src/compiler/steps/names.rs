//! What each part of a program needs, by name: found in its code, in the order in which
//! that names it.

use crate::compiler::steps::code::*;
use std::collections::HashSet;

/// The names that something of the program uses, each once.
#[derive(Default)]
struct Names {
    all: Vec<String>,
    seen: HashSet<String>,
}

/// Every name that something of the program uses.
// @spec LLVM-050
pub fn of_item(item: &Item) -> Vec<String> {
    let mut names = Names::default();
    names.item(item);
    names.all
}

/// Every name that some lines use.
pub fn of_lines(lines: &[Line]) -> Vec<String> {
    let mut names = Names::default();
    names.lines(lines);
    names.all
}

impl Names {
    fn add(&mut self, name: &str) {
        if self.seen.insert(name.to_string()) {
            self.all.push(name.to_string());
        }
    }

    fn item(&mut self, item: &Item) {
        match item {
            Item::Function(does) | Item::Outside { does, .. } => {
                does.gives.iter().chain(does.takes.iter().map(|(of, _)| of)).for_each(|of| self.of(of));
                self.lines(&does.body);
            }
            Item::Whole { fields, .. } => fields.iter().for_each(|(of, _)| self.of(of)),
            Item::Cell(of) => self.of(of),
            Item::Const { of, by } => {
                self.of(of);
                self.add(by);
            }
            Item::Closure(runs) => self.add(runs),
            Item::ErrorKind { words, show, share, .. } => [words, show, share].into_iter().for_each(|name| self.add(name)),
            Item::Error { whole, kind } => [whole, kind].into_iter().for_each(|name| self.add(name)),
            Item::Fixed(of, parts) => {
                self.add(of);
                self.codes(parts);
            }
            Item::Rows(of, rows) => {
                self.add(of);
                rows.iter().for_each(|parts| self.codes(parts));
            }
            Item::Known(of, value) => {
                self.of(of);
                self.code(value);
            }
            Item::Standing(parts) => parts.iter().for_each(|(of, value)| {
                self.of(of);
                self.code(value);
            }),
            Item::Text(_) | Item::Marks(_) | Item::Bytes(_) | Item::Flag(_) => {}
        }
    }

    fn of(&mut self, of: &Of) {
        match of {
            Of::Type(name) => self.add(&format!("T_{name}")),
            Of::Whole(name) => self.add(name),
            Of::Native(name) => self.add(name),
            Of::At(of) | Of::Fixed(of) | Of::Row(of, _) => self.of(of),
            Of::Bool | Of::Byte | Of::Small | Of::Count | Of::Int | Of::UInt | Of::Wide | Of::Float | Of::Function | Of::Any => {}
        }
    }

    fn lines(&mut self, lines: &[Line]) {
        for line in lines {
            match line {
                Line::Let { name, of, value } => {
                    self.of(of);
                    self.code(name);
                    value.iter().for_each(|value| self.code(value));
                }
                Line::Set(a, b) => {
                    self.code(a);
                    self.code(b);
                }
                Line::Do(code) | Line::Return(Some(code)) | Line::Clear(code) | Line::Used(code) => self.code(code),
                Line::If(test, then, other) => {
                    self.code(test);
                    self.lines(then);
                    self.lines(other);
                }
                Line::Switch { on, arms, other } => {
                    self.code(on);
                    arms.iter().map(|(_, arm)| arm).chain(other).for_each(|arm| self.lines(arm));
                }
                Line::Count { from, during, body, .. } => {
                    self.code(from);
                    self.code(during);
                    self.lines(body);
                }
                Line::While(test, body) => {
                    self.code(test);
                    self.lines(body);
                }
                Line::Scope(body) => self.lines(body),
                Line::Seen(marks, _) => self.add(marks),
                Line::Chance { site, .. } => self.code(site),
                Line::Table { .. } | Line::Numbers { .. } | Line::Again | Line::Mark(_) | Line::Go(_) | Line::Return(None) | Line::Never | Line::Turn | Line::From(_) | Line::Gone(_) => {}
            }
        }
    }

    fn codes(&mut self, all: &[Code]) {
        all.iter().for_each(|code| self.code(code));
    }

    fn code(&mut self, code: &Code) {
        match code {
            Code::Name(name) => self.add(name),
            Code::Empty(of) | Code::Size(of) => self.of(of),
            Code::Made(of, parts) => {
                self.of(of);
                self.codes(parts);
            }
            Code::As(of, on) => {
                self.of(of);
                self.code(on);
            }
            Code::Part(on, _) | Code::Through(on, _) | Code::There(on) | Code::Place(on) | Code::Not(on) | Code::Minus(on) | Code::Next(on) | Code::Shared(on) => self.code(on),
            Code::Item(a, b) | Code::Sum(_, a, b) | Code::Into(a, b) => {
                self.code(a);
                self.code(b);
            }
            Code::Choice(a, b, c) => [a, b, c].into_iter().for_each(|code| self.code(code)),
            Code::Call(name, given) => {
                self.add(name);
                self.codes(given);
            }
            Code::CallAt { at, gives, takes, given } => {
                gives.iter().chain(takes).for_each(|of| self.of(of));
                self.code(at);
                self.codes(given);
            }
            Code::Before(whole, _) => self.add(whole),
            Code::Var(_) | Code::Arg(_) | Code::To | Code::Bool(_) | Code::Number(..) | Code::Float { .. } | Code::Decimal { .. } | Code::Letters(_) | Code::Site(_) | Code::None => {}
        }
    }
}
