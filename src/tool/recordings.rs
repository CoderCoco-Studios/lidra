//! Makes a recording of a real service, by running the tests that use it.

use crate::compiler::output::build::{How, Outcome, Workshop};
use crate::compiler::check::checker::Checked;
use crate::compiler::check::tests::stands::*;
use crate::compiler::output::emit::Emitter;
use crate::compiler::ast::problem::{show, Problem};
use crate::tool::prove::{failure_of, run_only};
use crate::compiler::ast::source::Files;
use crate::Stop;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Runs the tests that use a recording with its real service, and keeps what was said.
// @spec TEST-040, TEST-041
pub fn record(checked: &Checked, emitter: &mut Emitter, workshop: &Workshop, purposes: &[Option<String>], name: &str) -> Result<String, Stop> {
    let files: &Files = checked.world.files;
    let program = &files.0[1];
    let tests = tests_with(checked, &Stand::Recording(name.into()));
    if tests.is_empty() {
        let mut known: Vec<&str> = checked.stands.iter().filter_map(|stand| if let Stand::Recording(name) = &stand.what { Some(name.as_str()) } else { None }).collect();
        known.sort();
        known.dedup();
        let others = if known.is_empty() { String::new() } else { format!(" They use: {}.", known.join(", ")) };
        return Err(format!("no test of {} uses a recording called {name}.{others}", program.name).into());
    }
    // A real service may take its time.
    let how = How { record: Some(name.into()), limit: 60, ..How::default() };
    let (outcomes, recorded) = run_only(emitter, workshop, &tests, &how)?;
    let stopped = outcomes.iter().any(Outcome::stopped);
    let path = path_of(&program.folder, name);
    if !stopped && !recorded.is_empty() {
        let text = format!("{{\"name\":\"{name}\",\"recorded\":\"{}\",\"asked\":[\n{}\n]}}\n", today(), recorded.join(",\n"));
        keep(&path, &text).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))?;
    }
    let problems: Vec<Problem> = tests.iter().zip(outcomes).filter(|(_, outcome)| !outcome.passed()).map(|(test, outcome)| failure_of(&checked.world, test, outcome, how.limit)).collect();
    if !problems.is_empty() {
        return Err(Stop::Problems(show(files, problems, purposes)));
    }
    if recorded.is_empty() {
        return Err(format!("The tests asked nothing of {name}, so there is nothing to record.").into());
    }
    let count = |number: usize, what: &str| format!("{number} {what}{}", if number == 1 { "" } else { "s" });
    Ok(format!("Recorded {} of {} in {FOLDER}/{name}.json", count(recorded.len(), "request"), count(tests.len(), "test")))
}

/// Writes a file beside its place first, so that nobody finds half of it.
pub fn keep(path: &Path, text: &str) -> std::io::Result<()> {
    match fs::create_dir(path.with_file_name("")) {
        Err(why) if why.kind() != ErrorKind::AlreadyExists => return Err(why),
        _ => {}
    }
    let half = path.with_extension(format!("{}.half", std::process::id()));
    fs::write(&half, text).and_then(|()| crate::shared::names::moved(&half, path)).inspect_err(|_| {
        let _ = fs::remove_file(&half);
    })
}

/// The date in UTC, as `2027-01-05`.
fn today() -> String {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_secs());
    let (mut year, mut left) = (1970, seconds / 86400);
    let leap = |year: u64| year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    while left >= 365 + u64::from(leap(year)) {
        left -= 365 + u64::from(leap(year));
        year += 1;
    }
    let mut month = 0;
    let days = [31, 28 + u64::from(leap(year)), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    while left >= days[month] {
        left -= days[month];
        month += 1;
    }
    format!("{year}-{:02}-{:02}", month + 1, left + 1)
}
