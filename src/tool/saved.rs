//! Saved results: the texts beside a program that its tests compare with.

use crate::compiler::output::build::{How, Workshop};
use crate::compiler::check::checker::{Checked, Checker};
use crate::compiler::output::emit::Emitter;
use crate::compiler::ast::problem::{show, Problem};
use crate::tool::prove::{failure_of, run_only, LIMIT};
use crate::compiler::check::tests::stands::{is_name, tests_with, Stand};
use crate::tool::recordings::keep;
use crate::compiler::ast::source::Span;
use crate::compiler::check::typed::*;
use crate::Stop;
use std::fs;
use std::path::{Path, PathBuf};

const FOLDER: &str = "saved";

fn path_of(folder: &Path, name: &str) -> PathBuf {
    folder.join(FOLDER).join(format!("{name}.txt"))
}

impl Checker<'_> {
    /// `saved("receipt")`, given its name. What was saved is made part of the test.
    // @spec TESTLIB-010, TESTLIB-012, TESTLIB-013
    pub fn saved(&mut self, span: Span, name: Value) -> Value {
        if !self.in_test() {
            self.report(span, "only a test or a test fn reads a saved result");
        }
        let written = if let Kind::Text(parts) = &name.kind { if let [TextPart::Plain(name)] = &parts[..] { Some(name.clone()) } else { None } } else { None };
        let Some(written) = written.filter(|name| is_name(name)) else {
            if name.of != Type::Wrong {
                self.report(name.span, "a saved result's name is written out in small letters, digits, _ and -, since it names a file");
            }
            return Value::wrong(span);
        };
        let held = fs::read_to_string(path_of(&self.world.files.0[1].folder, &written)).ok();
        self.leans_on(Stand::Saved(written));
        let there = Value::new(Kind::Bool(held.is_some()), Type::Bool, span);
        let words = |text: String| Value::new(Kind::Text(vec![TextPart::Plain(text)]), Type::Text, span);
        let file = words(self.world.files.0[1].name.clone());
        self.core("saved_text", vec![name, words(held.unwrap_or_default()), there, file], span)
    }

    /// A comparison with a saved result, which shows the lines that differ.
    pub fn as_saved(&mut self, left: Value, right: Value, span: Span) -> Result<Value, (Value, Value)> {
        let saved = self.world.names[0].get("saved_text").copied();
        let is_saved = |value: &Value| matches!((&value.kind, saved), (Kind::Call { function, .. }, Some(crate::compiler::check::world::Meaning::Function(id))) if *function == id);
        let (got, saved) = match (is_saved(&left), is_saved(&right)) {
            (false, true) => (left, right),
            (true, false) => (right, left),
            _ => return Err((left, right)),
        };
        let Kind::Call { args, .. } = saved.kind else { return Ok(Value::wrong(span)) };
        Ok(self.core("as_saved", [vec![got], args].concat(), span))
    }
}

/// Runs the tests that use a saved result, and writes what they give for it.
// @spec TESTLIB-011
pub fn save(checked: &Checked, emitter: &mut Emitter, workshop: &Workshop, purposes: &[Option<String>], name: &str) -> Result<String, Stop> {
    let files = checked.world.files;
    let program = &files.0[1];
    let tests = tests_with(checked, &Stand::Saved(name.into()));
    if tests.is_empty() {
        return Err(format!("no test of {} uses a saved result called {name}.", program.name).into());
    }
    let how = How { save: Some(name.into()), limit: LIMIT, ..How::default() };
    let (outcomes, mut texts) = run_only(emitter, workshop, &tests, &how)?;
    let problems: Vec<Problem> = tests.iter().zip(outcomes).filter(|(_, outcome)| !outcome.passed()).map(|(test, outcome)| failure_of(&checked.world, test, outcome, LIMIT)).collect();
    if !problems.is_empty() {
        return Err(Stop::Problems(show(files, problems, purposes)));
    }
    texts.dedup();
    let text = match &texts[..] {
        [text] => text,
        [] => return Err(format!("No test compares anything with saved(\"{name}\"), so there is nothing to save.").into()),
        _ => return Err(format!("The tests give different texts for {name}, so give each a saved result of its own.").into()),
    };
    let path = path_of(&program.folder, name);
    keep(&path, text).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))?;
    let count = text.lines().count();
    Ok(format!("Saved {count} line{} in {FOLDER}/{name}.txt", if count == 1 { "" } else { "s" }))
}

/// The lines in which two texts differ, each with its number and `-` or `+`.
pub fn differences(old: &str, new: &str) -> Vec<String> {
    const MOST: usize = 20;
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    let (a, b) = (&old[start..old.len() - end], &new[start..new.len() - end]);
    let mut lines = Vec::new();
    let mut told = |sign: char, at: usize, line: &str| lines.push(format!("line {}  {sign} {line}", start + at + 1));
    // The longest row of lines that both have. Two very different long texts are only
    // shown to differ, which needs no such care.
    let (n, m) = if a.len().saturating_mul(b.len()) > 4_000_000 { (0, 0) } else { (a.len(), b.len()) };
    let mut common = vec![0u32; (n + 1) * (m + 1)];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            common[i * (m + 1) + j] = if a[i] == b[j] { common[(i + 1) * (m + 1) + j + 1] + 1 } else { common[(i + 1) * (m + 1) + j].max(common[i * (m + 1) + j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if i < n && j < m && a[i] == b[j] {
            (i, j) = (i + 1, j + 1);
        } else if i < a.len() && (j >= b.len() || i >= n || common[(i + 1) * (m + 1) + j] >= common[i * (m + 1) + j + 1]) {
            told('-', i, a[i]);
            i += 1;
        } else {
            told('+', j, b[j]);
            j += 1;
        }
    }
    if lines.is_empty() {
        return vec!["they differ only in how a line ends".into()];
    }
    let more = lines.len().saturating_sub(MOST);
    lines.truncate(MOST);
    if more > 0 {
        lines.push(format!("and {more} more"));
    }
    lines
}
