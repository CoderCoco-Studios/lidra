//! Runs a program's tests, and says what went wrong in the ones that fail.

use crate::compiler::output::build::{run_tests, run_watched, How, Outcome, Speed, Workshop};
use crate::tool::options::Options;
use crate::compiler::check::checker::{promise, Checked};
use crate::compiler::output::emit::{Emitter, TestCode};
use crate::languages::imports::libraries::Libraries;
use crate::compiler::steps::lower::Claim;
use crate::compiler::ast::problem::{quote, Problem};
use crate::compiler::check::tests::places::{self, Seen};
use crate::languages::c::races;
use crate::shared::remember::Memory;
use crate::compiler::ast::source::Files;
use crate::compiler::check::typed::*;
use crate::languages::js::compiled;
use crate::compiler::output::wasm;
use crate::languages::js::webjs;
use crate::compiler::check::world::World;
use crate::Stop;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

pub struct Tested {
    /// How many of the file's own tests ran.
    pub ran: usize,
    /// How many were not asked for.
    pub left_out: usize,
    pub problems: Vec<Problem>,
    /// The problem of each test that failed, by its place among all tests.
    pub failed: BTreeMap<usize, Problem>,
    /// The tests that were not asked for.
    pub others: BTreeSet<usize>,
    /// The tests that tried every order of their tasks.
    pub every: BTreeSet<usize>,
    /// The places of the program that each test came to, for those that passed.
    pub seen: BTreeMap<usize, Seen>,
    /// What may be a data race in a library.
    pub warnings: Vec<Problem>,
}

/// How long a test may take, in seconds, unless it is told.
pub const LIMIT: u64 = 10;

/// Runs the tests that are not known to pass, and remembers the ones that do.
// @spec TOOL-012, TOOL-015, TOOL-018, TOOL-030, TOOL-031, TOOL-033, DATA-008, TYPE-026
pub fn test(checked: &Checked, emitter: &mut Emitter, workshop: &Workshop, file: &Path, libraries: &Libraries, options: &Options) -> Result<Tested, Stop> {
    let world = &checked.world;
    let memory = Memory::of(file);
    let others = others(checked, options)?;
    let mut passed = BTreeSet::new();
    let mut learned = Learned::default();
    let mut waiting: Vec<(Option<usize>, Claim, TestCode)> = Vec::new();
    let consts = (0..world.consts.len()).filter(|id| world.consts[*id].file > 0).map(Claim::Const);
    let before = consts.chain(checked.known.iter().filter(|value| value.span.file > 0).map(Claim::Known)).chain(checked.looks.iter().map(Claim::Look)).map(|claim| (None, claim));
    let tests = checked.tests.iter().enumerate().filter(|(_, test)| test.skipped.is_none()).map(|(at, test)| (Some(at), Claim::Test(test)));
    for (number, (at, claim)) in before.chain(tests).enumerate() {
        let code = emitter.test(number, &claim);
        let known = memory.holds(&code.fingerprint);
        let left_out = at.is_some_and(|at| others.contains(&at));
        // Other values may fail where the usual ones do not.
        let anew = options.all || at.is_some() && options.words.is_some() || options.other_values() && tries_values(&claim) || options.other_orders() && at.is_some();
        if left_out || known && !anew {
            if known {
                learned.learn(emitter, &claim, &code, at, memory.about(&code.fingerprint).map(|line| &line[code.fingerprint.len()..]));
                passed.extend(memory.about(&code.fingerprint).cloned());
            }
        } else {
            waiting.push((at, claim, code));
        }
    }
    let ran = waiting.iter().filter(|(at, _, _)| at.is_some()).count();
    let mut problems = Vec::new();
    let mut failed = BTreeMap::new();
    let mut warnings = Vec::new();
    if !waiting.is_empty() {
        let codes: Vec<&TestCode> = waiting.iter().map(|(_, _, code)| code).collect();
        let built = workshop.compile("tests", &emitter.tests(&codes), Speed::OfTheBuild)?;
        let saw = built.with_extension("saw");
        let seed = options.seed.or(options.tries.map(|_| any_seed()));
        let how = How { learn: true, tries: options.tries, seed, limit: options.limit.unwrap_or(LIMIT), orders: options.orders.or(options.race.then_some(10_000)), orders_from: options.race.then(any_seed), order: options.order, ..How::default() };
        let (outcomes, told) = run_tests(&built, codes.len(), &saw, &how)?;
        crate::languages::imports::unsure::note(&file.with_file_name(""), &saw);
        let watched = libraries.watched(checked);
        let races = if watched.is_empty() { vec![] } else { races::found(&watched, &run_watched(&built, codes.len(), &How { orders: Some(10), limit: how.limit * 10, ..how.clone() })?) };
        // What needs a const that could not be worked out has nothing to say itself.
        let mut missing = HashSet::new();
        for ((_, claim, _), outcome) in waiting.iter().zip(&outcomes) {
            if let (Claim::Const(id), false) = (claim, outcome.passed()) {
                missing.insert(emitter.const_name(*id));
            }
        }
        // What else is known of each: `every` or `some` orders, and the places it `seen`.
        let about = |number: usize| told.iter().filter_map(move |told| told.strip_prefix(&number.to_string())).filter(|told| told.starts_with(' '));
        for (number, ((at, claim, code), outcome)) in waiting.into_iter().zip(outcomes).enumerate() {
            // @spec RACE-020
            let racing = at.and_then(|_| races.iter().find(|race| race.sure && race.tests.contains(&number)));
            if let (Some(race), Claim::Test(test), true) = (racing, &claim, outcome.passed()) {
                let problem = with_promise(world, test, race.problem(test.span));
                failed.extend(at.map(|at| (at, problem.clone())));
                problems.push(problem);
                continue;
            }
            if outcome.passed() {
                let fewer = options.other_values() && tries_values(&claim) || options.other_orders();
                if fewer {
                    learned.learn(emitter, &claim, &code, at, about(number).filter(|line| line.starts_with(" seen")));
                    passed.extend(memory.about(&code.fingerprint).cloned());
                } else {
                    learned.learn(emitter, &claim, &code, at, about(number));
                    passed.extend(about(number).map(|line| format!("{}{line}", code.fingerprint)));
                    passed.insert(code.fingerprint);
                }
                continue;
            }
            let own = if let Claim::Const(id) = &claim { emitter.const_name(*id) } else { String::new() };
            if code.consts.iter().any(|name| *name != own && missing.contains(name)) {
                continue;
            }
            let problem = match claim {
                Claim::Const(id) => {
                    let info = &world.consts[id];
                    Problem::new(info.span, format!("{} cannot be worked out: {}", info.name, why(outcome)))
                }
                Claim::Known(value) => broken(checked, value, outcome),
                Claim::Look(value) => {
                    let words = if let Outcome::Stopped(words) = outcome { words } else { why(outcome) };
                    Problem::new(value.span, words)
                }
                Claim::Test(test) => failure_of(world, test, outcome, how.limit),
            };
            if let Some(at) = at {
                failed.insert(at, problem.clone());
            }
            problems.push(problem);
        }
        // @spec RACE-021
        warnings.extend(races::warnings(&races));
    }
    memory.keep(passed);
    Ok(Tested { ran, left_out: others.len(), problems, failed, others, seen: learned.seen(), every: learned.every, warnings })
}

/// Runs the tests as WebAssembly, all of which passed as a native program. Gives those that
/// do not pass there, and a line on the rest.
// @spec WASM-012
pub fn as_wasm(checked: &Checked, emitter: &mut Emitter, workshop: &Workshop, libraries: &Libraries, tested: &Tested, options: &Options) -> Result<(Vec<Problem>, String), Stop> {
    let (host, suspends) = wasm::node(workshop)?;
    emitter.for_page();
    let world = &checked.world;
    let drawn = world.main_asks_for("Screen");
    // A program for the command line has its libraries inside it.
    // @spec WEBJS-005, WEBJS-041
    let compiled = match libraries.scripts(checked, true) {
        Some(scripts) if drawn => webjs::fitted(&scripts)?.beside_tests(&workshop.0).map(|()| None)?,
        Some(scripts) => Some(compiled::compiled(&scripts)?),
        None => None,
    };
    if compiled.is_some() {
        emitter.compiled();
    }
    let mut waits = 0;
    let mut tests = Vec::new();
    for (_, test) in checked.tests.iter().enumerate().filter(|(at, test)| test.skipped.is_none() && !tested.others.contains(at)) {
        let code = emitter.test(tests.len(), &Claim::Test(test));
        if !suspends && emitter.in_tasks(&code) {
            waits += 1;
        } else {
            tests.push((test, code));
        }
    }
    let mut problems = Vec::new();
    let (mut outside, mut later) = (0, 0);
    if !tests.is_empty() {
        let built = wasm::compile(workshop, &emitter.tests(&tests.iter().map(|(_, code)| code).collect::<Vec<_>>()), libraries, compiled.as_ref(), wasm::Target::Page)?;
        // It is slower there, and the machine may be busy.
        let limit = options.limit.unwrap_or(LIMIT) * 6;
        let how = How { tries: options.tries, seed: options.seed, limit, orders: options.orders, order: options.order, host, ..How::default() };
        let (outcomes, _) = run_tests(&built, tests.len(), &built.with_extension("saw"), &how)?;
        for ((test, _), outcome) in tests.iter().zip(outcomes).filter(|(_, outcome)| !outcome.passed()) {
            // The words are those of `not_inside` in the runtime.
            if matches!(&outcome, Outcome::Stopped(words) if words.contains(" is not in a program that is WebAssembly")) {
                outside += 1;
                continue;
            }
            // And these are those of `tests.mjs`.
            if matches!(&outcome, Outcome::Stopped(words) if words.contains("it waits for a library, which this Node cannot")) {
                later += 1;
                continue;
            }
            problems.push(failure_of(&checked.world, test, outcome, limit).note("this is only so as WebAssembly: it passes in a native program"));
        }
    }
    let count = |number: usize| if number == 1 { "1 test".to_string() } else { format!("{number} tests") };
    let left = if waits > 0 { format!(" {} started tasks, which needs a newer Node: 24 or later.", count(waits)) } else { String::new() };
    let asked = if later > 0 { format!(" {} waited for a library, which needs a newer Node: 24 or later.", count(later)) } else { String::new() };
    let beside = if outside > 0 { format!(" {} used a library that runs beside a native program.", count(outside)) } else { String::new() };
    Ok((problems, format!("\nwasm: {} gave the same.{left}{asked}{beside}", count(tests.len() - outside - later))))
}

/// What is known of the tests that passed, beside that they did.
#[derive(Default)]
struct Learned {
    every: BTreeSet<usize>,
    tests: BTreeMap<usize, (Seen, Vec<String>)>,
    consts: HashMap<String, Seen>,
}

impl Learned {
    /// Reads the lines about one pass: `every` or `some`, and `seen` with the places.
    fn learn<'l>(&mut self, emitter: &Emitter, claim: &Claim, code: &TestCode, at: Option<usize>, lines: impl Iterator<Item = &'l str>) {
        for line in lines {
            if line == " every" {
                self.every.extend(at);
            }
            let Some(places) = line.strip_prefix(" seen") else { continue };
            let seen = places::read(places, emitter.counted());
            match (claim, at, code.consts.last()) {
                (Claim::Const(_), _, Some(name)) => drop(self.consts.insert(name.clone(), seen)),
                (_, Some(at), _) => drop(self.tests.insert(at, (seen, code.consts.clone()))),
                _ => {}
            }
        }
    }

    /// What each test came to, also in the consts that it uses.
    // @spec COVER-010
    fn seen(&self) -> BTreeMap<usize, Seen> {
        let whole = |(seen, consts): &(Seen, Vec<String>)| consts.iter().filter_map(|name| self.consts.get(name)).chain([seen]).flatten().copied().collect();
        self.tests.iter().map(|(at, of)| (*at, whole(of))).collect()
    }
}

fn tries_values(claim: &Claim) -> bool {
    matches!(claim, Claim::Test(Test { kind: TestKind::ForAny(_), .. }))
}

/// A number that no other run is likely to start from.
fn any_seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |time| time.as_nanos() as u64 % 1_000_000_007) * 1000
}

/// The tests that were not asked for.
// @spec TESTLIB-040
fn others(checked: &Checked, options: &Options) -> Result<BTreeSet<usize>, Stop> {
    let Some(words) = &options.words else { return Ok(BTreeSet::new()) };
    let files = checked.world.files;
    let is_one = |test: &Test| test.proves.as_ref().is_some_and(|(_, name)| name == words) || first_line(files, test).contains(words.as_str());
    let runs = checked.tests.iter().enumerate().filter(|(_, test)| test.skipped.is_none());
    let (asked, others): (Vec<_>, Vec<_>) = runs.partition(|(_, test)| is_one(test));
    if asked.is_empty() {
        return Err(format!("no test of {} is of a rule called {words}, or has that on its first line.\n", files.0[1].name).trim_end().to_string().into());
    }
    Ok(others.into_iter().map(|(at, _)| at).collect())
}

/// The first line of a test, as written.
pub fn first_line(files: &Files, test: &Test) -> String {
    files.of(test.span).line(files.line(test.span)).trim().to_string()
}

/// Runs only these tests, for what they tell the tool. Gives how each ended, and that.
pub fn run_only(emitter: &mut Emitter, workshop: &Workshop, tests: &[&Test], how: &How) -> Result<(Vec<Outcome>, Vec<String>), Stop> {
    let codes: Vec<TestCode> = tests.iter().enumerate().map(|(number, test)| emitter.test(number, &Claim::Test(test))).collect();
    let built = workshop.compile("tests", &emitter.tests(&codes.iter().collect::<Vec<_>>()), Speed::OfTheBuild)?;
    Ok(run_tests(&built, tests.len(), &built.with_extension("saw"), how)?)
}

/// What to say about a test that did not pass, and the rule that it proves.
pub fn failure_of(world: &World, test: &Test, outcome: Outcome, limit: u64) -> Problem {
    let file = &world.files.0[1].name;
    let problem = match &outcome {
        // @spec RACE-005, RACE-006
        Outcome::Ordered { number, .. } => {
            let words = test.proves.as_ref().map_or_else(|| quoted(&first_line(world.files, test)), |(_, name)| name.clone());
            let again = format!("repeat it: lidra test {file} {words} --order {number}");
            failure(world.files, test, outcome).note(again)
        }
        Outcome::With { seed, .. } if !seed.is_empty() => {
            let words = test.proves.as_ref().map_or_else(|| quoted(&first_line(world.files, test)), |(_, name)| name.clone());
            let again = format!("repeat it: lidra test {file} {words} --tries 1 --seed {seed}");
            failure(world.files, test, outcome).note(again)
        }
        Outcome::Stuck if matches!(test.kind, TestKind::Speed { .. }) => Problem::new(test.span, format!("this cannot be timed: it was still running after {limit} seconds")),
        // @spec TESTLIB-044
        Outcome::Stuck => {
            let problem = Problem::new(test.span, format!("this test is stuck: it was still running after {limit} second{}", if limit == 1 { "" } else { "s" }));
            problem.note(format!("if it only needs longer: lidra test {file} --limit {}.seconds", limit * 6))
        }
        _ => failure(world.files, test, outcome),
    };
    with_promise(world, test, problem)
}

/// Adds the rule that a test proves.
fn with_promise(world: &World, test: &Test, mut problem: Problem) -> Problem {
    if let Some((_, promise)) = test.proves.as_ref().and_then(|(file, name)| promise(world.trees, *file, name)) {
        problem.because(world.promise(promise));
    }
    problem
}

/// Some words as a shell takes them.
fn quoted(words: &str) -> String {
    format!("'{}'", words.replace('\'', "'\\''"))
}

/// What stopped some code, in one line.
fn why(outcome: Outcome) -> String {
    match outcome {
        Outcome::Failed { words, .. } => words.replace('\n', " "),
        Outcome::Exited { code, .. } => format!("it ended the program with {code}"),
        // The place in the words is in front of what matters here.
        Outcome::Stopped(why) => why.split_once(": ").map_or(why.clone(), |(_, words)| words.to_string()),
        _ => "it has no value".into(),
    }
}

fn broken(checked: &Checked, value: &Value, outcome: Outcome) -> Problem {
    let Type::Made(id, _) = value.of else { return Problem::new(value.span, "this cannot be made") };
    let info = &checked.world.types[id];
    match outcome {
        Outcome::Broke(at) => {
            let rule = &info.rules[at];
            Problem::new(value.span, format!("this breaks rule {} of {}: {}", rule.name, info.name, checked.world.why(&rule.tree.why)))
        }
        other => Problem::new(value.span, format!("the rules of {} could not be checked here: {}", info.name, why(other))),
    }
}

/// What to say about a test that did not pass.
// @spec TOOL-012, APP-041, APP-043, ERR-008
/// Adds what each task did, in rows.
// @spec RACE-005
fn in_order(story: String, problem: Problem) -> Problem {
    const MOST: usize = 16;
    let rows: Vec<Vec<&str>> = story.split('\x1e').map(|row| row.split('\x1f').collect()).filter(|row: &Vec<&str>| row.len() == 3).collect();
    let left = rows.len().saturating_sub(MOST);
    let wide = rows.iter().skip(left).map(|row| row[0].chars().count()).max().unwrap_or_default();
    let line = |place: &str| place.split(':').nth(1).unwrap_or_default().to_string();
    let problem = if left > 0 { problem.note(format!("the last {MOST} of {} steps:", rows.len())) } else { problem };
    rows.iter().enumerate().skip(left).fold(problem, |problem, (at, row)| problem.note(format!("{}  {:wide$}  line {}  {}", at + 1, row[0], line(row[1]), row[2])))
}

/// Whether a test compares two lists that hold the same in another order.
// @spec RACE-007
fn lists_differ_in_order(outcome: &Outcome) -> bool {
    match outcome {
        Outcome::With { outcome, .. } | Outcome::Steps { outcome, .. } | Outcome::Told { outcome, .. } => lists_differ_in_order(outcome),
        Outcome::Differed { got, wanted, .. } => {
            let sorted = |list: &str| {
                let inside = list.strip_prefix('[')?.strip_suffix(']')?;
                let mut items: Vec<String> = inside.split(", ").map(str::to_string).collect();
                items.sort();
                Some(items)
            };
            sorted(got).is_some() && sorted(got) == sorted(wanted)
        }
        _ => false,
    }
}

fn failure(files: &Files, test: &Test, outcome: Outcome) -> Problem {
    let last = test.code.body.lines.last();
    let what = || match (&test.kind, last) {
        (TestKind::After { written, .. }, Some(line)) => {
            let end = if let LineKind::Value(Value { kind: Kind::Compare { op: "==", left, .. }, .. }) = &line.kind { left.span } else { line.span };
            files.written(written.to(end))
        }
        (_, Some(Line { kind: LineKind::Value(Value { kind: Kind::Compare { op: "==", left, .. }, .. }), .. })) => files.written(left.span),
        (_, Some(line)) => files.written(line.span),
        _ => String::new(),
    };
    let error = if let TestKind::Fails { fields, .. } = &test.kind { Some(fields.is_some()) } else { None };
    let expected = || {
        if let TestKind::Exits { code } = test.kind {
            return format!("expected it to end with {code}");
        }
        let written = files.written(test.span);
        let name = written.rsplit(" fails ").next().unwrap_or_default().to_string();
        format!("expected it to fail with {}", name.split('(').next().unwrap_or_default())
    };
    let problem = Problem::new(test.span, if let TestKind::Speed { .. } = test.kind { "this cannot be timed" } else { "test failed" });
    match outcome {
        Outcome::Ordered { story, outcome, .. } => {
            let only_order = lists_differ_in_order(&outcome);
            let problem = failure(files, test, *outcome);
            let problem = in_order(story, problem.more(" in one order of its tasks"));
            if only_order { problem.note("The order of the tasks decides the order of this list. Compare it sorted.") } else { problem }
        }
        Outcome::With { given, outcome, .. } => failure(files, test, *outcome).first(format!("with {given}")),
        Outcome::Steps { reached, outcome } => {
            let problem = failure(files, test, *outcome);
            let under = reached.last().is_some_and(|last| !last.is_empty());
            let (reached, left) = steps(&test.steps, &reached);
            problem.around(reached, under, left)
        }
        // @spec TEST-015
        Outcome::Told { story, outcome } => story.lines().fold(failure(files, test, *outcome), |problem, line| problem.note(line)),
        Outcome::Unfit => Problem::new(test.span, "no value was found that keeps the rules of what this asks for"),
        Outcome::Differed { got, wanted, .. } if error.is_some() => problem.note(format!("{} failed with {got}", what())).note(format!("expected {wanted}")),
        Outcome::Differed { got, wanted, about } => {
            let (place, code) = about.split_once('\n').unwrap_or_default();
            let Some(span) = files.at(place) else { return problem.note(format!("{} gave {got}", what())).note(format!("expected {wanted}")) };
            let problem = Problem::new(span, "test failed").note(format!("{code} gave {got}")).note(format!("expected {wanted}"));
            let within = span.file == test.span.file && (test.span.start..=test.span.end).contains(&span.start);
            if within { problem } else { problem.note(format!("in the test at {}", files.place(test.span))) }
        }
        Outcome::Worked { gave } => problem.note(format!("{} gave {gave}", what())).note(expected()),
        Outcome::Failed { doing, error: name, words } => {
            let problem = problem.note(format!("{doing} gave back {name}: {}", words.replace('\n', " ")));
            if error.is_some() { problem.note(expected()) } else { problem }
        }
        // @spec ACCESS-016
        Outcome::Exited { code, words } => {
            let what = what();
            let words = if words.is_empty() { String::new() } else { format!(": {}", words.replace('\n', " ")) };
            let problem = problem.note(format!("{what} ended the program with {code}{words}"));
            if let TestKind::Exits { .. } = test.kind { problem.note(expected()) } else { problem }
        }
        Outcome::Answered { line, got, wanted } => {
            problem.note(format!("after {} it showed {}", quote(&line), quote(&got))).note(format!("expected {}", quote(&wanted)))
        }
        Outcome::Missing { line, shown, bug } => {
            let problem = problem.note(format!("{line} is not on the screen")).note(format!("it shows: {shown}"));
            if bug.is_empty() { problem } else { problem.note(format!("a step met a bug: {bug}")) }
        }
        Outcome::Stopped(why) => {
            let problem = Problem::new(test.span, "this test stopped before it finished");
            if why.is_empty() { problem } else { problem.note(why) }
        }
        // @spec TESTLIB-010
        Outcome::Changed { name, got, saved } => {
            let problem = problem.note(format!("{name} is not as it was saved:"));
            let problem = crate::tool::saved::differences(&saved, &got).into_iter().fold(problem, |problem, line| problem.note(format!("  {line}")));
            problem.note(format!("if it should be: lidra test {} --save {name}", files.0[1].name))
        }
        Outcome::Passed | Outcome::Broke(_) | Outcome::Noted(_) | Outcome::Learned(_) | Outcome::Stuck => problem,
    }
}

/// The steps that a failed test started, each with how it went, and those it did not.
// @spec TEST-014
fn steps(own: &[String], reached: &[String]) -> (Vec<String>, Vec<String>) {
    let mut lines = Vec::new();
    let mut left = own;
    for (at, words) in reached.iter().enumerate().filter(|(_, words)| !words.is_empty()) {
        lines.push(format!("{:<8}  {words}", if at + 1 == reached.len() { "failed" } else { "ok" }));
        // The others are of functions that this test calls.
        if left.first() == Some(words) {
            left = &left[1..];
        }
    }
    (lines, left.iter().map(|words| format!("not run   {words}")).collect())
}
