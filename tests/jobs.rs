//! Slow work beside a screen or a terminal: docs/intent/screens.

mod common;
use common::*;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// An app that asks for something slow. What follows starts on line 43.
const ASKER: &str = "app Try \"Try something.\"
  state wanted: List<Text> = []
  state got: List<Text> = []

error Refused \"That was refused.\"

action ask(words: Text) { wanted = wanted.add(words) }

action leave() { wanted = [] }

action answered(words: Text) fails Refused {
  if words == \"no\" { fail Refused }
  got = got.add(words)
}

fn jobs(now: Try) -> List<Text> { now.wanted }

view Front(now: Try) {
  Page(title: \"Asker\") {
    Words(now.got.join(\" \"))
    Button(label: \"Ask\", press: ask(\"milk\"))
    Button(label: \"Ask no\", press: ask(\"no\"))
    Button(label: \"Ask bug\", press: ask(\"bug\"))
    Button(label: \"Leave\", press: leave())
  }
}

fn slowly(job: Text, clock: system.Clock) -> Action {
  clock.wait(5.seconds)
  if job == \"bug\" { bug \"no such job\" }
  answered(job)
}
";

const WAITS: &str = "
fn main(screen: system.Screen, clock: system.Clock) {
  screen.run(Front, jobs, work: fn(job) { slowly(job, clock) })
}

";

const TICKS: &str = "
fn main(screen: system.Screen, clock: system.Clock) {
  screen.run(Front, jobs, work: fn(job, tell) {
    for _ in 1 to 10 {
      tell(answered(\"tick\"))
      clock.wait(20.seconds)
    }
    answered(job)
  })
}

";

fn asker_passes(main: &str, code: &str) {
    whole_file_passes(&format!("{ASKER}{main}{code}"));
}

fn asker_problems(main: &str) -> String {
    whole_file_problems(&format!("{ASKER}{main}"))
}

// @spec VIEW-061, VIEW-062, VIEW-074
#[test]
fn an_action_of_a_job_runs_before_the_next_step() {
    asker_passes(WAITS, "test doing [Press(\"Ask\")] shows [\"Asker\", \"milk\"]\n");
    asker_passes(WAITS, "test doing [Press(\"Ask no\")] shows [\"That was refused.\", \"\"]\ntest doing [Press(\"Ask no\"), Press(\"Ask\")] shows [\"milk\"]\n");
}

// @spec VIEW-063, VIEW-064
#[test]
fn a_job_runs_once_while_it_stays_on_the_list() {
    // Two jobs that end at one time may answer in either order.
    asker_passes(
        WAITS,
        "test doing [Press(\"Ask\"), Press(\"Ask\"), Press(\"Ask no\")] shows [\"milk\"]
test doing [Press(\"Ask\"), Press(\"Leave\"), Press(\"Ask\")] shows [\"milk milk\"]
test {
  const screen = system.Screen.mock(steps: [])
  const clock = system.Clock.mock()
  screen.run(Front, start: Try(wanted: [\"a\", \"b\", \"a\"]), jobs, work: fn(job) { slowly(job, clock) })
  screen.read().take(2) == [\"Asker\", \"a b\"] or screen.read().take(2) == [\"Asker\", \"b a\"]
}
",
    );
}

// @spec VIEW-065
#[test]
fn a_bug_in_a_job_ends_only_the_job() {
    asker_passes(WAITS, "test doing [Press(\"Ask bug\"), Press(\"Ask\")] shows [\"milk\"]\n");
}

// @spec VIEW-067, VIEW-068, VIEW-074
#[test]
fn a_job_can_tell_more_than_once() {
    // Between two steps a minute goes by for work that still waits.
    asker_passes(
        TICKS,
        "test doing [Press(\"Ask\")] shows [\"tick tick tick tick\"]
test doing [Press(\"Ask\"), Press(\"Ask no\")] shows [\"tick tick tick tick tick tick tick tick tick tick tick\"]
test doing [Press(\"Ask\"), Press(\"Leave\")] shows [\"tick tick tick tick\"]
test doing [Press(\"Ask\"), Press(\"Leave\"), Press(\"Ask no\"), Press(\"Leave\")] shows [\"tick tick tick tick tick tick tick tick\"]
",
    );
}

// @spec VIEW-061, VIEW-075, TOG-021
#[test]
fn a_job_that_leaves_the_list_is_stopped() {
    asker_passes(
        "",
        "
fn noted(job: Text, clock: system.Clock, files: system.Files) fails FileError {
  try with writer = files.create(\"{job}.txt\") {
    try writer.write(\"begun\")
    clock.wait(300.seconds)
    try writer.write(\", ended\")
  }
}

fn done(job: Text, clock: system.Clock, files: system.Files) -> Action {
  match noted(job, clock, files) { FileError => {} }
  answered(job)
}

test {
  const files = system.Files.mock([:])
  const clock = system.Clock.mock()
  const screen = system.Screen.mock(steps: [Press(\"Ask\"), Press(\"Leave\"), Press(\"Ask no\")])
  screen.run(Front, jobs, work: fn(job) { done(job, clock, files) })
  const milk = try files.read_text(\"milk.txt\")
  const no = try files.read_text(\"no.txt\")
  [milk, no] == [\"begun\", \"begun\"]
}
",
    );
}

// @spec VIEW-060
#[test]
fn jobs_and_work_fit_the_app() {
    let run = |given: &str| asker_problems(&format!("\nfn main(screen: system.Screen) {{\n  screen.run(Front, {given})\n}}\nfn show_size(now: Try) -> Int {{ now.got.count }}\nfn sizes(_: Try) -> List<Float> {{ [1.5] }}\n"));
    has(&run("jobs"), "35: jobs and work go together, and this run is given no work");
    has(&run("work: fn(_) { leave() }"), "35: jobs and work go together, and this run is given no jobs");
    has(&run("jobs: show_size, work: fn(_) { leave() }"), "35: run needs a function that takes the app and gives a List of what to do now for jobs, and show_size is not one");
    has(&run("jobs, work: show_size"), "35: run needs a function that takes an item of jobs and gives an Action for work, and show_size is not one");
    has(&run("jobs: sizes, work: fn(_) { leave() }"), "35: jobs tells its items apart, so they need ==, and a Float has none");
    let fails = "\nfn odd(_: Text) -> Action fails Refused { fail Refused }\nfn main(screen: system.Screen) {\n  screen.run(Front, jobs, work: odd)\n}\n";
    has(&asker_problems(fails), "36: run needs a function that takes an item of jobs and gives an Action for work, and odd is not one");
}

const SPOKEN: &str = "
fn read(line: Text) -> Action { if line == \"leave\" { leave() } else { ask(line) } }

fn show(now: Try) -> Text { \"{now.wanted.count} {shown(now)}\" }

fn shown(now: Try) -> Text { now.got.join(\"-\") }

fn main(terminal: system.Terminal, clock: system.Clock) {
  terminal.run(read, show, jobs, work: fn(job, tell) {
    clock.wait(0.1.seconds)
    if job == \"twice\" { tell(answered(\"once\")) }
    answered(job)
  })
}
";

// @spec VIEW-066
#[test]
fn a_terminal_has_jobs_too() {
    asker_passes(
        SPOKEN,
        "test typing [\"milk\", \"no\", \"twice\", \"\", \"leave\"] shows [\"1 \\n1 milk\", \"2 milk\\nThat was refused.\", \"3 milk\\n3 milk-once\\n3 milk-once-twice\", \"\", \"0 milk-once-twice\"]\n",
    );
}

// @spec VIEW-066, VIEW-062
#[test]
fn a_real_terminal_goes_on_while_a_job_runs() {
    let folder = Folder::with("try.lid", format!("{ASKER}{SPOKEN}"));
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}", built.err);
    let mut child = Command::new(folder.0.join("try")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut typed = child.stdin.take().unwrap();
    let mut said = BufReader::new(child.stdout.take().unwrap()).lines().map(|line| line.unwrap());
    typed.write_all(b"milk\ntwice\n").unwrap();
    let first: Vec<String> = said.by_ref().take(5).collect();
    assert_eq!(first[..2], ["1 ", "2 "]);
    assert!(first[4].contains("milk") && first[4].contains("once-") && first[4].contains("twice"), "{first:?}");
    typed.write_all(b"leave\n").unwrap();
    assert!(said.next().unwrap().starts_with("0 "));
    drop(typed);
    assert_eq!(said.next(), None);
    assert!(child.wait().unwrap().success());
}
