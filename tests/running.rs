//! Tests that run the whole program: docs/intent/testing.

mod common;
use common::*;

/// A program, and a file of tests for it.
fn folder(program: &str, tests: &str) -> Folder {
    let name = program.lines().find_map(|line| line.strip_prefix("goal ")).and_then(|line| line.split(' ').next()).expect("a goal");
    let file = name.to_lowercase();
    let folder = Folder::with("program.txt", &file);
    folder.write(&format!("{file}.lid"), program);
    folder.write(&format!("{file}.tests.lid"), format!("tests for {name}\n\n{tests}"));
    folder
}

fn check(program: &str, tests: &str) -> Ran {
    let folder = folder(program, tests);
    let name = std::fs::read_to_string(folder.0.join("program.txt")).expect("its name");
    folder.lidra(&["check", &format!("{name}.lid")])
}

fn passes(program: &str, tests: &str) {
    let ran = check(program, tests);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
}

fn fails(program: &str, tests: &str, wanted: &[&str]) {
    let ran = check(program, tests);
    assert_ne!(ran.code, 0, "{}", ran.out);
    for wanted in wanted {
        assert!(ran.err.contains(wanted), "wanted {wanted:?} in:\n{}", ran.err);
    }
}

const COUNTER: &str = "\
goal Counter \"Count, and remember it.\"
  rule counts \"Each press counts once.\"

app Counter for Counter
  state count: Int = 0

action more() { count += 1 }
action name(words: Text) { count = words.words().count }

view Front(counter: Counter) {
  Page(title: \"Count\") {
    Words(\"{counter.count}\")
    Button(label: \"More\", press: more())
    Field(label: \"Name\", text: \"\", change: Some(name))
  }
}

fn load(files: Files) -> Counter fails FileError, BadJson {
  match files.read_text(\"count.json\") {
    text => {
      const count: Int = try Json.read(text)
      Counter(count)
    }
    NoSuchFile => Counter()
    FileError as problem => fail problem
  }
}

fn main(screen: Screen, files: Files) fails FileError, BadJson {
  screen.run(
    Front,
    start: try load(files),
    save: fn(counter) {
      try files.write_text(name: \"count.json\", text: Json.write(counter.count))
    },
  )
}
";

// @spec TEST-020, TEST-021, TEST-025, TEST-026
#[test]
fn a_test_runs_the_whole_program() {
    passes(
        COUNTER,
        "test counts {
  const files = Files.mock()
  const first = main.start(files)
  step \"press twice\" {
    first.shows(\"0\")
    first.do(Press(\"More\"))
    first.do(Press(\"More\"))
    first.shows(\"2\")
    first.read() == [\"Count\", \"2\", \"More\", \"Name:\"]
    first.ended() == None
  }
  step \"close it and open it again\" {
    first.close()
    first.ended() == Some(Ran(code: 0, printed: \"\", complained: \"\"))
    const second = main.start(files)
    second.shows(\"2\")
    second.do(Type(into: \"Name\", text: \"Ann\"))
    second.shows(\"1\")
  }
}

test counts {
  const fresh = main.start()
  fresh.shows(\"0\")
}
",
    );
}

// @spec TEST-020
#[test]
fn given_steps_come_first() {
    passes(COUNTER, "test counts: main.start(screen: Screen.mock(steps: [Press(\"More\")])).shows(\"1\")\n");
}

// @spec TEST-022, TEST-015
#[test]
fn a_step_that_names_nothing_there_fails_the_test() {
    fails(
        COUNTER,
        "test counts {
  const counter = main.start()
  counter.do(Press(\"More\"))
  counter.do(Press(\"Less\"))
  counter.shows(\"1\")
}
",
        &["counter.tests.lid:6:", "nothing here called Less can be pressed", "the screen showed: Count | 1 | More | Name:"],
    );
}

// @spec TEST-015
#[test]
fn a_failed_check_shows_the_screen() {
    fails(
        COUNTER,
        "test counts {
  const counter = main.start()
  counter.do(Press(\"More\"))
  counter.shows(\"2\")
}
",
        &["counter.tests.lid:6:3: test failed", "counter.shows(\"2\")", "the screen showed: Count | 1 | More | Name:"],
    );
}

// @spec TEST-020
#[test]
fn main_is_started_as_it_asks() {
    fails(COUNTER, "test counts: main.start(clock: Clock.mock()).shows(\"0\")\n", &["main has no value called clock"]);
    fails(COUNTER, "test counts: main.start(files: 3).shows(\"0\")\n", &["main needs a Files for files, but got an Int"]);
    fails(COUNTER, "test counts: main().shows(\"0\")\n", &["only Lidra itself calls main", "main.start("]);
    fails(COUNTER, "test counts: main.stop() == 1\n", &["main.start("]);
}

// @spec TEST-004
#[test]
fn only_a_tests_file_starts_main() {
    let folder = Folder::with("counter.lid", format!("{COUNTER}\ntest counts: main.start().shows(\"0\")\n"));
    let ran = folder.lidra(&["check", "counter.lid"]);
    assert!(ran.err.contains("only a tests file starts main"), "{}", ran.err);
    assert!(ran.err.contains("counter.tests.lid"), "{}", ran.err);
}

const LIST: &str = "\
goal Items \"Keep a list.\"
  rule adds \"Each line is added.\"

app Items for Items
  state items: List<Text> = []

action add(item: Text) { items = items.add(item) }

fn read(line: Text) -> Action { add(line) }
fn show(list: Items) -> Text { list.items.join(\"\\n\") }

fn main(terminal: Terminal) {
  terminal.print(\"Ready\")
  terminal.run(read, show)
}
";

// @spec TEST-023, TEST-026
#[test]
fn a_line_is_typed_in_the_terminal() {
    passes(
        LIST,
        "test adds {
  const list = main.start(terminal: Terminal.mock(typed: [\"Eggs\"]))
  list.read() == [\"Ready\", \"Eggs\"]
  list.do(Say(\"Milk\"))
  list.shows(\"Milk\")
  list.ended() == None
  list.close()
  list.ended() is Some(_)
}
",
    );
}

const WAITS: &str = "\
goal Waits \"Wait, then say so.\"
  rule waits \"It says so after two minutes.\"

module Waits for Waits

error Tired \"I waited for too long.\"

fn main(terminal: Terminal, clock: Clock) fails Tired {
  terminal.print(\"start\")
  clock.wait(2.minutes)
  terminal.print(\"later\")
  clock.wait(3.minutes)
  fail Tired
}
";

// @spec TEST-021, TEST-023, TEST-026
#[test]
fn time_passes_when_the_test_waits() {
    passes(
        WAITS,
        "test waits {
  const it = main.start()
  it.read() == [\"start\"]
  it.do(Wait(1.minutes))
  not it.shows(\"later\")
  it.do(Wait(1.minutes))
  it.shows(\"later\")
  it.ended() == None
  it.do(Wait(3.minutes))
  it.ended() == Some(Ran(code: 1, printed: \"start\\nlater\", complained: \"I waited for too long.\"))
}

test waits: for any more: Int {
  const it = main.start()
  it.do(Wait(2.minutes))
  it.shows(\"later\") or more == more + 1
}
",
    );
    fails(WAITS, "test waits {\n  const it = main.start()\n  it.do(Wait(9.minutes))\n  it.do(Say(\"hello\"))\n  it.shows(\"later\")\n}\n", &["waits.tests.lid:6:", "the program has ended", "it printed: start | later", "I waited for too long."]);
    fails(WAITS, "test waits {\n  const it = main.start()\n  it.do(Press(\"Go\"))\n  it.shows(\"later\")\n}\n", &["main asks for no Screen"]);
}

const BROKEN: &str = "\
goal Broken \"Meet a bug.\"
  rule breaks \"It breaks when it is told to.\"

module Broken for Broken

fn main(terminal: Terminal, clock: Clock) {
  for line in terminal.lines() {
    clock.wait(10.seconds)
    if line == \"break\" { bug \"it broke\" }
    terminal.print(line)
  }
}
";

// @spec TEST-021
#[test]
fn a_bug_in_the_program_fails_the_test() {
    passes(BROKEN, "test breaks {\n  const it = main.start()\n  it.do(Say(\"on\"))\n  it.do(Say(\"and on\"))\n  it.read() == [\"on\", \"and on\"]\n}\n");
    fails(BROKEN, "test breaks {\n  const it = main.start()\n  it.do(Say(\"on\"))\n  it.do(Say(\"break\"))\n  it.shows(\"on\")\n}\n", &["broken.lid:9:", "it broke", "it printed: on"]);
}

const SERVER: &str = "\
goal Server \"Answer who asks.\"
  rule answers \"It says hello by name.\"

module Server for Server

fn answer(request: Request, clock: Clock) -> Answer {
  clock.wait(2.minutes)
  Answer.text(\"hello {request.path}\")
}

fn main(net: Network, clock: Clock) fails NetworkError {
  try net.serve(port: 8080, answer: fn(request) { answer(request, clock) })
}
";

// @spec TEST-024
#[test]
fn a_test_asks_a_program_that_serves() {
    passes(
        SERVER,
        "test answers {
  const server = main.start()
  const said = server.ask(Request.to(\"http://localhost:8080/ann\"))
  said.status == 200
  said.body == \"hello /ann\".bytes
  server.ask(Request.to(\"http://localhost:8080/bo\")).body == \"hello /bo\".bytes
  server.ended() == None
  server.close()
  server.ended() is Some(_)
}
",
    );
    fails(COUNTER, "test counts {\n  const it = main.start()\n  it.ask(Request.to(\"http://localhost/\")).status == 200\n}\n", &["this program serves nobody"]);
}
