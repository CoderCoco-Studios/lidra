//! What may follow `lidra check`, `lidra test` and `lidra cover`.

use crate::Stop;

/// How to run a program's tests.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    /// Every test, whether or not it is known to pass.
    pub all: bool,
    /// Only the tests of a rule with this name, or with these words on their first line.
    pub words: Option<String>,
    /// How many values each `for any` tries, and the number they start from.
    pub tries: Option<u64>,
    pub seed: Option<u64>,
    /// How many seconds a test may take.
    pub limit: Option<u64>,
    /// Where to write a report for a build server.
    pub junit: Option<String>,
    /// The saved result to write anew.
    pub save: Option<String>,
    pub watch: bool,
    /// Whether to look for races: many new orders of a test's tasks, and libraries that
    /// are watched. How many orders, and the only one to try.
    pub race: bool,
    /// Whether to run them as WebAssembly too.
    pub wasm: bool,
    pub orders: Option<u64>,
    pub order: Option<u64>,
    /// The least share of lines and of branches that tests must run, in percents.
    pub lines: Option<u64>,
    pub branches: Option<u64>,
    /// Whether to report only what differs from the main branch.
    pub changed: bool,
    /// Whether to write the report as a page, and the file to write for other tools.
    pub page: bool,
    /// Whether to break the code to see if tests notice.
    pub breaks: bool,
    pub lcov: Option<String>,
}

impl Options {
    // @spec TOOL-032, TESTLIB-011, TESTLIB-040, TESTLIB-041, TESTLIB-042, TESTLIB-043, TESTLIB-044, RACE-006, RACE-010, COVER-022, COVER-023, COVER-024, COVER-032
    /// Reads what follows the command: the file, and how to test it. Gives nothing if
    /// some of it is unknown.
    pub fn read<'a>(command: &str, args: &'a [String]) -> Result<Option<(&'a str, Options)>, Stop> {
        let test = command == "test";
        let mut options = Options::default();
        let mut words: Vec<&str> = Vec::new();
        let mut file = None;
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            if arg == "--all" && command != "cover" {
                options.all = true;
                continue;
            }
            if !arg.starts_with("--") {
                match file {
                    None => file = Some(arg.as_str()),
                    Some(_) if test => words.push(arg),
                    Some(_) => return Ok(None),
                }
                continue;
            }
            if command == "cover" {
                match arg.as_str() {
                    "--changed" => options.changed = true,
                    "--page" => options.page = true,
                    "--break" => options.breaks = true,
                    "--all" => options.all = true,
                    "--lcov" => options.lcov = Some(args.next().filter(|value| !value.starts_with("--")).ok_or("--lcov takes the name of a file to write.".to_string())?.clone()),
                    _ => return Ok(None),
                }
                continue;
            }
            if !test {
                return Ok(None);
            }
            if arg == "--race" {
                options.race = true;
                continue;
            }
            // @spec WASM-012
            if arg == "--wasm" {
                options.wasm = true;
                continue;
            }
            if arg == "--watch" {
                options.watch = true;
                continue;
            }
            let mut value = |what: &str| args.next().filter(|value| !value.starts_with("--")).cloned().ok_or(format!("{arg} takes {what}."));
            let number = |value: &str| value.replace('_', "").parse::<u64>().ok().filter(|number| *number < 1 << 62).ok_or(format!("{arg} takes a number, and this is {value}."));
            let share = |value: &str| number(value.trim_end_matches('%')).ok().filter(|share| *share <= 100).ok_or(format!("{arg} takes a share from 0 to 100, and this is {value}."));
            match arg.as_str() {
                "--lines" => options.lines = Some(share(&value("a share such as 90")?)?),
                "--branches" => options.branches = Some(share(&value("a share such as 80")?)?),
                "--tries" => options.tries = Some(number(&value("a number")?)?),
                "--orders" => options.orders = Some(number(&value("a number")?)?),
                "--order" => options.order = Some(number(&value("a number")?)?),
                "--seed" => options.seed = Some(number(&value("a number")?)?),
                "--limit" => options.limit = Some(seconds(&value("a time such as 60.seconds")?)?),
                "--junit" => options.junit = Some(value("the name of a file to write")?),
                "--save" => options.save = Some(value("the name of a saved result")?),
                _ => return Ok(None),
            }
        }
        // With `lidra cover` it is about the lines to break, and tests are not run anew.
        if command == "cover" && options.all && !options.breaks {
            return Ok(None);
        }
        options.words = Some(words.join(" ")).filter(|words| !words.is_empty());
        if options.words.is_some() && (options.lines.is_some() || options.branches.is_some()) {
            return Err("--lines and --branches ask about all tests, so name no test beside them.".to_string().into());
        }
        Ok(file.map(|file| (file, options)))
    }

    /// Whether each `for any` tries other values than it does by itself.
    pub fn other_values(&self) -> bool {
        self.tries.is_some() || self.seed.is_some()
    }

    /// Whether tests try other orders of their tasks than they do by themselves.
    // @spec RACE-006, RACE-010
    pub fn other_orders(&self) -> bool {
        self.race || self.orders.is_some() || self.order.is_some()
    }
}

fn seconds(written: &str) -> Result<u64, String> {
    let (number, unit) = written.split_once('.').unwrap_or((written, "seconds"));
    let by = match unit {
        "second" | "seconds" => 1,
        "minute" | "minutes" => 60,
        _ => 0,
    };
    number.parse::<u64>().ok().map(|number| number.saturating_mul(by)).filter(|seconds| (1..=86400).contains(seconds)).ok_or(format!("--limit takes a time such as 60.seconds, and this is {written}."))
}
