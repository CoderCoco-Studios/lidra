//! The report of a run of tests that build servers read, in the JUnit XML format.

use crate::compiler::check::checker::Checked;
use crate::compiler::ast::problem::{show, Problem};
use crate::tool::prove::{first_line, Tested};
use std::fmt::Write;

// @spec TESTLIB-043
pub fn junit(checked: &Checked, tested: &Tested, unproved: &[Problem], purposes: &[Option<String>]) -> String {
    let world = &checked.world;
    let files = world.files;
    let module = world.trees[1].module.as_ref().map_or("", |module| &module.name.text);
    let mut cases = String::new();
    let (mut count, mut failures, mut skipped) = (0, 0, 0);
    let told = |problem: &Problem| {
        let text = show(files, vec![problem.clone()], purposes);
        let what = text.lines().next().and_then(|line| line.splitn(4, ':').nth(3)).unwrap_or("test failed").trim().to_string();
        format!("\n<failure message=\"{}\">{}</failure>\n</testcase>\n", written(&what), written(&text))
    };
    for (at, test) in checked.tests.iter().enumerate().filter(|(at, _)| !tested.others.contains(at)) {
        count += 1;
        let (name, file, line) = (first_line(files, test), &files.of(test.span).name, files.line(test.span));
        let _ = write!(cases, "<testcase name=\"{}\" classname=\"{module}\" file=\"{file}\" line=\"{line}\"", written(name.trim_end_matches(" {")));
        cases += &match (&test.skipped, tested.failed.get(&at)) {
            (Some(why), _) => {
                skipped += 1;
                format!(">\n<skipped message=\"{}\"/>\n</testcase>\n", written(why))
            }
            (None, Some(problem)) => {
                failures += 1;
                format!(">{}", told(problem))
            }
            (None, None) => "/>\n".into(),
        };
    }
    // Problems of no test, so that a report without failures means that all is well.
    let of_tests = tested.failed.len();
    let more = tested.problems.iter().filter(|_| tested.problems.len() > of_tests).filter(|problem| !tested.failed.values().any(|known| known.span == problem.span)).chain(unproved);
    for problem in more {
        count += 1;
        failures += 1;
        let _ = write!(cases, "<testcase name=\"{}\" classname=\"{module}\" file=\"{}\" line=\"{}\">{}", written(files.of(problem.span).line(files.line(problem.span)).trim()), files.of(problem.span).name, files.line(problem.span), told(problem));
    }
    let name = &files.0[1].name;
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites>\n<testsuite name=\"{name}\" tests=\"{count}\" failures=\"{failures}\" errors=\"0\" skipped=\"{skipped}\">\n{cases}</testsuite>\n</testsuites>\n")
}

/// Text as XML holds it, which has no place for most hidden characters.
fn written(text: &str) -> String {
    let mut made = String::new();
    for letter in text.chars() {
        match letter {
            '&' => made += "&amp;",
            '<' => made += "&lt;",
            '>' => made += "&gt;",
            '"' => made += "&quot;",
            '\n' | '\t' => made.push(letter),
            letter if letter.is_control() || matches!(letter, '\u{fffe}' | '\u{ffff}') => made.push('\u{fffd}'),
            letter => made.push(letter),
        }
    }
    made
}
