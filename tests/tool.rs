//! The `lidra` command: docs/intent/tool.

mod common;
use common::*;
use std::fs;

const HELLO_GOAL: &str = "  module Hello: Greet someone. The smallest useful program.\n";

fn hello() -> Folder {
    Folder::with("hello.lid", HELLO)
}

// Commands

// @spec TOOL-001, TOOL-031
#[test]
fn check_counts_what_it_found() {
    let folder = hello();
    let first = folder.lidra(&["check", "hello.lid"]);
    assert_eq!((first.code, first.out.as_str(), first.err.as_str()), (0, "OK: 1 module, 2 functions, 1 test (1 run)\nnative: yes. page: no, it has no Screen. wasm: yes.\n", ""));
    assert_eq!(folder.lidra(&["check", "hello.lid"]).out, "OK: 1 module, 2 functions, 1 test (unchanged)\nnative: yes. page: no, it has no Screen. wasm: yes.\n");
}

// @spec TOOL-001
#[test]
fn check_counts_none_and_several() {
    let folder = Folder::with("try.lid", format!("{TOP}const one = 1\n"));
    folder.lidra(&["check", "try.lid"]);
    assert_eq!(folder.lidra(&["check", "try.lid"]).out, "OK: 1 module, 0 functions, 0 tests\n");
    folder.write("try.lid", format!("{TOP}test \"a\" == \"a\"\n"));
    folder.lidra(&["check", "try.lid"]);
    folder.write("try.lid", format!("{LAID_TOP}test \"a\" == \"a\"\ntest \"b\" == \"b\"\n"));
    assert_eq!(folder.lidra(&["check", "try.lid"]).out, "OK: 1 module, 0 functions, 2 tests (1 run, 1 unchanged)\n");
}

// @spec TOOL-002, TOOL-017
#[test]
fn run_prints_only_what_the_program_prints() {
    let ran = hello().lidra(&["run", "hello.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "Hello, world!\n", ""));
}

// @spec TOOL-002
#[cfg(target_os = "linux")]
#[test]
fn run_passes_on_the_programs_exit_code() {
    let ran = ran(hello().command().args(["run", "hello.lid"]).stdout(fs::File::create("/dev/full").unwrap()));
    assert_eq!((ran.code, ran.err.as_str()), (1, "This program could not print.\n"));
}

// @spec TOOL-003
#[test]
fn build_writes_a_program_that_runs_alone() {
    let folder = hello();
    fs::create_dir(folder.0.join("sub")).unwrap();
    fs::rename(folder.0.join("hello.lid"), folder.0.join("sub/hello.lid")).unwrap();
    for _ in 0..2 {
        let built = folder.lidra(&["build", "sub/hello.lid"]);
        assert_eq!((built.code, built.err.as_str()), (0, ""));
    }
    let program = folder.0.join(format!("sub/hello{}", std::env::consts::EXE_SUFFIX));
    let ran = ran(std::process::Command::new(program).env("PATH", ""));
    assert_eq!((ran.code, ran.out.as_str()), (0, "Hello, world!\n"));
}

// @spec TOOL-004
#[test]
fn a_problem_or_failing_test_stops_run_and_build() {
    for broken in [HELLO.replace("Hello, {name}", "Hello {name}"), HELLO.replace("(greeting(", "(greting(")] {
        let folder = Folder::with("hello.lid", broken);
        for command in ["run", "build"] {
            let ran = folder.lidra(&[command, "hello.lid"]);
            assert_eq!((ran.code, ran.out.as_str()), (1, ""));
            assert_ne!(ran.err, "");
            assert_eq!(folder.names(), ["hello.lid"]);
        }
    }
}

// @spec TOOL-005
#[test]
fn run_and_build_need_a_main() {
    let folder = Folder::with("try.lid", format!("{TOP}const one = 1\n"));
    for command in ["run", "build"] {
        let ran = folder.lidra(&[command, "try.lid"]);
        assert_eq!((ran.code, plain(&ran.err)), (1, format!("1: there is no main to run\n  try: fn main(terminal: system.Terminal) {{ ... }}\n{GOAL}")));
    }
}

// @spec TOOL-007
#[test]
fn run_hands_the_words_to_the_program() {
    let code = "fn main(terminal: system.Terminal, settings: system.Settings) {\n  for word in settings.words { terminal.print(\"[{word}]\") }\n}\n";
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let ran = folder.lidra(&["run", "try.lid", "two words", "--all", "", "last.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "[two words]\n[--all]\n[]\n[last.lid]\n", ""));
}

// @spec TOOL-006
#[test]
fn leaves_nothing_else_behind() {
    let folder = hello();
    folder.write("bad.lid", HELLO.replace("Hello, {name}", "Hello {name}"));
    let temp = Folder::new();
    for (command, file) in [("check", "hello.lid"), ("run", "hello.lid"), ("build", "hello.lid"), ("run", "bad.lid")] {
        ran(folder.command().args([command, file]).env("TMPDIR", &temp.0).env("TEMP", &temp.0).env("TMP", &temp.0));
    }
    assert_eq!(temp.names(), [""; 0]);
    let built = format!("hello{}", std::env::consts::EXE_SUFFIX);
    assert_eq!(folder.names(), [".lidra", "bad.lid", built.as_str(), "hello.lid"]);
}

// Remembered tests

const THREE: &str = "fn a() -> Text { b() }\nfn b() -> Text { \"b\" }\nfn c() -> Text { \"c\" }\ntest a() == \"b\"\ntest c() == \"c\"\n";

/// A goal and module in the layout, after which the code starts on line 5.
const LAID_TOP: &str = "module Try \"Try something.\"\n\n";

fn check(folder: &Folder, code: &str) -> String {
    folder.write("try.lid", format!("{LAID_TOP}{code}"));
    let ran = folder.lidra(&["check", "try.lid"]);
    if ran.code == 0 { ran.out } else { plain(&ran.err) }
}

// @spec TOOL-030
#[test]
fn runs_a_test_again_only_when_something_it_reaches_changes() {
    let folder = Folder::new();
    assert_eq!(check(&folder, THREE), "OK: 1 module, 3 functions, 2 tests (2 run)\n");
    assert_eq!(check(&folder, &THREE.replace("test a", "\ntest a")), "OK: 1 module, 3 functions, 2 tests (unchanged)\n");
    let reached = THREE.replace("{ \"b\" }", "{ d() }") + "fn d() -> Text { \"b\" }\n";
    assert_eq!(check(&folder, &reached), "OK: 1 module, 4 functions, 2 tests (1 run, 1 unchanged)\n");
    let the_test = reached.replace("test c() == \"c\"", "test \"c\" == c()");
    assert_eq!(check(&folder, &the_test), "OK: 1 module, 4 functions, 2 tests (1 run, 1 unchanged)\n");
}

// @spec TOOL-030
#[test]
fn notices_a_change_that_breaks_a_remembered_test() {
    let folder = Folder::new();
    check(&folder, THREE);
    has(&check(&folder, &THREE.replace("{ \"b\" }", "{ \"x\" }")), "6: test failed");
}

// @spec TOOL-031
#[test]
fn run_and_build_use_remembered_tests() {
    // With no Clang, only a command that runs no tests and builds nothing can work.
    let folder = hello();
    for command in ["run", "build"] {
        assert_eq!(folder.lidra(&[command, "hello.lid"]).code, 0);
        let ran = ran(folder.command().args(["check", "hello.lid"]).env("PATH", ""));
        assert_eq!(ran.out, "OK: 1 module, 2 functions, 1 test (unchanged)\nnative: yes. page: no, it has no Screen. wasm: yes.\n");
        fs::remove_dir_all(folder.0.join(".lidra")).unwrap();
    }
}

// @spec TOOL-032
#[test]
fn check_all_runs_every_test() {
    let folder = hello();
    for args in [["check", "--all", "hello.lid"], ["check", "hello.lid", "--all"]] {
        assert_eq!(folder.lidra(&args).out, "OK: 1 module, 2 functions, 1 test (1 run)\nnative: yes. page: no, it has no Screen. wasm: yes.\n");
    }
}

// @spec TOOL-033
#[test]
fn never_remembers_a_failing_test() {
    let folder = Folder::new();
    let one_fails = THREE.replace("test c() == \"c\"", "test c() == \"x\"");
    for _ in 0..2 {
        has(&check(&folder, &one_fails), "7: test failed");
    }
    assert_eq!(check(&folder, THREE), "OK: 1 module, 3 functions, 2 tests (1 run, 1 unchanged)\n");
}

// @spec TOOL-034
#[test]
fn carries_on_when_its_memory_is_damaged_or_cannot_be_written() {
    let folder = hello();
    folder.lidra(&["check", "hello.lid"]);
    for file in names(&folder.0.join(".lidra")) {
        fs::write(folder.0.join(".lidra").join(file), b"\xff\x00 nonsense\n").unwrap();
    }
    assert_eq!(folder.lidra(&["check", "hello.lid"]).out, "OK: 1 module, 2 functions, 1 test (1 run)\nnative: yes. page: no, it has no Screen. wasm: yes.\n");
    assert_eq!(folder.lidra(&["check", "hello.lid"]).out, "OK: 1 module, 2 functions, 1 test (unchanged)\nnative: yes. page: no, it has no Screen. wasm: yes.\n");
    fs::remove_dir_all(folder.0.join(".lidra")).unwrap();
    folder.write(".lidra", "in the way");
    let ran = folder.lidra(&["check", "hello.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "OK: 1 module, 2 functions, 1 test (1 run)\nnative: yes. page: no, it has no Screen. wasm: yes.\n", ""));
}

// @spec TOOL-036
#[test]
fn a_built_program_holds_no_tests() {
    let folder = hello();
    folder.write("hello.lid", format!("{HELLO}test greeting(\"zebra\") == \"Hello, zebra!\"\n"));
    assert_eq!(folder.lidra(&["build", "hello.lid"]).code, 0);
    let program = fs::read(folder.0.join(format!("hello{}", std::env::consts::EXE_SUFFIX))).unwrap();
    assert!(!program.windows(5).any(|part| part == b"zebra"));
}

// Messages

// @spec TOOL-010, TOOL-011, TOOL-012
#[test]
fn a_failing_test_shows_both_texts_and_the_goal() {
    let ran = Folder::with("hello.lid", HELLO.replace("Hello, {name}", "Hello {name}")).lidra(&["run", "hello.lid"]);
    assert_eq!(
        ran.err,
        format!("hello.lid:4:1: test failed\n  test greeting(\"world\") == \"Hello, world!\"\n  ^\n  greeting(\"world\") gave \"Hello world!\"\n  expected \"Hello, world!\"\n{HELLO_GOAL}")
    );
}

// @spec TOOL-012
#[test]
fn a_failing_test_shows_hidden_characters() {
    let shown = problems("test \"a\\n\\\"\\{\u{1b}\" == \"\\\\\"");
    has(&shown, "  \"a\\n\\\"\\{\u{1b}\" gave \"a\\n\\\"\\{\\u{1b}\"");
    has(&shown, "  expected \"\\\\\"");
}

// @spec TOOL-013, TOOL-011
#[test]
fn reports_only_the_first_place_it_could_not_read() {
    assert_eq!(
        problems("fn a( -> Text { }\nfn b() -> Text { \"open }\n// c"),
        format!("3: expected a parameter's name or ), but found ->\n{GOAL}")
    );
    assert_eq!(whole_file_problems("module A One\n"), "1: A says neither what it is for nor which module it is in\n  try: module A \"What it is for.\"\n");
}

// @spec TOOL-014
#[test]
fn reports_every_checking_problem_in_line_order_and_runs_no_tests() {
    assert_eq!(
        problems("test one() == \"\"\nfn a() -> Text { two() }\ntest \"a\" == \"b\"\nfn Bad() { }"),
        format!(
            "3: there is no function called one\n{GOAL}\
             4: there is no function called two\n{GOAL}\
             6: a function's name starts with a small letter: Bad\n{GOAL}\
             6: Bad does nothing\n{GOAL}"
        )
    );
}

// @spec TOOL-015
#[test]
fn reports_every_failing_test() {
    let many: String = (0..40).map(|n| format!("test \"{n}\" == \"{}\"\n", if n % 2 == 0 { "no".into() } else { n.to_string() })).collect();
    let found = problems(&many);
    let lines: Vec<&str> = found.lines().filter(|line| line.ends_with("test failed")).collect();
    let expected: Vec<String> = (0..20).map(|n| format!("{}: test failed", 3 + n * 2)).collect();
    assert_eq!(lines, expected);
}

// @spec TOOL-016
#[test]
fn suggests_a_name_that_is_nearly_the_same() {
    let ran = Folder::with("hello.lid", HELLO.replace("(greeting(", "(greting(")).lidra(&["run", "hello.lid"]);
    assert_eq!(plain(&ran.err), format!("6: there is no function called greting\n  try: greeting\n{HELLO_GOAL}"));
    has(&problems("fn a(name: Text) -> Text { nmae }"), "  try: name");
    has(&problems("fn a(name: Text) -> Text { \"{nam}\" }"), "  try: name");
    has(&problems("fn a(b: text) -> Text { b }"), "  try: Text");
    has(&problems("fn a(t: system.Terminal) { t.prnt(\"\") }"), "  try: print");
    assert!(!problems("fn a(name: Text) -> Text { nam123 }").contains("try: name"));
}

// When the tool cannot work

fn cannot(folder: &Folder, args: &[&str]) -> String {
    let ran = folder.lidra(args);
    assert_eq!((ran.code, ran.out.as_str()), (2, ""), "{args:?}");
    ran.err
}

// @spec TOOL-020
#[test]
fn says_what_is_wrong_with_the_file_itself() {
    let folder = hello();
    folder.write("notes.txt", "");
    folder.write("bytes.lid", b"\xff");
    fs::create_dir(folder.0.join("folder.lid")).unwrap();
    assert_eq!(cannot(&folder, &["check", "gone.lid"]), "There is no file called gone.lid.\n");
    assert_eq!(cannot(&folder, &["check", "notes.txt"]), "A Lidra file's name ends in .lid, and notes.txt does not.\n");
    assert_eq!(cannot(&folder, &["check", "bytes.lid"]), "bytes.lid is not UTF-8 text.\n");
    assert!(cannot(&folder, &["check", "folder.lid"]).starts_with("folder.lid could not be read: "));
}

// @spec TOOL-021
#[test]
fn says_how_to_get_clang() {
    let folder = hello();
    for command in ["check", "run", "build"] {
        let ran = ran(folder.command().args([command, "hello.lid"]).env("PATH", ""));
        if HOLDS_ALL {
            assert_eq!(ran.code, 0, "{}", ran.err);
            continue;
        }
        assert_eq!(ran.code, 2);
        assert!(ran.err.starts_with("Lidra needs Clang, and it is not installed.\n  try: "), "{}", ran.err);
    }
}

// @spec TOOL-022
#[test]
fn lists_its_commands() {
    let folder = hello();
    let bad: [&[&str]; 7] = [
        &[],
        &["dance"],
        &["check"],
        &["check", "hello.lid", "hello.lid"],
        &["run", "--all", "hello.lid"],
        &["check", "--fast", "hello.lid"],
        &["dance", "hello.lid"],
    ];
    for args in bad {
        let said = cannot(&folder, args);
        for command in ["lidra check", "lidra run", "lidra build", "lidra intent"] {
            assert!(said.contains(command), "{said}");
        }
    }
}

// @spec TOOL-023
#[cfg(unix)]
#[test]
fn owns_up_when_clang_rejects_its_c() {
    let folder = hello();
    // A child process writes the script, so that no other test's child can hold it open for writing.
    let script = "printf '#!/bin/sh\\necho bad C >&2\\nexit 1\\n' > clang && chmod +x clang";
    assert!(std::process::Command::new("sh").current_dir(&folder.0).args(["-c", script]).status().unwrap().success());
    let ran = ran(folder.command().args(["run", "hello.lid"]).env("PATH", &folder.0));
    if HOLDS_ALL {
        assert_eq!(ran.code, 0, "{}", ran.err);
        return;
    }
    assert_eq!((ran.code, ran.err.as_str()), (2, "Clang could not build this. That is a fault in Lidra or its setup, not in your file.\nbad C\n"));
}

// Rules without a test

const UNPROVED: &str = "module Try \"One.\"\n  rule never \"It never fails.\"\n  rule always \"It always works.\"\n  choice why \"A choice may have no test.\"\nfn main(t: system.Terminal) { t.print(\"ran\") }\ntest always: 1 == 1\n";

fn missing(warning: &str) -> String {
    format!("try.lid:2:8: {warning}rule never has no test\n    rule never \"It never fails.\"\n         ^\n  module Try: One.\n")
}

// @spec TOOL-040
#[test]
fn run_and_build_warn_every_time_about_a_rule_without_a_test() {
    let folder = Folder::with("try.lid", UNPROVED);
    for _ in 0..2 {
        let ran = folder.lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.out.as_str(), ran.err), (0, "ran\n", missing("warning: ")));
        let built = folder.lidra(&["build", "try.lid"]);
        assert_eq!((built.code, built.err), (0, missing("warning: ")));
    }
    folder.write("try.lid", format!("{UNPROVED}test never: 2 == 2\n"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "ran\n", ""));
}

// @spec TOOL-041, TOOL-042
#[test]
fn test_fails_while_a_rule_has_no_test() {
    let folder = Folder::with("try.lid", UNPROVED);
    for _ in 0..2 {
        let ran = folder.lidra(&["test", "try.lid"]);
        assert_eq!((ran.code, ran.out.as_str(), ran.err), (1, "", missing("")));
    }
    folder.write("try.lid", UNPROVED.replace("1 == 1", "1 == 2"));
    let both = folder.lidra(&["test", "try.lid"]);
    assert_eq!(both.code, 1);
    assert!(both.err.contains("test failed") && both.err.contains("rule never has no test"), "{}", both.err);
    folder.write("try.lid", format!("{UNPROVED}test never: 2 == 2\n"));
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.starts_with("OK: 1 module, 1 function, 2 tests"), "{}", ran.out);
    assert!(folder.lidra(&["test", "--all", "try.lid"]).out.contains("2 tests (2 run)"));
}

// Each of these stood in the way of an agent in the trial of docs/trials/agents.
// @spec TOOL-019
#[test]
fn a_mistake_that_agents_made_gets_a_way_out() {
    let nothing = "error Bad \"Bad.\"\nfn go(n: Int) fails Bad {\n  if n > 0 { fail Bad }\n}\n";
    let cases = [
        ("fn main(t: system.Terminal) { t.print(\"\") }\nfn a(t: system.Terminal) { main(t) }", "4: only Lidra itself calls main", "try: move what main does to a function that both can call"),
        ("fn a(e: List<Text>) -> Text {\n  match Int(\"x\") {\n    n => \"{n}\"\n    NotANumber as why => \"{why}\"\n  }\n}", "6: only a Text or a number can go in braces, and why is a NotANumber", "try: {why.message}"),
        ("fn a(d: Date) -> Text { \"{d}\" }", "3: only a Text or a number can go in braces, and d is a Date", "try: {d.to_text()}"),
        ("fn a(d: List<Text>) -> Text { \"{d}\" }", "3: only a Text or a number can go in braces, and d is a List<Text>", "try: a const on a line before, with d.join(\", \")"),
        ("fn a(d: Text) -> List<Date> fails BadJson { try Json.read<List<Date>>(d) }", "3: a call does not write its types. Give the name that holds the result a type, such as const found: List<Text> = ...", ""),
        ("const a = fn(n: Int) -> Int { n }", "3: a function without a name does not say what it gives. Lidra works it out", "try: take -> and the type out"),
        ("fn a() -> List<Int> { (0 to 9).map(fn(n) { n }) }", "3: a range cannot map", "try: a for over the range, which adds to a var"),
    ];
    for (code, problem, way_out) in cases {
        let found = problems(code);
        has(&found, problem);
        assert!(way_out.is_empty() || shown(code).contains(&format!("\n  {way_out}\n")), "no {way_out:?} in\n{}", shown(code));
    }
    for (body, problem, way_out) in [
        ("fn a() -> Bool {\n  match go(1) {\n    Bad => false\n    _ => true\n  }\n}", "10: go(1) gives nothing, so its branches are only errors", "try: take this branch out. What follows the match runs when nothing went wrong"),
        ("test {\n  go(1) fails Bad\n}", "8: fails stands only in a test of one line", "try: test go(1) fails Bad"),
    ] {
        has(&problems(&format!("{nothing}{body}")), problem);
        assert!(shown(&format!("{nothing}{body}")).contains(&format!("\n  {way_out}\n")), "{}", shown(&format!("{nothing}{body}")));
    }
}

/// Everything the tool says about code after a goal and module.
fn shown(code: &str) -> String {
    Folder::with("try.lid", format!("{TOP}{code}")).lidra(&["intent", "try.lid"]).err
}

// @spec SYS-043
#[test]
fn a_program_is_not_signed_without_a_certificate() {
    let folder = Folder::with("hello.lid", HELLO);
    // Nobody signs here, so there is no certificate, and mostly no tool.
    let ran = folder.lidra(&["build", "hello.lid", "--sign"]);
    assert_eq!((ran.code, ran.out.as_str()), (2, ""), "{}", ran.err);
    let says = if cfg!(target_os = "linux") { "Linux asks for no signature" } else { "Lidra could not sign the program" };
    assert!(ran.err.contains(says), "{}", ran.err);
    assert!(!folder.0.join(PROGRAM.replace("try", "hello")).exists());
}

// @spec SYS-044
#[test]
fn a_package_file_holds_no_certificate_or_password() {
    let folder = Folder::with("hello.lid", HELLO);
    for line in ["certificate \"mine.pfx\"", "password \"secret\""] {
        folder.write("project.lid", format!("project Hello\n  {line}\n"));
        assert_eq!(folder.lidra(&["check", "hello.lid"]).code, 1, "{line}");
    }
}

// @spec SYS-043
#[cfg(target_os = "macos")]
#[test]
fn a_program_is_signed_and_shown_to_apple() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::with("hello.lid", HELLO);
    fs::create_dir(folder.0.join("tools")).unwrap();
    for tool in ["codesign", "ditto", "xcrun"] {
        // A Mac asks xcrun for more than signing.
        let text = if tool == "xcrun" { "[ \"$1\" = notarytool ] || exec /usr/bin/xcrun \"$@\"\necho \"  status: $VERDICT\"" } else { "" };
        folder.write(&format!("tools/{tool}"), format!("#!/bin/sh\n{text}\necho {tool} \"$@\" >> \"$SEEN\"\n"));
        fs::set_permissions(folder.0.join("tools").join(tool), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:{}", folder.0.join("tools").display(), std::env::var("PATH").unwrap());
    let seen = folder.0.join("seen");
    let build = |verdict: &str| ran(folder.command().args(["build", "hello.lid", "--sign"]).env("PATH", &path).env("SEEN", &seen).env("VERDICT", verdict));
    let refused = build("Invalid");
    assert_eq!(refused.code, 2);
    assert!(refused.err.contains("status: Invalid"), "{}", refused.err);
    assert!(!folder.0.join("hello").exists());
    let built = build("Accepted");
    assert_eq!((built.code, built.err.as_str()), (0, ""));
    let seen = fs::read_to_string(seen).unwrap();
    assert!(seen.contains("codesign --force --options runtime --timestamp --sign Developer ID Application"), "{seen}");
}
