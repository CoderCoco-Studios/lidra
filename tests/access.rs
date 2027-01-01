//! What a program may touch, and how it ends: docs/intent/access.

mod common;
use common::*;

const KINDS: [&str; 9] = ["Terminal", "Screen", "Files", "Network", "Clock", "Random", "Settings", "Programs", "Agents"];

// @spec ACCESS-001
#[test]
fn every_access_is_written_with_system() {
    for kind in KINDS {
        passes(&format!("fn a(it: system.{kind}, more: Option<system.{kind}>) -> Int {{\n  if more is Some(other) {{ b(other) }} else {{ b(it) }}\n}}\nfn b(_: system.{kind}) -> Int {{ 1 }}"));
    }
    passes(
        "fn a(files: system.Files) -> Text fails NoSuchFile, FileError {\n  try files.read_text(\"a\")\n}\n\
         test a(system.Files.mock([\"a\": \"b\"])) == \"b\"",
    );
    assert_eq!(printed("fn main(terminal: system.Terminal) {\n  terminal.print(\"Hi\")\n}"), "Hi\n");
}

// @spec ACCESS-002
#[test]
fn rejects_an_access_without_system() {
    for kind in KINDS {
        let found = problems(&format!("fn a(it: {kind}) -> Int {{ 1 }}"));
        has(&found, &format!("3: {kind} comes from system, and is written with it"));
        has(&found, &format!("  try: system.{kind}"));
    }
    let found = problems("fn a(files: system.Files) -> Int { 1 }\ntest a(Files.mock()) == 1");
    has(&found, "4: Files comes from system, and is written with it");
    has(&found, "  try: system.Files");
    has(&problems("fn a(files: system.File) -> Int { 1 }"), "3: system has no File");
    has(&problems("fn a(files: system.File) -> Int { 1 }"), "  try: system.Files");
    has(&problems("fn a() -> Int { system.now() }"), "3: system has no now");
    has(&problems("fn a() -> Text { system.Files }"), "3: system.Files is a kind of access, and only main is given one");
}

// @spec ACCESS-002
#[test]
fn a_program_may_have_a_type_named_like_an_access() {
    passes(
        "type Clock { ticks: Int }\n\
         fn a(clock: Clock, real: system.Clock) -> Int {\n  if clock.ticks > 5 { real.wait(Duration(1)) }\n  clock.ticks\n}\n\
         test a(clock: Clock(3), real: system.Clock.mock()) == 3",
    );
}

// @spec ACCESS-003
#[test]
fn nothing_of_a_program_is_called_system() {
    let says = "system is where access comes from, so nothing else is called that";
    has(&problems("const system = \"a\""), &format!("3: {says}"));
    has(&problems("fn system() -> Int { 1 }"), &format!("3: {says}"));
    has(&problems("fn a(system: Int) -> Int { system }"), &format!("3: {says}"));
    has(&problems("fn a() -> Int {\n  const system = 1\n  system\n}"), &format!("4: {says}"));
    passes("fn a(settings: system.Settings) -> Bool { settings.system == Linux }\ntest a(system.Settings.mock())");
}

// @spec ACCESS-004
#[test]
fn main_is_told_every_access() {
    let found = problems("fn main(count: Int) { }");
    has(&found, "3: main asks for what the program may touch, and an Int is not that");
    has(&found, "  system has Terminal, Screen, Files, Network, Clock, Random, Settings, Programs and Agents");
    has(&problems("fn main(a: system.Files, b: system.Files) { }"), "3: main already asks for a system.Files");
}

// @spec ACCESS-005
#[test]
fn the_guide_lists_what_is_in_system() {
    let ran = Folder::new().lidra(&["guide", "system"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    for kind in KINDS {
        assert!(ran.out.lines().any(|line| line.starts_with(&format!("system.{kind} "))), "no {kind} in:\n{}", ran.out);
    }
    assert!(ran.out.contains("system.exit(code: Int, saying: Text = \"\")"), "{}", ran.out);
    let ran = Folder::new().lidra(&["guide", "system.Files"]);
    assert!(ran.out.contains(".read_text(name: Text)"), "{}", ran.out);
}

// ---- How a program ends ----

const BAD: &str = "error Bad(what: Text) \"{what} is bad.\"\nfn bad(x: Text) -> Text fails Bad {\n  if x == \"x\" { fail Bad(x) }\n  x\n}\n";

fn ran(code: &str) -> Ran {
    Folder::with("try.lid", format!("{TOP}{code}")).lidra(&["run", "try.lid"])
}

// @spec ACCESS-006
#[test]
fn main_handles_every_error() {
    let found = problems(&format!("{BAD}fn main(terminal: system.Terminal) fails Bad {{\n  terminal.print(try bad(\"x\"))\n}}"));
    has(&found, "8: main is the last function, so it lists no errors and handles each one");
    let found = problems(&format!("{BAD}fn main(terminal: system.Terminal) {{\n  terminal.print(bad(\"x\"))\n}}"));
    has(&found, "9: bad(\"x\") can fail with Bad, and main has to handle it");
    has(&found, "    Bad as problem => system.exit(1, saying: problem.message)");
}

// @spec ACCESS-007, ACCESS-008, ACCESS-011
#[test]
fn exit_ends_the_program_with_its_code() {
    let end = ran(&format!(
        "{BAD}fn main(terminal: system.Terminal) exits 3 {{\n  terminal.print(\"Hi\")\n  \
         const said = match bad(\"x\") {{\n    it => it\n    Bad as problem => system.exit(3, saying: problem.message)\n  }}\n  terminal.print(said)\n}}"
    ));
    assert_eq!((end.code, end.out.as_str(), end.err.as_str()), (3, "Hi\n", "x is bad.\n"));
    let end = ran("fn main(terminal: system.Terminal) exits 2 {\n  terminal.print(\"Hi\")\n  system.exit(2)\n}");
    assert_eq!((end.code, end.out.as_str(), end.err.as_str()), (2, "Hi\n", ""));
    let end = ran("fn main(terminal: system.Terminal) exits 0 {\n  if terminal.ask(\"?\") is None { system.exit(0) }\n  terminal.print(\"no\")\n}");
    assert_eq!((end.code, end.out.contains("no")), (0, false));
}

// @spec ACCESS-007
#[test]
fn exit_closes_what_is_open() {
    let folder = Folder::with(
        "try.lid",
        format!(
            "{TOP}fn main(files: system.Files) exits 4, 5 {{\n  match written(files) {{\n    FileError as problem => system.exit(5, saying: problem.message)\n  }}\n}}\n\
             fn written(files: system.Files) fails FileError exits 4 {{\n  try with out = files.create(\"out.txt\") {{\n    try out.write(\"kept\")\n    system.exit(4)\n  }}\n}}"
        ),
    );
    let end = folder.lidra(&["run", "try.lid"]);
    assert_eq!((end.code, end.err.as_str()), (4, ""));
    assert_eq!(std::fs::read_to_string(folder.0.join("out.txt")).unwrap(), "kept");
}

// @spec ACCESS-008, ACCESS-009
#[test]
fn a_function_lists_every_code_it_can_exit_with() {
    let give = "fn a(x: Int) -> Int exits 2, 10 to 12 {\n  if x == 1 { system.exit(2) }\n  if x == 2 { system.exit(x + 9) }\n  x\n}\n";
    passes(&format!("{give}fn b(x: Int) -> Int exits 2, 10 to 12 {{ a(x) }}\ntest b(3) == 3"));
    let found = problems("fn a() -> Int { system.exit(2) }");
    has(&found, "3: system.exit(2) ends the program with 2, and a does not list it");
    has(&found, "  try: exits 2");
    let found = problems(&format!("{give}fn b(x: Int) -> Int exits 2 {{ a(x) }}"));
    has(&found, "8: a(x) can end the program with 10 to 12, and b does not list it");
    has(&found, "  try: exits 2, 10 to 12");
    let found = problems(&format!("{give}fn b(all: List<Int>) -> List<Int> {{ all.map(a) }}"));
    has(&found, "8: a can end the program with 2 and 10 to 12, and b does not list it");
    let found = problems("fn b(all: List<Int>) -> List<Int> {\n  all.map(fn(x) {\n    if x == 1 { system.exit(6) }\n    x\n  })\n}");
    has(&found, "5: system.exit(6) ends the program with 6, and b does not list it");
    has(&problems("type Pair { a: Int }\nfn a() -> Int exits 2 goal \"x\" { system.exit(2) }"), "4: a goal, rule or choice starts a line of its own");
}

// @spec ACCESS-010
#[test]
fn rejects_a_listed_code_that_never_happens() {
    has(&problems("fn a() -> Int exits 2, 3 { system.exit(2) }"), "3: a lists the exit code 3, but never ends the program with it");
    has(&problems("fn a() -> Int exits 2, 2 { system.exit(2) }"), "3: a lists the exit code 2 twice");
    has(&problems("fn a() -> Int exits 2, 1 to 4 { system.exit(2) }"), "3: a lists the exit code 2 twice");
}

// @spec ACCESS-012, ACCESS-013
#[test]
fn a_code_is_from_0_to_125() {
    has(&problems("fn a() -> Int exits 2 { system.exit(126) }"), "3: an exit code is from 0 to 125, and 126 is not");
    has(&problems("fn a() -> Int exits 200 { system.exit(2) }"), "3: an exit code is from 0 to 125, and 200 is not");
    has(&problems("fn a() -> Int exits 5 to 2 { system.exit(2) }"), "3: this range is empty, because 5 comes after 2");
    let found = problems("fn a(x: Int) -> Int exits 2 { system.exit(x) }");
    has(&found, "3: x is worked out while running, so a lists the range it is in");
    has(&found, "  try: exits 0 to 125");
    let code = |x: &str| format!("const ONE = 1\nfn main(terminal: system.Terminal) exits 1, 3 to 9 {{\n  const x = terminal.printed().count + {x}\n  if x == 50 {{ system.exit(ONE) }}\n  system.exit(x)\n}}");
    assert_eq!(ran(&code("9").replace("ONE", "one")).code, 9);
    assert_eq!(ran(&code("50").replace("ONE", "one")).code, 1);
    let end = ran(&code("10").replace("ONE", "one"));
    assert_eq!(end.code, 101);
    assert!(end.err.contains("system.exit(x) got 10, which is not in the range after exits"), "{}", end.err);
}

// @spec ACCESS-014
#[test]
fn what_may_run_again_cannot_exit() {
    has(&app_problems("action go() { system.exit(2) }"), "6: system.exit(2) ends the program with 2, and an action cannot");
    has(&problems("fn one() -> Int exits 2 { system.exit(2) }\nconst a = one()"), "4: one() can end the program with 2, and a value that is worked out while building cannot");
    has(&problems("fn one(x: Int) -> Bool exits 2 { system.exit(2) }\ntype A {\n  x: Int\n  rule Fine \"It is.\" { one(x) }\n}"), "6: one(x) can end the program with 2, and a rule cannot");
    has(&problems("fn a() exits 2 { system.exit(2) }\nview A(x: Int) {\n  a()\n  Words(\"{x}\")\n}"), "5: a() can end the program with 2, and a view cannot");
    has(&app_problems("action go() exits 2 { total = 1 }"), "6: an action cannot end the program, so it lists no exit codes");
}

// @spec ACCESS-015
#[test]
fn the_first_task_in_the_code_decides() {
    let give = "fn slow() -> Int exits 2 {\n  var sum = 0\n  for n in 1 to 3000000 { sum += n.remainder(7) }\n  if sum > 0 { system.exit(2) }\n  sum\n}\nfn fast() -> Int exits 3 { system.exit(3) }\n";
    let end = ran(&format!("{give}fn main(terminal: system.Terminal) exits 2, 3 {{\n  together {{\n    const a = slow()\n    const b = fast()\n  }}\n  terminal.print(\"{{a + b}}\")\n}}"));
    assert_eq!((end.code, end.out.as_str(), end.err.as_str()), (2, "", ""));
}

// @spec ACCESS-016
#[test]
fn a_test_expects_an_exit() {
    let give = "fn a(x: Int) -> Int exits 2, 3 {\n  if x == 1 { system.exit(2, saying: \"One.\") }\n  if x == 2 { system.exit(3) }\n  x\n}\n";
    passes(&format!("{give}test a(1) exits 2\ntest a(2) exits 3\ntest a(3) == 3"));
    let found = problems(&format!("{give}test a(1) exits 3"));
    has(&found, "  a(1) ended the program with 2: One.");
    has(&found, "  expected it to end with 3");
    let found = problems(&format!("{give}test a(3) exits 3"));
    has(&found, "  a(3) gave 3");
    has(&found, "  expected it to end with 3");
    let found = problems(&format!("{give}test a(2) == 1"));
    has(&found, "8: test failed");
    has(&found, "  a(2) ended the program with 3");
    has(&problems(&format!("{give}test a(1) exits 9")), "8: a(1) cannot end the program with 9");
}

// @spec ACCESS-007, ACCESS-016
#[test]
fn a_program_run_by_a_test_tells_its_exit_code() {
    let folder = Folder::with("try.lid", format!("{TOP}fn main(terminal: system.Terminal) exits 2 {{\n  terminal.print(\"Hi\")\n  system.exit(2, saying: \"Done.\")\n}}"));
    folder.write("try.tests.lid", "tests for Try\n\ntest {\n  const program = main.start()\n  match program.ended() {\n    Some(ran) => ran.code == 2 and ran.complained == \"Done.\"\n    None => false\n  }\n}\n");
    let end = folder.lidra(&["test", "try.lid"]);
    assert_eq!(end.code, 0, "{}{}", end.out, end.err);
}

// @spec ACCESS-007, ACCESS-014
#[test]
fn a_job_of_an_app_can_exit() {
    let folder = Folder::with("counter.lid", COUNTER);
    folder.write("counter.tests.lid", COUNTER_TESTS);
    let end = folder.lidra(&["test", "counter.lid"]);
    assert_eq!(end.code, 0, "{}{}", end.out, end.err);
}

// @spec ACCESS-017
#[test]
fn a_library_cannot_exit() {
    let folder = Folder::with("try.lid", format!("{TOP}export fn a() -> Int exits 2 {{ system.exit(2) }}"));
    let end = folder.lidra(&["export", "try.lid", "c"]);
    assert_eq!(end.code, 1, "{}", end.out);
    assert!(end.err.contains("a can end the whole program, and a library must not end the one that calls it"), "{}", end.err);
}

const COUNTER: &str = r#"goal Counter "Count until a job has had enough."

app Counter for Counter
  state count: Int = 0

type Work {
  at: Int
}

action add() { count += 1 }

fn jobs(now: Counter) -> List<Work> { [Work(now.count)] }

fn work(job: Work, clock: system.Clock) -> Action exits 7 {
  clock.wait(Duration(0.2))
  if job.at == 1 { system.exit(7, saying: "The job ended it.") }
  add()
}

fn main(screen: system.Screen, clock: system.Clock) exits 7 {
  screen.run(
    Show,
    jobs,
    work: fn(job) { work(job, clock) },
  )
}

view Show(now: Counter) { Words("{now.count}") }
"#;

const COUNTER_TESTS: &str = r#"tests for Counter

test {
  const program = main.start()
  match program.ended() {
    Some(ran) => ran.code == 7 and ran.complained == "The job ended it."
    None => false
  }
}
"#;
