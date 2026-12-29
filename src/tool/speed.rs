//! `lidra speed`: how long a program's own `speed` blocks take on this machine.

use crate::compiler::output::build::{How, Speed, Workshop};
use crate::compiler::check::checker::Checked;
use crate::compiler::output::emit::{Emitter, TestCode};
use crate::compiler::steps::lower::Claim;
use crate::compiler::ast::problem::{show, Problem};
use crate::tool::prove::failure_of;
use crate::tool::recordings::keep;
use crate::compiler::check::typed::TestKind;
use crate::Stop;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// How long one speed took, and how much that varies, in nanoseconds.
type Took = (f64, f64);

// @spec TESTLIB-020
pub fn speed(checked: &Checked, emitter: &mut Emitter, workshop: &Workshop, purposes: &[Option<String>], file: &Path) -> Result<String, Stop> {
    let files = checked.world.files;
    let speeds = &checked.speeds;
    if speeds.is_empty() {
        return Err(format!("{} has no speed to run.\n  try: speed \"what is timed\" {{ ... }}, in the file or its tests file", files.0[1].name).into());
    }
    let codes: Vec<TestCode> = speeds.iter().enumerate().map(|(number, speed)| emitter.test(number, &Claim::Test(speed))).collect();
    let built = workshop.compile("speeds", &emitter.speeds(&codes.iter().collect::<Vec<_>>()), Speed::OfTheProgram)?;
    let how = How { alone: true, limit: 600, ..How::default() };
    let (outcomes, told) = crate::compiler::output::build::run_tests(&built, speeds.len(), &built.with_extension("saw"), &how)?;
    let problems: Vec<Problem> = speeds.iter().zip(outcomes).filter(|(_, outcome)| !outcome.passed()).map(|(speed, outcome)| failure_of(&checked.world, speed, outcome, how.limit)).collect();
    if !problems.is_empty() {
        return Err(Stop::Problems(show(files, problems, purposes)));
    }
    let name = file.file_stem().unwrap_or_default().to_string_lossy();
    let kept = file.with_file_name(".lidra").join(format!("{name}.speeds"));
    let mut last: BTreeMap<String, Took> = fs::read_to_string(&kept).unwrap_or_default().lines().filter_map(read).collect();
    let named = speeds.iter().map(|speed| if let TestKind::Speed { words, .. } = &speed.kind { words.clone() } else { String::new() });
    let rows: Vec<(String, Took)> = named.zip(told.iter().filter_map(|told| took(told))).collect();
    let wide = rows.iter().map(|(words, _)| words.chars().count()).max().unwrap_or_default();
    let mut lines = Vec::new();
    for (words, now) in rows {
        let before = last.get(&words).map_or(String::new(), |before| format!("  (last time {})", said(*before)));
        lines.push(format!("{words:wide$}  {}{before}", said(now)));
        last.insert(words, now);
    }
    // Without the folder, only the next run's comparison is lost.
    let _ = keep(&kept, &last.iter().map(|(words, (time, spread))| format!("{time} {spread} {}\n", words.replace('\n', " "))).collect::<String>());
    Ok(lines.join("\n"))
}

fn took(told: &str) -> Option<Took> {
    let (time, spread) = told.split_once(' ')?;
    Some((time.parse().ok()?, spread.parse().ok()?))
}

/// A line of what was kept: a time, its spread and the words.
fn read(line: &str) -> Option<(String, Took)> {
    let (time, rest) = line.split_once(' ')?;
    let (spread, words) = rest.split_once(' ')?;
    Some((words.to_string(), (time.parse().ok()?, spread.parse().ok()?)))
}

/// A time as people say it, in the unit that keeps it short.
fn said((time, spread): Took) -> String {
    let units = [(1e9, "s"), (1e6, "ms"), (1e3, "µs")];
    let (by, unit) = units.into_iter().find(|(by, _)| time >= *by).unwrap_or((1.0, "ns"));
    let digits = |number: f64| if number >= 99.95 { 0 } else if number >= 9.995 { 1 } else { 2 };
    let (time, spread) = (time / by, spread / by);
    format!("{time:.*} {unit} ± {spread:.*} {unit}", digits(time), digits(time))
}
