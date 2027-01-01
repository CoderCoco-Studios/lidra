//! Programs as WebAssembly for the command line: docs/intent/wasm.

mod common;
use common::*;
use std::process::Command;
use std::time::{Duration, Instant};

/// Runs a `.wasm` file in Node, which gives it the folder that it is in.
const HOST: &str = "import { WASI } from 'node:wasi';
import fs from 'node:fs';
const [, , file, ...words] = process.argv;
const wasi = new WASI({ version: 'preview1', args: [file, ...words], preopens: { '.': '.' }, returnOnExit: true });
const { instance } = await WebAssembly.instantiate(fs.readFileSync(file), wasi.getImportObject());
process.exitCode = wasi.start(instance);
";

fn node(folder: &Folder, file: &str, input: &str, words: &[&str]) -> Ran {
    folder.write("host.mjs", HOST);
    folder.write("typed.txt", input);
    let input = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
    ran(Command::new("node").current_dir(&folder.0).args(["--no-warnings", "host.mjs", file]).args(words).stdin(input))
}

/// Builds a program both ways, runs both, and says that they do the same.
fn same(code: &str, input: &str) -> Ran {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let native = folder.typed(input);
    let built = folder.lidra(&["build", "try.lid", "--wasm"]);
    assert_eq!((built.code, built.err.as_str(), built.out.as_str()), (0, "", "Built try.wasm\n"), "{code}");
    let here = node(&folder, "try.wasm", input, &[]);
    assert_eq!((here.code, here.out.as_str(), here.err.as_str()), (native.code, native.out.as_str(), native.err.as_str()), "{code}");
    here
}

fn refused(code: &str) -> Ran {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let ran = folder.lidra(&["build", "try.lid", "--wasm"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    assert!(!folder.names().contains(&"try.wasm".to_string()));
    ran
}

// @spec WASM-001, WASM-010
#[test]
fn a_program_is_one_file_that_any_host_runs() {
    let folder = Folder::with("calculator.lid", CALCULATOR);
    let built = folder.lidra(&["build", "calculator.lid", "--wasm"]);
    assert_eq!((built.code, built.out.as_str(), built.err.as_str()), (0, "Built calculator.wasm\n", ""));
    assert_eq!(folder.names().iter().filter(|name| name.starts_with("calculator")).count(), 2);
    let typed = "12\n/ 5\n+ 3\n/ 0\nhello\n";
    let (here, native) = (node(&folder, "calculator.wasm", typed, &[]), folder.typed(typed));
    assert!(native.out.contains("5.4"), "{}", native.out);
    assert_eq!((here.code, here.out, here.err), (native.code, native.out, native.err));
}

// @spec WASM-010
#[test]
fn values_come_out_the_same() {
    let ran = same(
        "type Point { x: Int, y: Float }
fn show(point: Point) -> Text { \"{point.x} {point.y}\" }
fn main(t: system.Terminal, clock: system.Clock) {
  const third = 1.0 / 3
  const small: Float = 0.1
  const sum = small + 0.2
  const most = 9_223_372_036_854_775_807
  t.print(\"{third} {sum} {most} {most.remainder(1000)}\")
  const sorted = [3, 1, 2].sorted().map(fn(n) { \"{n}\" }).join(\", \")
  t.print(sorted)
  t.print(show(Point(x: 1, y: 2.5)))
  const loud = \"Größe 🎉\".uppercase()
  t.print(loud)
  for name, age in [\"a\": 1, \"b\": 2] { t.print(\"{name} {age}\") }
  t.print(if clock.now() > Time.from_unix(0) { \"later\" } else { \"earlier\" })
}
",
        "",
    );
    assert!(ran.out.contains("GRÖSSE 🎉"), "{}", ran.out);
}

// @spec WASM-011
#[test]
fn a_bug_says_the_same_and_ends_with_the_same_code() {
    let ran = same("fn third(list: List<Int>) -> Int {\n  if list.count < 3 { bug \"There is no third.\" }\n  2\n}\nfn main(t: system.Terminal) {\n  t.print(\"first\")\n  const it = third([1])\n  t.print(\"{it}\")\n}\n", "");
    assert_eq!((ran.code, ran.out.as_str()), (101, "first\n"));
    let ran = same("error Late(what: Text) \"{what} is late.\"\nfn run() fails Late { fail Late(\"Lunch\") }

fn main() exits 1 {
  match run() {
    Late as problem => system.exit(1, saying: problem.message)
  }
}\n", "");
    assert_eq!((ran.code, ran.err.as_str()), (1, "Lunch is late.\n"));
}

// @spec WASM-010, MEM-031
#[test]
fn calls_go_as_deep_as_in_a_native_program() {
    let code = |deep: u32| format!("recursive fn down(n: Int) -> Int\n  ends \"At zero.\"\n{{\n  if n == 0 {{ return 0 }}\n  1 + down(n - 1)\n}}\nfn main(t: system.Terminal) {{ t.print(\"{{down({deep})}}\") }}\n");
    assert_eq!(same(&code(9_000), "").out, "9000\n");
    assert_eq!(same(&code(20_000), "").code, 101);
}

// @spec LLVM-040
#[test]
fn last_calls_in_a_circle_use_no_call_space() {
    let ran = same(
        "recursive fn even(n: Int, by: Text) -> Int
  ends \"At zero.\"
{
  if n == 0 { by.bytes.count } else { odd(n: n - 1, half: 0.5) }
}
recursive fn odd(n: Int, half: Decimal) -> Int {
  if n == 0 { 0 } else { even(n: n - 1, by: \"{half}\") }
}
fn main(t: system.Terminal) {
  const found = even(n: 500000, by: \"a\")
  const missed = even(n: 500001, by: \"a\")
  t.print(\"{found} {missed}\")
}
",
        "",
    );
    assert_eq!(ran.out, "3 0\n");
}

// @spec WASM-030, TOG-051
#[test]
fn tasks_run_one_after_the_other() {
    let ran = same(
        "error Odd(n: Int) \"{n} is odd.\"
fn even(n: Int) -> Int fails Odd {
  if n.bit_and(1) == 1 { fail Odd(n) }
  n
}
fn both(a: Int, b: Int) -> Int fails Odd {
  together {
    const one = try even(a)
    const two = try even(b)
  }
  one + two
}
fn main(t: system.Terminal) {
  const squares = [4, 5, 6].map_together(fn(n) { n * n }).map(fn(n) { \"{n}\" }).join(\", \")
  t.print(squares)
  match both(a: 2, b: 4) {
    n => t.print(\"{n}\")
    Odd(n) => t.print(\"odd {n}\")
  }
  match both(a: 3, b: 5) {
    n => t.print(\"{n}\")
    Odd(n) => t.print(\"odd {n}\")
  }
}
",
        "",
    );
    assert_eq!(ran.out, "16, 25, 36\n6\nodd 3\n");
    // Each waits by itself, so three waits take three times as long.
    let folder = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal, clock: system.Clock) {{\n  [1, 2, 3].each_together(fn(n) {{\n    clock.wait(100.milliseconds)\n    t.print(\"{{n}}\")\n  }})\n}}\n"));
    assert_eq!(folder.lidra(&["build", "try.lid", "--wasm"]).err, "");
    let start = Instant::now();
    assert_eq!(node(&folder, "try.wasm", "", &[]).out, "1\n2\n3\n");
    assert!(start.elapsed() >= Duration::from_millis(300));
}

// @spec WASM-030, TOG-053
#[test]
fn a_time_limit_ends_what_takes_too_long() {
    let of = |work: &str| {
        same(
            &format!("fn spin() -> Int {{\n  var n = 0\n  while n >= 0 {{ n = (n + 1).bit_and(1023) }}\n  n\n}}\nfn nap(clock: system.Clock) -> Int {{\n  clock.wait(30.seconds)\n  1\n}}\nfn main(t: system.Terminal, clock: system.Clock) {{\n  match clock.within(limit: 50.milliseconds, do: fn() {{ {work} }}) {{\n    n => t.print(\"{{n}}\")\n    TooSlow => t.print(\"too slow\")\n  }}\n}}\n"),
            "",
        )
        .out
    };
    assert_eq!((of("spin()").as_str(), of("nap(clock)").as_str(), of("7").as_str()), ("too slow\n", "too slow\n", "7\n"));
}

// @spec WASM-031
#[test]
fn files_are_those_of_the_folders_that_the_host_gives() {
    // Node cannot list a folder for such a program on Windows.
    let (list, listed) = if cfg!(windows) { ("", "") } else { ("  t.print((try files.list(\"made\")).join(\", \"))\n", "note.txt\n") };
    let code = "fn run(t: system.Terminal, files: system.Files) fails FileError, NoSuchFile {
  try files.write_text(name: \"note.txt\", text: \"first\")
  try files.write_text(name: \"note.txt\", text: \"second\")
  t.print(try files.read_text(\"note.txt\"))
  try files.write_text(name: \"made/note.txt\", text: \"kept\")
  t.print(try files.read_text(\"made/note.txt\"))
LIST  t.print(if try files.exists(\"none.txt\") { \"there\" } else { \"none\" })
  const outside = match files.read_text(\"/etc/hostname\") {
    _ => \"read it\"
    NoSuchFile => \"no such file\"
    FileError => \"not allowed\"
  }
  t.print(outside)
}

fn main(t: system.Terminal, files: system.Files) exits 1 {
  match run(t, files) {
    FileError | NoSuchFile as problem => system.exit(1, saying: problem.message)
  }
}
";
    let folder = Folder::with("try.lid", format!("{TOP}{}", code.replace("LIST", list)));
    assert_eq!(folder.lidra(&["build", "try.lid", "--wasm"]).err, "");
    let ran = node(&folder, "try.wasm", "", &[]);
    assert_eq!((ran.out, ran.err.as_str()), (format!("second\nkept\n{listed}none\nno such file\n"), ""));
    assert_eq!(std::fs::read_to_string(folder.0.join("made/note.txt")).unwrap(), "kept");
}

// @spec WASM-010
#[test]
fn is_given_words_and_settings() {
    let folder = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal, settings: system.Settings) {{ t.print(settings.words.join(\", \")) }}\n"));
    assert_eq!(folder.lidra(&["build", "try.lid", "--wasm"]).err, "");
    assert_eq!(node(&folder, "try.wasm", "", &["one", "two"]).out, "one, two\n");
}

// @spec WASM-005, TOG-052
#[test]
fn what_cannot_work_there_is_refused_with_its_line() {
    let shown = refused("fn run(net: system.Network) fails NetworkError {\n  const it = try net.get(\"https://example.com\")\n  if it == \"\" { bug \"No.\" }\n}\n\nfn main(net: system.Network) exits 1 {\n  match run(net) {\n    NetworkError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    has(&plain(&shown.err), "8: a .wasm file for the command line cannot reach the network yet");
    let shown = refused("fn put(queue: Queue<Int>) { queue.put(1) }\nfn main() {\n  const queue: Queue<Int> = Queue(2)\n  put(queue)\n}\n");
    has(&plain(&shown.err), "5: in a .wasm file for the command line, tasks run one after another, so a Queue would never be read");
    let shown = refused("fn run(programs: system.Programs) fails ProgramError {\n  const it = try programs.run(\"ls\")\n  if it.code > 0 { bug \"No.\" }\n}\n\nfn main(programs: system.Programs) exits 1 {\n  match run(programs) {\n    ProgramError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    has(&plain(&shown.err), "8: a .wasm file for the command line cannot start other programs");
    let folder = Folder::with("calculator_screen.lid", include_str!("../examples/calculator_screen.lid"));
    let shown = folder.lidra(&["build", "calculator_screen.lid", "--wasm"]);
    has(&plain(&shown.err), "143: a .wasm file for the command line has no Screen");
    has(&shown.err, "  try: lidra build calculator_screen.lid --page");
}

// @spec WASM-004
#[test]
fn check_says_what_a_program_can_be_built_as() {
    let line = |folder: &Folder, name: &str| {
        let ran = folder.lidra(&["check", name]);
        assert_eq!(ran.code, 0, "{}", ran.err);
        ran.out.lines().find(|line| line.starts_with("native:")).unwrap_or_default().to_string()
    };
    assert_eq!(line(&Folder::with("hello.lid", HELLO), "hello.lid"), "native: yes. page: no, it has no Screen. wasm: yes.");
    let screen = Folder::with("calculator_screen.lid", include_str!("../examples/calculator_screen.lid"));
    assert_eq!(line(&screen, "calculator_screen.lid"), "native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (calculator_screen.lid:1).");
    let both = "fn run(programs: system.Programs, net: system.Network) fails ProgramError, NetworkError {\n  const it = try programs.run(\"ls\")\n  const page = try net.get(\"https://example.com\")\n  if it.code > 0 or page == \"\" { bug \"No.\" }\n}\n\nfn main(programs: system.Programs, net: system.Network) exits 1 {\n  match run(programs, net) {\n    ProgramError | NetworkError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    assert_eq!(line(&Folder::with("try.lid", format!("{TOP}{both}")), "try.lid"), "native: yes. page: no, it starts other programs and 1 more. wasm: no, it starts other programs and 1 more.");
    let queue = "fn put(queue: Queue<Int>) { queue.put(1) }\nfn main() {\n  const queue: Queue<Int> = Queue(2)\n  put(queue)\n}\n";
    assert_eq!(line(&Folder::with("try.lid", format!("{TOP}{queue}")), "try.lid"), "native: yes. page: no, it has no Screen. wasm: no, it has a Queue (try.lid:6).");
    // What has no `main` is built as nothing.
    assert_eq!(line(&Folder::with("try.lid", format!("{TOP}export fn one() -> Int {{ 1 }}\n")), "try.lid"), "");
}

// @spec WASM-006
#[test]
fn a_program_can_say_that_it_must_be_buildable_so() {
    let folder = Folder::with("hello.lid", HELLO);
    let name = HELLO.lines().find_map(|line| line.strip_prefix("module ")).unwrap().split(' ').next().unwrap();
    folder.write("project.lid", format!("project {name}\n  builds wasm\n"));
    assert_eq!(folder.lidra(&["test", "hello.lid", "--all"]).code, 0);
    folder.write("project.lid", format!("project {name}\n  builds wasm\n  builds page\n"));
    let ran = folder.lidra(&["check", "hello.lid"]);
    assert_eq!(ran.code, 1);
    has(&plain(&ran.err), "6: a web page shows a Screen, and this program has none");
    // The line has an order of its own.
    assert_eq!(std::fs::read_to_string(folder.0.join("project.lid")).unwrap(), format!("project {name}\n  builds page, wasm\n"));
    // It is about that program, and not about another beside it.
    folder.write("project.lid", "project Other\n  builds page\n");
    assert_eq!(folder.lidra(&["check", "hello.lid"]).code, 0);
    folder.write("project.lid", format!("project {name}\n  builds phone\n"));
    has(&plain(&folder.lidra(&["check", "hello.lid"]).err), "2: expected native, linux, mac, windows, page, wasm or android, with commas between them, but found phone");
}

// @spec SYS-031
#[test]
fn a_program_can_say_which_systems_it_must_run_on() {
    let folder = Folder::with("hello.lid", HELLO);
    folder.write("project.lid", "project Hello\n  builds windows, linux\n  builds wasm\n");
    let ran = folder.lidra(&["check", "hello.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(std::fs::read_to_string(folder.0.join("project.lid")).unwrap(), "project Hello\n  builds linux, windows, wasm\n");
    folder.write("project.lid", "project Hello\n  builds linux, linux\n");
    has(&plain(&folder.lidra(&["check", "hello.lid"]).err), "2: there is already a line for linux");
    folder.write("project.lid", "project Hello\n  builds linux,\n");
    assert_eq!(folder.lidra(&["check", "hello.lid"]).code, 1);
}

// @spec WASM-007
#[test]
fn says_what_is_missing_to_build() {
    let folder = Folder::with("hello.lid", HELLO);
    let shown = ran(folder.command().args(["build", "hello.lid", "--wasm"]).env("WASI_SDK_PATH", folder.0.join("none")));
    if HOLDS_ALL {
        return assert_eq!(shown.code, 0, "{}", shown.err);
    }
    assert_eq!(shown.code, 2);
    has(&shown.err, "what builds WebAssembly is not all here");
    assert!(shown.err.contains("WASI_SDK_PATH"), "{}", shown.err);
}
