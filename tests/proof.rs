//! Tests in Lidra code: docs/intent/structure, "Proof" and "What a program may touch".

mod common;
use common::*;

const PIPE: &str = "error Odd(n: Int) \"{n} is odd.\"\nfn half(n: Int) -> Int fails Odd { if n.remainder(2) == 0 { n.quotient(2) } else { fail Odd(n) } }\n";

// @spec STR-060, STR-061, STR-062
#[test]
fn a_test_holds_or_fails_or_is_a_block() {
    passes(&format!("{PIPE}test half(4) == 2\ntest half(3) fails Odd(3)\ntest half(3) fails Odd\ntest {{\n  const n = half(8)\n  half(n) == 2\n}}\n"));
    let found = problems(&format!("{PIPE}test half(4) == 3\ntest half(3) fails Odd(4)\ntest half(4) fails Odd\ntest {{\n  const n = half(8)\n  half(n) == 3\n}}\n"));
    assert_eq!(
        found,
        format!(
            "5: test failed\n  half(4) gave 2\n  expected 3\n{GOAL}\
             6: test failed\n  half(3) failed with Odd(3)\n  expected Odd(4)\n{GOAL}\
             7: test failed\n  half(4) gave 2\n  expected it to fail with Odd\n{GOAL}\
             10: test failed\n  half(n) gave 2\n  expected 3\n{GOAL}"
        )
    );
    has(&problems("test {\n  const n = 2\n  n + 1\n}\n"), "5: the last line of a test holds or not, but this gives an Int");
}

// @spec STR-050
#[test]
fn only_a_test_has_mocks() {
    has(&problems("fn f() -> List<Text> { system.Terminal.mock().printed() }\n"), "3: only a test has mocks. Code is given its system.Terminal by whoever calls it");
}

// @spec STR-050
#[test]
fn a_mock_terminal_keeps_what_is_printed() {
    passes(
        "fn greet(terminal: system.Terminal, name: Text) {
  terminal.print(\"Hello,\")
  terminal.print(\"{name}!\\nBye.\")
}
test {
  const terminal = system.Terminal.mock()
  greet(terminal, name: \"Ann\")
  terminal.printed() == [\"Hello,\", \"Ann!\\nBye.\"]
}
test system.Terminal.mock(typed: [\"a\"]).printed() == []
",
    );
}

// @spec STR-050, STR-044, STR-046
#[test]
fn an_app_runs_on_a_mock_terminal() {
    app_passes(
        "error DiskFull \"There is no room to save.\"
error Bad \"What?\"
action add(n: Decimal) { total += n }
fn read(line: Text) -> Action fails Bad { 
  match Decimal(line) {
    n => add(n)
    NotANumber => fail Bad
  }
 }
fn show(it: Try) -> Text { \"{it.total} {it.note}\" }
test {
  const terminal = system.Terminal.mock(typed: [\"2\", \"x\", \" 3 \"])
  terminal.run(read, show, start: Try(total: 1))
  terminal.printed() == [\"3 none\", \"What?\", \"6 none\"]
}
test {
  const terminal = system.Terminal.mock(typed: [\"2\"])
  terminal.run(read, show, save: fn(_) { fail DiskFull })
  terminal.printed() == [\"There is no room to save.\"]
}
",
    );
}

const FILES: &str = "\
fn copy(files: system.Files, from: Text, new: Text) fails NoSuchFile, FileError {
  try files.write_text(name: new, text: files.read_text(from))
}
";

// @spec STR-050
#[test]
fn mock_files_are_read_and_written() {
    passes(&format!(
        "{FILES}test {{
  const files = system.Files.mock([\"a.txt\": \"hello\"])
  copy(files, from: \"a.txt\", new: \"b.txt\")
  files.read_text(\"b.txt\") == \"hello\"
}}
test system.Files.mock([:]).read_text(\"a.txt\") fails NoSuchFile(\"a.txt\")
test {{
  const files = system.Files.mock([:])
  files.write_text(name: \"a/b.txt\", text: \"x\")
  files.read_text(\"a/../a/./b.txt\") == \"x\"
}}
"
    ));
}

// @spec STR-051
#[test]
fn files_inside_a_folder_reach_nothing_outside_it() {
    passes(
        "test {
  const all = system.Files.mock([\"in/a.txt\": \"a\", \"b.txt\": \"b\"])
  all.inside(\"in\").read_text(\"a.txt\") == \"a\"
}
test system.Files.mock([\"b.txt\": \"b\"]).inside(\"in\").read_text(\"../b.txt\") fails FileError(name: \"../b.txt\", why: \"it is outside the folder in\")
test system.Files.mock([\"in/b.txt\": \"b\"]).inside(\"in\").inside(\"..\").read_text(\"in/b.txt\") fails FileError
test system.Files.mock([:]).inside(\"in\").read_text(\"/etc/passwd\") fails FileError
test system.Files.mock([:]).inside(\"in\").write_text(name: \"../b.txt\", text: \"\") fails FileError
test {
  const all = system.Files.mock([:])
  all.inside(\"in\").write_text(name: \"a.txt\", text: \"new\")
  all.read_text(\"in/a.txt\") == \"new\"
}
",
    );
}

// @spec STR-051
#[test]
fn real_files_inside_a_folder_stay_there() {
    let folder = Folder::with(
        "try.lid",
        format!(
            "{TOP}fn tried(files: system.Files, name: Text) -> Text {{
  match files.read_text(name) {{
    text => text
    NoSuchFile | FileError as problem => problem.message
  }}
}}
fn run(terminal: system.Terminal, files: system.Files) fails FileError {{
  const here = files.inside(\"in\")
  for name in [\"a.txt\", \"../out.txt\", \"link.txt\", \"none.txt\", \"bytes.txt\"] {{ terminal.print(tried(files: here, name)) }}
  try here.write_text(name: \"new.txt\", text: \"new\")
  try here.write_text(name: \"up/new.txt\", text: \"new\")
}}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {{
  match run(terminal, files) {{
    FileError as problem => system.exit(1, saying: problem.message)
  }}
}}
"
        ),
    );
    std::fs::create_dir(folder.0.join("in")).unwrap();
    folder.write("in/a.txt", "inside");
    folder.write("out.txt", "outside");
    folder.write("in/bytes.txt", [0xff, 0xfe]);
    link("../out.txt", folder.0.join("in/link.txt"));
    link("..", folder.0.join("in/up"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!(
        ran.out,
        "inside\n../out.txt could not be used: it is outside the folder in.\nlink.txt could not be used: it is outside the folder in.\nThere is no file called none.txt.\nbytes.txt could not be used: it is not UTF-8 text.\n"
    );
    assert_eq!((ran.code, ran.err.as_str()), (1, "up/new.txt could not be used: it is outside the folder in.\n"));
    assert_eq!(std::fs::read_to_string(folder.0.join("in/new.txt")).unwrap(), "new");
    assert!(!folder.0.join("new.txt").exists());
}

// @spec STR-069
#[test]
fn a_typing_test_touches_nothing_real() {
    let folder = Folder::with(
        "try.lid",
        format!(
            "{APP}action add(n: Decimal) {{ total += n }}
fn read(line: Text) -> Action fails NotANumber {{ add(try Decimal(line)) }}
fn run(terminal: system.Terminal, files: system.Files, settings: system.Settings) fails FileError {{
  const found = match files.read_text(\"try.lid\") {{
    text => text
    NoSuchFile => \"no file\"
    FileError as problem => fail problem
  }}
  const words = settings.words.count
  terminal.run(
    read,
    show: fn(it) {{ \"{{found}} {{words}} {{it.total}}\" }},
    save: fn(_) {{ try files.write_text(name: \"saved.txt\", text: \"x\") }},
  )
}}

fn main(terminal: system.Terminal, files: system.Files, settings: system.Settings) exits 1 {{
  match run(terminal, files, settings) {{
    FileError as problem => system.exit(1, saying: problem.message)
  }}
}}
test typing [\"2\", \"3\"] shows [\"no file 0 2\", \"no file 0 5\"]
"
        ),
    );
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(!folder.names().contains(&"saved.txt".to_string()));
}

// @spec STR-069
#[test]
fn settings_hold_the_words_after_the_programs_name() {
    let folder = Folder::with("try.lid", format!("{TOP}fn main(terminal: system.Terminal, settings: system.Settings) {{ terminal.print(settings.words.join(\"|\")) }}\n"));
    folder.lidra(&["build", "try.lid"]);
    let ran = ran(std::process::Command::new(folder.0.join("try")).args(["a b", "é"]));
    assert_eq!(ran.out, "a b|é\n");
    passes("test system.Settings.mock(words: [\"a\"]).words == [\"a\"]\ntest system.Settings.mock().words == []\n");
}

// Tests for any value

// @spec STR-064
#[test]
fn for_any_tries_the_awkward_values() {
    // Each of these is false for one awkward value only.
    let kinds = [
        ("n: Int", "n != 0", "n = 0"),
        ("n: Int", "n != 9_223_372_036_854_775_807", "n = 9223372036854775807"),
        ("n: Int", "n != -9_223_372_036_854_775_807 - 1", "n = -9223372036854775808"),
        ("n: UInt8", "n != 255", "n = 255"),
        ("n: Int8", "n != -128", "n = -128"),
        ("n: UInt64", "n != 18_446_744_073_709_551_615", "n = 18446744073709551615"),
        ("n: Decimal", "n != 0", "n = 0"),
        ("n: Float", "n < 0.0 or n > 0.0", "n = 0"),
        ("t: Text", "not t.is_empty()", "t = \"\""),
        ("all: List<Int>", "not all.is_empty()", "all = []"),
        ("all: Map<Text, Int>", "not all.is_empty()", "all = [:]"),
        ("all: Set<Int>", "not all.is_empty()", "all = Set([])"),
        ("one: Option<Int>", "one != None", "one = None"),
        ("yes: Bool", "yes", "yes = false"),
    ];
    let code: String = kinds.iter().map(|(name, holds, _)| format!("test for any {name} {{ {holds} }}\n")).collect();
    let found = problems(&code);
    for (at, (_, _, shown)) in kinds.iter().enumerate() {
        assert!(found.contains(&format!("{}: test failed\n  with {shown}\n", at + 3)), "{shown} in:\n{found}");
    }
}

// @spec STR-064
#[test]
fn for_any_makes_every_kind_of_data() {
    passes(
        "type Size = Small | Large(extra: Int8)
type Line {
  size: Size
  price: Decimal
  tags: Set<Text>
}
type Name: Text \"A name.\"
type Tree = Leaf | Fork(left: List<Tree>, name: Option<Name>)
type Deep = Deeper(next: List<Deep>)
fn count(tree: Tree) -> Int {
  match tree {
    Leaf => 1
    Fork(left) => 1 + left.count
  }
}
test for any line: Line { line == line.copy(price: line.price) }
test for any tree: Tree, names: Map<Name, List<Decimal>> { count(tree) > 0 and names == names }
test for any a: Text, b: Text { \"{a}{b}\".contains(b) }
test for any deep: Deep, bytes: Bytes { deep == deep and bytes.count >= 0 }
",
    );
}

// @spec STR-065
#[test]
fn for_any_keeps_the_rules_of_a_type() {
    passes(
        "type Percent: Int \"A share.\"
  rule fits \"It is from 0 to 100.\" { value >= 0 and value <= 100 }
type Order {
  prices: List<Int>
  share: Percent
  rule not_empty \"It has a price.\" { prices.count > 0 }
}
test for any share: Percent { share.value >= 0 and share.value <= 100 }
test for any order: Order { order.prices.count > 0 and order.share.value <= 100 }
",
    );
    let found = problems("type Rare: Int \"Hard to find.\"\n  rule one \"It is this one.\" { value == 123_456_789 }\ntest for any rare: Rare { rare.value > 0 }\n");
    has(&found, "5: no value was found that keeps the rules of what this asks for");
}

// @spec STR-066
#[test]
fn for_any_picks_from_what_it_is_given() {
    passes(
        "test for any n in 1 to 100 { n >= 1 and n <= 100 }
test for any n in 5 until 6 { n == 5 }
test for any word in [\"a\", \"b\"] { word == \"a\" or word == \"b\" }
",
    );
    has(&problems("test for any n in 1 to 100 { n < 100 }\n"), "  with n = 100");
    has(&problems("test for any n in 3 to 100 { n > 50 }\n"), "  with n = 3");
    has(&problems("test for any word in [\"a\", \"b\"] { word == \"a\" }\n"), "  with word = \"b\"");
    has(&problems("test for any n in 5 until 5 { n == 5 }\n"), "  there is nothing to pick n from");
}

// @spec STR-068
#[test]
fn for_any_shows_the_simplest_that_fails() {
    let shown = |test: &str| problems(&format!("test for any {test}\n"));
    has(&shown("n: Int { n < 1_000 }"), "  with n = 1000");
    has(&shown("n: Int { n > -1_000 }"), "  with n = -1000");
    has(&shown("all: List<Int> { all.count < 3 }"), "  with all = [0, 0, 0]");
    has(&shown("a: Text, b: Text { a.is_empty() or b == \"\" }"), "  with a = \"a\", b = \"a\"");
    assert_eq!(
        problems("test for any n: Int, all: List<Int> {\n  const more = all.add(n)\n  more.count == all.count\n}\n"),
        format!("5: test failed\n  with n = 0, all = []\n  more.count gave 1\n  expected 0\n{GOAL}")
    );
}

// @spec STR-068
#[test]
fn for_any_catches_errors_and_bugs() {
    has(&problems(&format!("{PIPE}test for any n in 0 to 9 {{ half(n) >= 0 }}\n")), "  with n = 1");
    let found = problems("fn next(n: Int) -> Int { n + 1 }\ntest for any n: Int { next(n) > n }\n");
    has(&found, "4: this test stopped before it finished");
    has(&found, "  with n = 9223372036854775807");
}

// @spec STR-067
#[test]
fn for_any_tries_the_same_values_each_time() {
    let folder = Folder::with("try.lid", format!("{TOP}test for any a: Text, b: List<Int> {{ a.bytes.count < 5 or b.count < 3 }}\n"));
    let first = folder.lidra(&["check", "try.lid"]).err;
    assert!(first.contains("  with a = "), "{first}");
    assert_eq!(folder.lidra(&["check", "try.lid"]).err, first);
}

// @spec STR-052
#[test]
fn a_test_whose_values_are_the_same_does_not_run_again() {
    let folder = Folder::with("try.lid", format!("{TOP}fn two() -> Int {{ 2 }}\ntest for any n: Int {{ two() != n or n == 2 }}\ntest system.Files.mock([:]).inside(\"a\").read_text(\"b\") fails NoSuchFile\n"));
    assert!(folder.lidra(&["check", "try.lid"]).out.ends_with("2 tests (2 run)\n"));
    assert!(folder.lidra(&["check", "try.lid"]).out.ends_with("2 tests (unchanged)\n"));
}
