//! Reads what ThreadSanitizer and Valgrind say about the libraries they watch.

use crate::languages::c::clang::{Built, Watch};
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use std::collections::BTreeSet;

/// A data race in a library, or what may be one.
pub struct Race {
    library: String,
    together: bool,
    /// Whether it is one for certain.
    pub sure: bool,
    /// The two uses of memory that meet, a line for each.
    uses: [String; 2],
    /// The tests during which it was seen, by their numbers.
    pub tests: BTreeSet<usize>,
    /// Where the library is imported.
    import: Span,
}

impl Race {
    // @spec RACE-020, RACE-021
    pub fn problem(&self, span: Span) -> Problem {
        let name = &self.library;
        let [one, other] = &self.uses;
        let problem = Problem::new(span, if self.sure { format!("test failed: {name} has a data race") } else { format!("warning: {name} may have a data race, says Valgrind") });
        let problem = problem.note(one).note(format!("{other}, on another thread at the same time"));
        if self.together { problem.note("try: have its import make one call at a time, without the line together") } else { problem }
    }
}

/// One warning for each library that may have races, with the first of them.
pub fn warnings(races: &[Race]) -> Vec<Problem> {
    let unsure: Vec<&Race> = races.iter().filter(|race| !race.sure).collect();
    let firsts = unsure.iter().enumerate().filter(|(at, race)| unsure[..*at].iter().all(|before| before.library != race.library));
    firsts.map(|(_, race)| {
        let problem = race.problem(race.import);
        match unsure.iter().filter(|other| other.library == race.library).count() - 1 {
            0 => problem,
            more => problem.note(format!("and {more} more in this library")),
        }
    }).collect()
}

/// The races in what was written while libraries were watched: the number of the test, what
/// stands for the library, and the words.
pub fn found(watched: &[(&Built, Span)], told: &[(usize, String, String)]) -> Vec<Race> {
    let mut races: Vec<Race> = Vec::new();
    for (test, of, words) in told {
        let Some((built, import)) = watched.iter().find(|(built, _)| built.print == *of) else { continue };
        let sure = matches!(built.watch, Some(Watch::Detector(_)));
        for uses in pairs(words) {
            let name = &built.library.name;
            // One line of code can be reported once for reading and once for writing.
            let known = |race: &&mut Race| race.library == *name && race.uses.iter().zip(&uses).all(|(one, other)| place(one) == place(other));
            match races.iter_mut().find(known) {
                Some(race) => {
                    race.tests.insert(*test);
                }
                None => races.push(Race { library: name.clone(), together: built.together, sure, uses, tests: BTreeSet::from([*test]), import: *import }),
            }
        }
    }
    races
}

/// Where a use of memory is, without what it does there.
fn place(of: &str) -> &str {
    of.split(" reads ").next().unwrap_or(of).split(" writes ").next().unwrap_or(of)
}

/// The two uses of memory in each report.
fn pairs(words: &str) -> Vec<[String; 2]> {
    let lines: Vec<&str> = words.lines().map(plain).collect();
    let starts: Vec<usize> = (0..lines.len()).filter(|at| lines[*at].starts_with("WARNING: ThreadSanitizer: data race") || lines[*at].starts_with("Possible data race during")).collect();
    let ends = starts.iter().skip(1).copied().chain([lines.len()]);
    starts.iter().zip(ends).filter_map(|(from, to)| pair(&lines[*from..to])).collect()
}

/// A line without what stands before it.
fn plain(line: &str) -> &str {
    let line = line.strip_prefix("==").and_then(|rest| rest.split_once("== ")).map_or(line, |(_, line)| line);
    line.trim()
}

fn pair(report: &[&str]) -> Option<[String; 2]> {
    let quoted = |line: &&str, start: &str, mark: char| line.split_once(start).and_then(|(_, rest)| rest.split(mark).next().map(str::to_string));
    let what = report.iter().find_map(|line| quoted(line, "Location is global '", '\'').or_else(|| quoted(line, "data symbol \"", '"')));
    let what = what.unwrap_or_else(|| "the same memory".into());
    let mut uses: Vec<String> = Vec::new();
    // Whether the lines that follow say where a use of memory is, and what it does.
    let mut does: Option<&str> = None;
    for line in report {
        let start = line.to_lowercase();
        let of_memory = start.contains(" of size ") && ["read ", "write ", "atomic ", "previous ", "possible data race", "this conflicts"].iter().any(|word| start.starts_with(word));
        if of_memory {
            does = Some(if start.contains("write of size") { "writes" } else { "reads" });
        } else if line.is_empty() {
            does = None;
        } else if let (Some(verb), Some((function, place))) = (does, frame(line)) {
            uses.push(if place.contains(':') { format!("{place}  {function} {verb} {what}") } else { format!("{function} in {place} {verb} {what}") });
            does = None;
        }
    }
    uses.try_into().ok()
}

/// The function and the place of one call in a report, unless it is part of the tools.
fn frame(line: &str) -> Option<(&str, String)> {
    let file = |path: &str| path.rsplit('/').next().unwrap_or(path).to_string();
    let (function, place, whole) = if let Some(rest) = line.strip_prefix('#') {
        // #0 add /home/a.c:1 (helper+0x12b2)
        let (_, rest) = rest.split_once(' ')?;
        let (rest, _) = rest.rsplit_once(" (").filter(|(rest, _)| !rest.is_empty()).map(|(rest, last)| (rest.rsplit_once(" (").filter(|_| last.starts_with("BuildId")).map_or(rest, |(rest, _)| rest), last))?;
        let (function, path) = rest.split_once(' ')?;
        // Clang also gives a column.
        let mut parts = path.splitn(3, ':');
        let (name, number) = (parts.next()?, parts.next()?);
        (function, format!("{}:{number}", file(name)), path)
    } else {
        // at 0x486410A: add (in /usr/lib/liba.so)
        let (_, rest) = line.strip_prefix("at ").or_else(|| line.strip_prefix("by "))?.split_once(": ")?;
        let (function, path) = rest.strip_suffix(')')?.split_once(" (")?;
        (function, file(path.strip_prefix("in ").unwrap_or(path)), path)
    };
    let ours = function == "???" || function.starts_with("lidra_") || ["/libsanitizer/", "vgpreload"].iter().any(|part| whole.contains(part));
    (!ours).then_some((function, place))
}
