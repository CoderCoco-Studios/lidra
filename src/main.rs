//! `lidra` checks, runs and builds programs written in Lidra.
//! Its design is in docs/intent/tool, and the language's in docs/intent/language.

mod compiler;
mod languages;
mod shared;
mod tool;

use languages::imports::packages;
use std::io::Write;
use std::process::ExitCode;
use tool::command::lidra;

/// What every program can use, written in Lidra.
const LIBRARY: &str = concat!(include_str!("library/core.lid"), include_str!("library/screens.lid"), include_str!("library/agents.lid"));

/// Why the tool stopped before it finished.
pub enum Stop {
    /// The Lidra file has problems, already written out.
    Problems(String),
    /// The tool itself could not work.
    Cannot(String),
}

impl From<String> for Stop {
    fn from(why: String) -> Stop {
        Stop::Cannot(why + "\n")
    }
}

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    if words.next().is_some_and(|word| word == compiler::output::llvm::inside::COMMAND) {
        return ExitCode::from(compiler::output::llvm::inside::work(&words.collect::<Vec<_>>()));
    }
    // Calls can be nested as deeply as a file is long, so allow for it.
    let worker = std::thread::Builder::new().stack_size(512 << 20).spawn(|| {
        let args: Vec<String> = std::env::args_os().skip(1).map(|arg| arg.to_string_lossy().into_owned()).collect();
        if let Some(untested) = packages::untested() {
            eprintln!("{untested}");
        }
        lidra(&args)
    });
    match worker.map(|worker| worker.join()) {
        Ok(Ok(Ok(code))) => ExitCode::from(code),
        Ok(Ok(Err(Stop::Problems(problems)))) => {
            eprint!("{problems}");
            ExitCode::from(1)
        }
        Ok(Ok(Err(Stop::Cannot(why)))) => {
            eprint!("{why}");
            ExitCode::from(2)
        }
        // A panic has already said what went wrong.
        Ok(Err(_)) => ExitCode::from(2),
        Err(why) => {
            eprintln!("Lidra could not start: {why}");
            ExitCode::from(2)
        }
    }
}

/// How the name of a file of tests ends.
const TESTS: &str = ".tests.lid";

/// The file of tests that a program's file may have beside it.
fn tests_beside(path: &str) -> String {
    format!("{}{TESTS}", path.strip_suffix(".lid").unwrap_or(path))
}

/// Prints a line. Nobody may be listening, and that is not a problem.
fn say(line: &str) {
    let _ = writeln!(std::io::stdout(), "{line}");
}
