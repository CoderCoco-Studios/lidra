//! Turns C into programs with Clang, and runs the ones that hold tests.

use crate::compiler::output::llvm::ready::{HOLD, HOLD_MUSL};
use crate::compiler::output::Program;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// A folder for C files and programs, removed when it is no longer needed.
// @spec TOOL-006
pub struct Workshop(pub PathBuf, pub Vec<String>);

/// Which of the two matters more.
#[derive(Clone, Copy, PartialEq)]
pub enum Speed {
    OfTheBuild,
    OfTheProgram,
}

impl Workshop {
    /// Every program made in it is built with these, such as C libraries.
    pub fn new(linked: Vec<String>) -> Result<Workshop, String> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_nanos());
        let path = std::env::temp_dir().join(format!("lidra-{}-{now}", std::process::id()));
        #[cfg(windows)]
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        // This fails if the folder exists, so nobody else can have prepared it.
        builder.create(&path).map_err(|why| format!("Lidra could not make a temporary folder, {}: {why}", path.display()))?;
        Ok(Workshop(path, linked))
    }

    /// Compiles C, and gives the path of the program.
    // @spec TOOL-021, TOOL-023
    /// Builds C into a program: a quick one, or one that is quick to build.
    pub fn compile(&self, name: &str, code: &Program, how: Speed) -> Result<PathBuf, String> {
        let source = self.0.join(format!("{name}.c"));
        let program = self.0.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        // Libraries of C, Rust and Go are for Clang, and their programs have a runtime of its making.
        if code.build_inside(&source, &program, how == Speed::OfTheBuild, &self.1)? {
            return Ok(program);
        }
        let source = code.source(&source, clang_for(how), &done)?;
        if let Some(musl) = std::env::var_os(HOLD_MUSL) {
            return hold_static(code, Path::new(&musl), &source, &program, how).map(|()| program);
        }
        let mut clang = clang_for(how);
        clang.arg("-o").arg(&program).args(&source).args(&self.1);
        clang.args(if cfg!(windows) { &["-static", "-lpthread", "-lws2_32", "-lwinhttp", "-Wl,--gc-sections"][..] } else if cfg!(target_os = "linux") { &["-lm", "-ldl", "-Wl,--gc-sections"][..] } else { &["-lm"][..] });
        if cfg!(target_os = "linux") && std::env::var_os(HOLD).is_some() {
            // Such a runtime starts by itself.
            clang.arg("-nostartfiles");
        }
        if let (true, true, Some(ready)) = (cfg!(windows), self.1.is_empty(), &code.ready) {
            ready.hold_link(&clang, &source, &program)?;
        }
        done(clang).map(|()| program)
    }
}

/// Lidra's own C takes a `char` as signed, as it is on x64 and not on ARM64 with Linux or Android.
// @spec LINUX-002
pub const SIGNED: &str = "-fsigned-char";

/// Clang, told how every program is compiled.
fn clang_for(how: Speed) -> Command {
    let mut clang = Command::new("clang");
    if cfg!(all(target_os = "linux", target_arch = "aarch64")) && std::env::var_os(HOLD).is_some() {
        // Clang would call small functions of its own library, to use what newer chips have.
        // @spec LINUX-014
        clang.arg("-mno-outline-atomics");
    }
    if let Some(musl) = std::env::var_os(HOLD_MUSL) {
        clang.arg(format!("--target={}-linux-musl", std::env::consts::ARCH)).args(["-fPIC", "-nostdlibinc", "-isystem"]).arg(PathBuf::from(musl).join("include"));
    }
    clang.args(["-std=c11", SIGNED, if how == Speed::OfTheBuild { "-O0" } else { "-O1" }, "-ffp-contract=off", "-fno-math-errno", "-w"]);
    clang
}

/// Keeps how a static program is linked with its runtime, for the next build of the tool, and links this one.
// @spec LINUX-010
fn hold_static(code: &Program, musl: &Path, source: &[PathBuf], program: &Path, how: Speed) -> Result<(), String> {
    let ready = code.ready.as_ref().ok_or("This runtime cannot be held.")?;
    // The linker takes nothing that is not machine code.
    let object = source[0].with_extension("o");
    let mut clang = clang_for(how);
    clang.arg("-c").arg("-o").arg(&object).arg(&source[0]);
    done(clang)?;
    let parts = [&[object], &source[1..]].concat();
    done(ready.hold_static(&musl.join("lib"), &parts, program)?)
}

fn done(mut clang: Command) -> Result<(), String> {
    let done = clang.output().map_err(|why| no_clang(&why))?;
    if done.status.success() {
        return Ok(());
    }
    Err(format!("Clang could not build this. That is a fault in Lidra or its setup, not in your file.\n{}", String::from_utf8_lossy(&done.stderr).trim_end()))
}

/// Why Clang did not start.
pub fn no_clang(why: &io::Error) -> String {
    match why.kind() {
        ErrorKind::NotFound => format!("Lidra needs Clang, and it is not installed.\n  try: {INSTALL_CLANG}"),
        _ => format!("Lidra could not start Clang: {why}"),
    }
}

impl Drop for Workshop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub const INSTALL_CLANG: &str = if cfg!(target_os = "macos") {
    "xcode-select --install"
} else if cfg!(windows) {
    "winget install MartinStorsjo.LLVM-MinGW.UCRT"
} else {
    "sudo apt install clang (or your system's own installer)"
};

/// Whether a debugger watches this tool, and so the programs it starts, whose files it reads.
pub fn debugged() -> bool {
    let told = fs::read_to_string("/proc/self/status").unwrap_or_default();
    told.lines().any(|line| line.strip_prefix("TracerPid:").is_some_and(|by| by.trim() != "0"))
}

/// Runs a program in the terminal, and gives its exit code.
// @spec TOOL-002, TOOL-017
pub fn run(workshop: Workshop, program: &Path, words: &[String], layer: Option<&str>) -> Result<u8, String> {
    let cannot = |why: io::Error| format!("Lidra could not run the program it built: {why}");
    // @spec TERM-003
    // @spec AGENT-006
    let mark = std::env::var_os(crate::shared::names::STARTED);
    if let Some(mark) = &mark {
        let _ = fs::write(mark, "");
    }
    let mut child = Command::new(program).env_remove(crate::shared::names::STARTED).envs(mark.map(|_| ("LIDRA_BY_LINE", "1"))).args(words).envs(layer.map(|layer| ("LIDRA_ON", layer))).spawn().map_err(cannot)?;
    // Unix keeps a running program after its file is gone, so clean up now, in
    // case the program is stopped with Ctrl-C and takes this tool with it.
    // @spec LLVM-030
    let kept = if cfg!(unix) && !debugged() { drop(workshop); None } else { Some(workshop) };
    let status = child.wait().map_err(cannot)?;
    drop(kept);
    Ok(status.code().map_or(1, |code| u8::try_from(code).unwrap_or(1)))
}

/// Runs a program of Lidra's own making, and gives what it prints.
pub fn output(program: &Path) -> Result<String, String> {
    let done = Command::new(program).output().map_err(|why| format!("Lidra could not run a program it built: {why}"))?;
    if !done.status.success() {
        return Err(format!("Lidra could not work out the program's consts: {}", String::from_utf8_lossy(&done.stderr).trim_end()));
    }
    String::from_utf8(done.stdout).map_err(|why| format!("Lidra could not read what a program it built printed: {why}"))
}

pub enum Outcome {
    Passed,
    /// Two values that should be the same are not. If this is not the end of a short
    /// test, `about` has the place of the code that gave the first, and then that code.
    Differed { got: String, wanted: String, about: String },
    /// An error nobody expected.
    Failed { doing: String, error: String, words: String },
    /// The program was ended with this exit code and these words.
    Exited { code: String, words: String },
    /// No error, where one was expected.
    Worked { gave: String },
    /// An app's answer to a line is not the one expected.
    Answered { line: String, got: String, wanted: String },
    /// A line is not on the screen, which shows others, and what bug a step met if any did.
    Missing { line: String, shown: String, bug: String },
    /// How a test that tries many values ended for the simplest that fail, and the number
    /// they came from unless it is the usual one.
    With { given: String, seed: String, outcome: Box<Outcome> },
    /// How a test ended that had started these steps. An empty one says that the one
    /// before it was over.
    Steps { reached: Vec<String>, outcome: Box<Outcome> },
    /// How a test ended that had started whole programs, and what those showed, a fact to
    /// a line.
    Told { story: String, outcome: Box<Outcome> },
    /// What followed in an order of the test's tasks that is not the usual one: the
    /// order's number, and what each task did.
    Ordered { number: String, story: String, outcome: Box<Outcome> },
    /// What the tool asked for: what a real service was asked and said, as JSON, or the
    /// new text of a saved result.
    Noted(String),
    /// What the tool remembers of a test that passed: its number, and the places it came
    /// to or whether it tried every order of its tasks.
    Learned(String),
    /// What a test gives is not what was saved.
    Changed { name: String, got: String, saved: String },
    /// The test was still running when its time was up.
    Stuck,
    /// No values were found that keep the rules of their types.
    Unfit,
    /// A value known while building breaks the rule at this place among its type's.
    Broke(usize),
    /// The test's program ended before the test did, with these last words.
    Stopped(String),
}

/// Runs a program made of tests on every processor, and gives each test's outcome.
// @spec LANG-042, TOOL-012, TOOL-015, TOOL-018
/// What comes from other languages where the types are not sure is noted in `saw`.
pub fn run_tests(program: &Path, count: usize, saw: &Path, how: &How) -> Result<(Vec<Outcome>, Vec<String>), String> {
    // What a real service is told has an order.
    let step = if how.alone || how.record.is_some() { 1 } else { std::thread::available_parallelism().map_or(1, usize::from).min(count) };
    run_all(program, step, count, saw, how)
}

/// What a program of tests is told beside the tests to run.
#[derive(Clone, Default)]
pub struct How {
    /// Whether to give what tests came to, and how many orders of their tasks they tried.
    pub learn: bool,
    /// The recording whose real service answers.
    pub record: Option<String>,
    /// The saved result to tell the tool, in place of comparing with it.
    pub save: Option<String>,
    /// How many values each `for any` tries, and the number they start from.
    pub tries: Option<u64>,
    pub seed: Option<u64>,
    /// How many orders of its tasks each test tries, the number they start from, and the
    /// only one to try.
    pub orders: Option<u64>,
    pub orders_from: Option<u64>,
    pub order: Option<u64>,
    /// Whether to end at the first test that does not pass.
    pub first: bool,
    /// Whether tests run one after the other.
    pub alone: bool,
    /// How many seconds a test may take.
    pub limit: u64,
    /// The folder for what is found out about libraries that are watched.
    pub watched: Option<PathBuf>,
    /// The program that runs the tests, and its first words, where they do not run by themselves.
    pub host: Vec<String>,
}

impl How {
    /// Each name in the environment that only the tool sets.
    // @spec TEST-041, RACE-006, RACE-010, TESTLIB-011, TESTLIB-042, TESTLIB-044
    fn tells(&self) -> [(&'static str, Option<String>); 9] {
        let number = |number: Option<u64>| number.map(|number| number.to_string());
        [("LIDRA_RECORD", self.record.clone()), ("LIDRA_SAVE", self.save.clone()), ("LIDRA_TRIES", number(self.tries)), ("LIDRA_SEED", number(self.seed)), ("LIDRA_LIMIT", number(Some(self.limit))), ("LIDRA_ORDERS", number(self.orders)), ("LIDRA_ORDERS_FROM", number(self.orders_from)), ("LIDRA_ORDER", number(self.order)), ("LIDRA_WATCHED", self.watched.as_ref().map(|folder| folder.display().to_string()))]
    }
}

/// Runs each test while the libraries it uses are watched for data races, and gives what
/// was found, with the number of the test and the name that stands for the library. How the
/// tests end is known already.
// @spec RACE-020, RACE-021
pub fn run_watched(program: &Path, count: usize, how: &How) -> Result<Vec<(usize, String, String)>, String> {
    let folder = program.with_extension("watched");
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || -> Result<Vec<(usize, String, String)>, String> {
        let mut found = Vec::new();
        loop {
            let number = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if number >= count {
                return Ok(found);
            }
            let folder = folder.join(number.to_string());
            let cannot = |why: io::Error| format!("Lidra could not use {}: {why}", folder.display());
            fs::create_dir_all(&folder).map_err(cannot)?;
            let how = How { watched: Some(folder.clone()), ..how.clone() };
            run_share(program, number, count, count, &folder.join("saw"), &how)?;
            for entry in fs::read_dir(&folder).map_err(cannot)? {
                let path = entry.map_err(cannot)?.path();
                let of = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                found.push((number, of, String::from_utf8_lossy(&fs::read(&path).map_err(cannot)?).into_owned()));
            }
        }
    };
    let workers = std::thread::available_parallelism().map_or(1, usize::from).min(count);
    let shares: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        workers.into_iter().map(|worker| worker.join().expect("a worker does not panic")).collect()
    });
    let mut found = shares.into_iter().collect::<Result<Vec<_>, _>>()?.concat();
    found.sort();
    Ok(found)
}

type Shares = Vec<Result<(Vec<(usize, Outcome)>, Vec<String>), String>>;

fn run_all(program: &Path, step: usize, count: usize, saw: &Path, how: &How) -> Result<(Vec<Outcome>, Vec<String>), String> {
    let shares: Shares = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..step).map(|first| scope.spawn(move || run_share(program, first, step, count, saw, how))).collect();
        workers.into_iter().map(|worker| worker.join().expect("a worker does not panic")).collect()
    });
    let (mut outcomes, mut recorded) = (Vec::new(), Vec::new());
    for share in shares {
        let (more, told) = share?;
        outcomes.extend(more);
        recorded.extend(told);
    }
    outcomes.sort_by_key(|(number, _)| *number);
    Ok((outcomes.into_iter().map(|(_, outcome)| outcome).collect(), recorded))
}

fn run_share(program: &Path, first: usize, step: usize, count: usize, saw: &Path, how: &How) -> Result<(Vec<(usize, Outcome)>, Vec<String>), String> {
    let (mut outcomes, mut recorded) = (Vec::new(), Vec::new());
    let mut next = first;
    while next < count {
        let mut command = Command::new(how.host.first().map_or(program, Path::new));
        if let [_, words @ ..] = how.host.as_slice() {
            command.args(words).arg(program).arg(how.limit.to_string());
        }
        for (name, value) in how.tells() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let done = command
            .args([next.to_string(), step.to_string()])
            .env("LIDRA_SAW", saw)
            .output()
            .map_err(|why| format!("Lidra could not run the tests it built: {why}"))?;
        let mut said = done.stdout.as_slice();
        let mut with = None;
        let mut steps = Vec::new();
        let mut told = None;
        let before = next;
        let mut ordered: Option<(String, String)> = None;
        let whole = |with: &mut Option<(String, String)>, steps: &mut Vec<String>, told: &mut Option<String>, outcome: Outcome| {
            let reached = std::mem::take(steps);
            let outcome = match told.take() {
                Some(story) => Outcome::Told { story, outcome: Box::new(outcome) },
                None => outcome,
            };
            let outcome = if reached.is_empty() || outcome.passed() { outcome } else { Outcome::Steps { reached, outcome: Box::new(outcome) } };
            match with.take() {
                Some((given, seed)) => Outcome::With { given, seed, outcome: Box::new(outcome) },
                None => outcome,
            }
        };
        while let Some((outcome, rest)) = one_outcome(said, next) {
            if let Outcome::With { given, seed, .. } = outcome {
                with = Some((given, seed));
                said = rest;
                continue;
            }
            if let Outcome::Steps { reached, .. } = outcome {
                steps.extend(reached);
                said = rest;
                continue;
            }
            if let Outcome::Told { story, .. } = outcome {
                told = Some(told.unwrap_or_default() + story.as_str());
                said = rest;
                continue;
            }
            if let Outcome::Ordered { number, story, .. } = outcome {
                ordered = Some((number, story));
                said = rest;
                continue;
            }
            if let Outcome::Noted(told) = outcome {
                recorded.push(told);
                said = rest;
                continue;
            }
            if let Outcome::Learned(told) = outcome {
                recorded.extend(how.learn.then_some(told));
                said = rest;
                continue;
            }
            let outcome = whole(&mut with, &mut steps, &mut told, outcome);
            outcomes.push((next, in_order(ordered.take(), outcome)));
            next += step;
            said = rest;
        }
        // A test that stops takes its program with it, so start again after it. One that
        // has said how it ended leaves with a number of its own.
        if next < count && (done.status.code() != Some(77) || next == before) {
            let stopped = Outcome::Stopped(String::from_utf8_lossy(&done.stderr).trim_end().to_string());
            let stopped = whole(&mut with, &mut steps, &mut told, stopped);
            outcomes.push((next, in_order(ordered.take(), stopped)));
            next += step;
        }
        if how.first && outcomes.iter().any(|(_, outcome)| !outcome.passed()) {
            break;
        }
    }
    Ok((outcomes, recorded))
}

/// How a test ended in one order of its tasks, if it was not the usual one.
fn in_order(ordered: Option<(String, String)>, outcome: Outcome) -> Outcome {
    match ordered {
        Some((number, story)) => Outcome::Ordered { number, story, outcome: Box::new(outcome) },
        None => outcome,
    }
}

/// Reads what `tell` in the test program wrote about one test.
fn one_outcome(said: &[u8], number: usize) -> Option<(Outcome, &[u8])> {
    let end = said.iter().position(|byte| *byte == b'\n')?;
    let line = std::str::from_utf8(&said[..end]).ok()?.strip_prefix(&format!("{number} "))?;
    let mut rest = &said[end + 1..];
    let mut parts = line.split(' ');
    let what = parts.next()?;
    let mut text = || {
        let (text, after) = rest.split_at_checked(parts.next()?.parse().ok()?)?;
        rest = after;
        Some(String::from_utf8_lossy(text).into_owned())
    };
    let (a, b, c) = (text()?, text()?, text()?);
    let outcome = match what {
        "passed" => Outcome::Passed,
        "differed" => Outcome::Differed { got: a, wanted: b, about: c },
        "failed" => Outcome::Failed { doing: a, error: b, words: c },
        "exited" => Outcome::Exited { code: a, words: b },
        "worked" => Outcome::Worked { gave: a },
        "answered" => Outcome::Answered { line: a, got: b, wanted: c },
        "missing" => Outcome::Missing { line: a, shown: b, bug: c },
        "with" => Outcome::With { given: a, seed: b, outcome: Box::new(Outcome::Unfit) },
        "step" => Outcome::Steps { reached: vec![a], outcome: Box::new(Outcome::Unfit) },
        "story" => Outcome::Told { story: a, outcome: Box::new(Outcome::Unfit) },
        "recorded" | "saved" | "speed" => Outcome::Noted(a),
        "seen" => Outcome::Learned(format!("{number} seen{a}")),
        "orders" => Outcome::Learned(format!("{number} {a}")),
        "order" => Outcome::Ordered { number: a, story: b, outcome: Box::new(Outcome::Unfit) },
        "changed" => Outcome::Changed { name: a, got: b, saved: c },
        "stuck" => Outcome::Stuck,
        "unfit" => Outcome::Unfit,
        "broke" => Outcome::Broke(a.parse().ok()?),
        _ => return None,
    };
    Some((outcome, rest))
}
