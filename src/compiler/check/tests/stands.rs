//! What a test has in place of the real thing: mocks, swaps, saved results and
//! recordings of real services, and the mocks that are held to a recording.
//!
//! What a recording holds is made part of each test that uses it, so that the test's
//! fingerprint changes with it.

use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{Arg, Mocks};
use crate::compiler::check::checker::{Checked, Checker};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::fs;
use std::path::{Path, PathBuf};

/// The folder beside a program that its recordings are in.
pub const FOLDER: &str = "recordings";

/// What a test has in place of something real.
#[derive(Clone, PartialEq)]
pub enum Stand {
    Mock(usize),
    Recording(String),
    /// A function that is swapped, and why.
    Swap(FunctionId, String),
    /// A result that was saved.
    Saved(String),
}

pub struct StandIn {
    pub what: Stand,
    /// The `test fn` that holds this, or none in a test itself.
    pub by: Option<FunctionId>,
    /// The place among all tests of the one that holds this, if no `test fn` does.
    pub within: usize,
    /// The places of all the tests that lean on it.
    pub tests: Vec<usize>,
}

/// Where a recording is, for a program in this folder.
pub fn path_of(folder: &Path, name: &str) -> PathBuf {
    folder.join(FOLDER).join(format!("{name}.json"))
}

impl<'a> Checker<'a> {
    pub fn leans_on(&mut self, what: Stand) {
        self.stands.push(StandIn { what, by: self.doing, within: self.tests.len(), tests: vec![] });
    }

    /// `Recording(name: "bank", at: "https://...", keys: ["BANK_KEY"])`
    // @spec TEST-040, TEST-042, TEST-071
    pub fn make_recording(&mut self, span: Span, args: &'a [Arg]) -> Value {
        let texts = self.world.list(Type::Text);
        let param = |name: &str, of: Type, start| ParamInfo { name: name.into(), of, start, loose: false, choices: vec![] };
        let none = Value::new(Kind::List(vec![]), texts.clone(), span);
        let params = [param("name", Type::Text, None), param("at", Type::Text, None), param("keys", texts, Some(none))];
        let mut given = self.values(span, "Recording", &params, args, None);
        if !self.in_test() {
            self.report(span, "only a test or a test fn makes a Recording");
        }
        let name = match &given[0].kind {
            Kind::Text(parts) => match &parts[..] {
                [TextPart::Plain(name)] => Some(name.clone()),
                _ => None,
            },
            _ => None,
        };
        let Some(name) = name.filter(|name| is_name(name)) else {
            if given[0].of != Type::Wrong {
                self.report(given[0].span, "a recording's name is written out in small letters, digits, _ and -, since it names a file");
            }
            return Value::wrong(span);
        };
        let held = self.held(&name).unwrap_or_default();
        self.leans_on(Stand::Recording(name));
        let words = |text: String| Value::new(Kind::Text(vec![TextPart::Plain(text)]), Type::Text, span);
        given.extend([words(held), words(self.world.files.0[1].name.clone())]);
        self.core("recording", given, span)
    }

    /// The service that a recording is.
    pub fn service_in(&self, recording: Value) -> Value {
        let span = recording.span;
        Value::new(Kind::Field(Box::new(recording), 0), self.core_type("Service"), span)
    }

    fn held(&self, name: &str) -> Option<String> {
        fs::read_to_string(path_of(&self.world.files.0[1].folder, name)).ok()
    }

    /// For each mock that is `like` a recording, a call that ends when it is not.
    // @spec TEST-045
    pub fn likenesses(&mut self) -> Vec<Value> {
        let mut calls = Vec::new();
        for mock in 0..self.world.mocks.len() {
            let info = &self.world.mocks[mock];
            let Mocks::Service { like: Some(like), .. } = &info.tree.of else { continue };
            self.file = info.file;
            let span = like.span;
            let Some(name) = like.plain().filter(|name| is_name(name)) else {
                self.report(span, "a recording's name is written out in small letters, digits, _ and -, since it names a file");
                continue;
            };
            let Some(held) = self.held(&name) else {
                let file = &self.world.files.0[1].name;
                self.unrecorded.push(Problem::new(span, format!("there is no recording called {name}")).note(format!("try: lidra record {file} {name}, with a test that uses Recording(name: \"{name}\", at: ...)")));
                continue;
            };
            let made = self.mock_made(span, mock);
            if made.of == Type::Wrong {
                continue;
            }
            let service = self.part_of_mock(made, 1);
            let words = |text: String| Value::new(Kind::Text(vec![TextPart::Plain(text)]), Type::Text, span);
            calls.push(self.core("like_recording", vec![service, words(name), words(held)], span));
        }
        calls
    }

    /// Finds the tests that lean on each stand-in.
    pub fn tests_that_lean(&mut self) {
        let mut stands = std::mem::take(&mut self.stands);
        for stand in &mut stands {
            stand.tests = match stand.by {
                None => vec![stand.within],
                Some(by) => (0..self.tests.len()).filter(|test| self.tests[*test].calls.iter().any(|call| *call == by || self.reaches(*call, by))).collect(),
            };
        }
        self.stands = stands;
    }
}

pub fn is_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_' || letter == '-')
}

/// The tests that lean on something, and are not skipped.
pub fn tests_with<'c>(checked: &'c Checked, what: &Stand) -> Vec<&'c Test> {
    let uses = |test: usize| checked.stands.iter().any(|stand| stand.what == *what && stand.tests.contains(&test));
    checked.tests.iter().enumerate().filter(|(at, test)| uses(*at) && test.skipped.is_none()).map(|(_, test)| test).collect()
}

/// What some tests have in place of the real thing, one to a line.
// @spec TEST-070
pub fn leaned_on(checked: &Checked, tests: &[usize]) -> Vec<String> {
    let world = &checked.world;
    let recorded = |name: &str| {
        let held = fs::read_to_string(path_of(&world.files.0[1].folder, name)).unwrap_or_default();
        match held.split_once("\"recorded\":\"").and_then(|(_, rest)| rest.split_once('"')) {
            Some((date, _)) => format!("the recording {name} of {date}"),
            None => format!("the recording {name}, which is not made yet"),
        }
    };
    let mut lines: Vec<String> = Vec::new();
    for stand in checked.stands.iter().filter(|stand| stand.tests.iter().any(|test| tests.contains(test))) {
        let line = match &stand.what {
            Stand::Saved(_) => continue,
            Stand::Recording(name) => format!("with {}", recorded(name)),
            Stand::Swap(id, why) => format!("with {} swapped: {why}", world.functions[*id].name),
            Stand::Mock(mock) => {
                let tree = world.mocks[*mock].tree;
                match &tree.of {
                    Mocks::Library { library, .. } => format!("with mock {} for {} \"{}\"", tree.name.text, library.language, library.name),
                    Mocks::Service { at, like } => {
                        let held = like.as_ref().and_then(|like| like.plain()).map_or("from memory".into(), |name| format!("like {}", recorded(&name)));
                        format!("with mock {} at {}, {held}", tree.name.text, at.plain().unwrap_or_default())
                    }
                }
            }
        };
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines
}
