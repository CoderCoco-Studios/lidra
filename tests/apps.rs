//! Programs that remember: docs/intent/apps.

mod common;
use common::*;

const RULE: &str = "  rule safe_divide: Dividing by zero shows a message and keeps the total.\n  app Calculator: Quick sums in the terminal, with a running total.\n";

fn calculator(change: impl Fn(&str) -> String) -> Folder {
    let changed = change(CALCULATOR);
    Folder::with("calculator.lid", changed)
}

fn conversation(lines: &str) -> String {
    let ran = calculator(str::to_string).typed(lines);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    ran.out
}

/// Swaps one piece of the calculator for another.
fn swap(from: &str, to: &str) -> Folder {
    assert_eq!(CALCULATOR.matches(from).count(), 1, "{from}");
    calculator(|code| code.replace(from, to))
}

// The calculator, as its picture shows it

// @spec APP-001, APP-010, APP-012, APP-030, APP-031, APP-034, ERR-010
#[test]
fn the_calculator_keeps_a_running_total() {
    assert_eq!(
        conversation("2\n+ 3\n* 4\n/ 0\n-3\n/ 3\nhello\nclear\n"),
        "2\n5\n20\nCan't divide by 0. Still 20.\n17\n5.6666666667\n\"hello\" is not a number.\n0\n"
    );
    assert_eq!(conversation("1\n/ 3\n* 3"), "1\n0.3333333333\n1\n");
    assert_eq!(conversation(""), "");
}

// @spec TOOL-001, APP-040, APP-042
#[test]
fn the_calculators_tests_pass() {
    let folder = calculator(str::to_string);
    assert_eq!(folder.lidra(&["check", "calculator.lid"]).out, "OK: 1 app, 4 functions, 6 actions, 3 tests (3 run)\nnative: yes. page: no, it has no Screen. wasm: yes.\n");
    assert_eq!(folder.lidra(&["check", "calculator.lid"]).out, "OK: 1 app, 4 functions, 6 actions, 3 tests (unchanged)\nnative: yes. page: no, it has no Screen. wasm: yes.\n");
    folder.write("calculator.lid", format!("\n\n{CALCULATOR}"));
    assert_eq!(folder.lidra(&["check", "calculator.lid"]).out, "Put calculator.lid in Lidra's layout: 2 lines changed.\nOK: 1 app, 4 functions, 6 actions, 3 tests (unchanged)\nnative: yes. page: no, it has no Screen. wasm: yes.\n");
}

// @spec APP-024
#[test]
fn dropping_the_zero_check_shows_the_rule() {
    let ran = swap("  if n == 0 { fail CannotDivide(shown(total)) }\n", "").lidra(&["check", "calculator.lid"]);
    assert_eq!(
        plain(&ran.err),
        format!(
            "14: divide lists CannotDivide, but never gives it back\n{RULE}\
             17: total / n can fail with DivideByZero, and divide does not list it\n{RULE}"
        )
    );
}

// @spec APP-024, APP-043
#[test]
fn hiding_the_message_fails_the_rules_test() {
    let folder = calculator(|code| {
        code.replace("  if n == 0 { fail CannotDivide(shown(total)) }\n  total = total / n", "  if n == 0 { total = 0 } else { total = total / n }")
            .replace("Decimal) fails CannotDivide", "Decimal)")
    });
    let ran = folder.lidra(&["run", "calculator.lid"]);
    assert_eq!(ran.code, 1);
    assert_eq!(plain(&ran.err), format!("44: test failed\n  after \"/ 0\" it showed \"0\"\n  expected \"Can't divide by 0. Still 8.\"\n{RULE}"));
}

// @spec APP-023
#[test]
fn deleting_the_test_lists_the_rule_as_not_proved() {
    let folder = swap("test safe_divide: typing [\"8\", \"/ 0\"] shows [\"8\", \"Can't divide by 0. Still 8.\"]\n", "");
    let ran = folder.lidra(&["check", "calculator.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(
        ran.out,
        "OK: 1 app, 4 functions, 6 actions, 2 tests (2 run)\nNot proved yet:\n  rule safe_divide: Dividing by zero shows a message and keeps the total.\nnative: yes. page: no, it has no Screen. wasm: yes.\n"
    );
    assert_eq!(folder.lidra(&["build", "calculator.lid"]).code, 0);
}

// @spec APP-060
#[test]
fn intent_shows_what_keeps_and_proves_each_rule() {
    let ran = calculator(str::to_string).lidra(&["intent", "calculator.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(
        ran.out,
        "app Calculator: Quick sums in the terminal, with a running total.
  rule safe_divide: Dividing by zero shows a message and keeps the total.
    kept by action divide
    proved by the test on line 45
  choice in_order: 2, then + 3, then * 4 gives 20. Math-class order (14) lost: people expect a running total.
    no code says it keeps this
    proved by the test on line 44
  choice ten_places: Shows up to 10 decimal places. All 34 digits lost: too long to read. The total still keeps them.
    kept by fn shown
    proved by the test on line 46
app Calculator
  state total: Decimal
  action set(n: Decimal)
  action add(n: Decimal)
  action subtract(n: Decimal)
  action multiply(n: Decimal)
  action divide(n: Decimal) keeps safe_divide
  action clear()
"
    );
    let broken = swap("total == 20", "total == 14").lidra(&["intent", "calculator.lid"]);
    assert_eq!((broken.code, broken.out.as_str()), (1, ""));
    has(&plain(&broken.err), "44: test failed");
    let two = "module A \"One.\"\n  rule r \"Two.\"\ntest r: 1 == 1\ntest r: 2 == 2\n";
    has(&Folder::with("a.lid", two).lidra(&["intent", "a.lid"]).out, "    proved by the tests on lines 3 and 4");
    let none = "module A \"One.\"\n  rule r \"Two.\"\nconst one = 1\n";
    has(&Folder::with("a.lid", none).lidra(&["intent", "a.lid"]).out, "    not proved yet");
}

// App and state

// @spec APP-001
#[test]
fn a_file_has_one_app_or_module() {
    has(&app_problems("module Try \"Try.\""), "6: a file has only one module or app");
    has(&app_problems("fn a() -> Text { \"\" }\nstate late: Text = \"\""), "7: state lines come straight after the app line");
    has(&whole_file_problems("module A \"One.\"\n  state x: Text = \"\""), "2: state lines come straight after the app line");
    has(&whole_file_problems("app Text \"One.\"\n  state x: Text = \"\""), "1: there is already a type called Text");
    has(&whole_file_problems("app a \"One.\"\n  state x: Text = \"\""), "1: an app's name starts with a capital: a");
}

// @spec APP-002, APP-005
#[test]
fn a_state_has_a_starting_value_of_its_type() {
    let of = |state: &str| whole_file_problems(&format!("app A \"One.\"\n{state}"));
    has(&of("state x: Decimal"), "2: expected =, but found the end of the file");
    has(&of("state x: Decimal = \"0\""), "2: x should start as a Decimal, but this gives a Text");
    has(&of("state x: system.Terminal = 0"), "2: a state holds only data, and a system.Terminal is not data");
    has(&of("state x: Decimal = 0\nstate x: Decimal = 0"), "3: there is already a state called x");
    has(&of("state X: Decimal = 0"), "2: a state's name starts with a small letter: X");
    has(&of("state x: Decimal = Decimal(\"a\")"), "2: Decimal(\"a\") can fail with NotANumber, and a starting value cannot");
    has(&of(""), "1: an app remembers something, so it needs a state. Without one, use module");
    app_passes("action a() { note = \"x\" }\ntest after [] total == 0\ntest after [] note == \"none\"");
}

// @spec APP-003
#[test]
fn only_an_action_changes_state() {
    has(&app_problems("fn a() { total = 1 }"), "6: only an action can change total");
    has(&app_problems("action a(n: Decimal) { n = 1 }"), "6: n is a parameter, so it never changes");
    has(&app_problems("action a() { totl = 1 }"), "6: there is no state called totl");
    has(&app_problems("action a() { total = \"1\" }"), "6: total holds a Decimal, but this gives a Text");
}

// @spec APP-004
#[test]
fn a_function_sees_state_only_through_the_app() {
    has(&app_problems("fn a() -> Decimal { total }"), "6: total is state, so a function sees it only through a parameter of type Try");
    app_passes("fn a(app_now: Try) -> Text { \"{app_now.total} {app_now.note}\" }");
    has(&app_problems("fn a(it: Try) -> Decimal { it.totl }"), "6: the app has no state called totl");
    has(&app_problems("fn a(it: Try) -> Decimal { it.totl }"), "  try: total");
}

// Actions

// @spec APP-010, APP-011, ERR-010
#[test]
fn an_action_that_fails_changes_nothing() {
    let code = "error Odd \"Odd.\"\naction both(n: Decimal) fails Odd {\n  total = n\n  note = \"n is {n}\"\n  if n == 3 { fail Odd }\n}\n\
                fn read(line: Text) -> Action fails NotANumber { both(try Decimal(line)) }\n\
                fn show(it: Try) -> Text { \"{it.total}, {it.note}\" }\nfn main(t: system.Terminal) { t.run(read, show) }\n";
    app_passes(&format!("{code}test after [both(1), both(2)] note == \"n is 2\"\ntest typing [\"1\", \"3\", \"x\", \"4\"] shows [\"1, n is 1\", \"Odd.\", \"\\\"x\\\" is not a number.\", \"4, n is 4\"]"));
    // The state after a failure is the one from before it.
    let folder = Folder::with("try.lid", format!("{APP}{}", code.replace("fn read(line: Text) -> Action fails NotANumber {", "action look() { note = note }\nfn read(line: Text) -> Action fails NotANumber {\n  if line == \"look\" { look() } else {").replace("(line)) }", "(line)) }\n}")));
    assert_eq!(folder.typed("1\n3\nlook\n").out, "1, n is 1\nOdd.\n1, n is 1\n");
}

// @spec APP-012, LANG-042
#[test]
fn an_action_outside_an_action_is_a_value() {
    let code = "action add(n: Decimal, why: Text) {\n  total = total + n\n  note = why\n}\nfn read(line: Text) -> Action { add(n: 1, why: line) }\n";
    app_passes(&format!("{code}test read(\"a\") == add(n: 1.0, why: \"a\")"));
    let shown = app_problems(&format!("{code}test read(\"a\\\"\") == add(n: 2, why: \"b\")"));
    has(&shown, "  read(\"a\\\"\") gave add(n: 1, why: \"a\\\"\")");
    has(&shown, "  expected add(n: 2, why: \"b\")");
}

// @spec APP-013
#[test]
fn an_action_gives_nothing_back_and_calls_no_other() {
    has(&app_problems("action a() -> Text { \"\" }"), "6: an action changes state and gives nothing back");
    has(&app_problems("action a() { total = 1 }\naction b() { a() }"), "7: an action cannot call another action: a");
    has(&app_problems("action a() { \"x\" }"), "6: a gives a Text, but an action gives nothing back");
    has(&app_problems("action a(total: Decimal) { note = \"\" }"), "6: total is already a state, and one name means one thing");
    has(&app_problems("action a() { note = \"\" }\nfn a() -> Text { \"\" }"), "7: there is already an action called a");
    has(&app_problems("action a(t: system.Terminal) { t.print(\"\") }"), "6: an action holds only data, and a system.Terminal is not data");
}

// @spec APP-014
#[test]
fn an_action_needs_an_app() {
    has(&problems("action a() { total = 1 }"), "3: an action changes an app's state, and this file has a module, not an app");
}

// Rules and choices

// @spec APP-020, APP-021, APP-022
#[test]
fn rules_and_choices_have_names_and_reasons() {
    let of = |rules: &str, code: &str| whole_file_problems(&format!("module A \"One.\"\n{rules}\n\n{code}"));
    whole_file_passes("module A \"One.\"\n  rule a \"Two.\"\n\n  choice b \"Three.\"\nfn x() -> Text\n  keeps a, b\n{ \"\" }\ntest a: x() == \"\"\ntest b: x() == \"\"");
    has(&of("rule a", ""), "4: expected the rule's reason in quotes, but found the end of the file");
    has(&of("rule a \"\"", ""), "2: rule a does not say why");
    has(&of("choice a \"x\"\nrule a \"y\"", ""), "3: there is already a choice called a");
    has(&of("rule A \"x\"", ""), "2: a rule's name starts with a small letter: A");
    has(&of("rule tidy \"x\"", "fn x() -> Text\n  keeps tdy\n{ \"\" }"), "5: there is no rule or choice called tdy");
    has(&of("rule tidy \"x\"", "fn x() -> Text\n  keeps tdy\n{ \"\" }"), "  try: tidy");
    has(&of("rule tidy \"x\"", "test tdy: \"\" == \"\""), "4: there is no rule or choice called tdy");
    has(&problems("fn x() -> Int { 1 }\nrule a \"x\""), "4: rules and choices go under the module or app line, or on what they are about");
}

// The terminal

// @spec APP-030, APP-032, APP-037
#[test]
fn reads_each_line_without_the_spaces_around_it() {
    let code = "action say(line: Text) { note = \"{note}<{line}>\" }\nfn read(line: Text) -> Action { say(line) }\n\
                fn show(it: Try) -> Text { it.note }\nfn main(t: system.Terminal) {\n  t.print(\"Hi\")\n  t.run(read, show)\n  t.print(\"Bye\")\n}\n";
    let folder = Folder::with("try.lid", format!("{APP}{code}test typing [\" a \", \"\"] shows [\"none<a>\", \"\"]"));
    assert_eq!(folder.typed("  a b\t\r\n\n   \né").out, "Hi\nnone<a b>\nnone<a b><é>\nBye\n");
    assert_eq!(folder.typed(b"a\xffb\xe2\x82\n\xed\xa0\x80\n").out, "Hi\nnone<a\u{fffd}b\u{fffd}\u{fffd}>\nnone<a\u{fffd}b\u{fffd}\u{fffd}><\u{fffd}\u{fffd}\u{fffd}>\nBye\n");
}

// @spec APP-033
#[cfg(target_os = "linux")]
#[test]
fn shows_a_prompt_only_to_a_person() {
    let folder = calculator(str::to_string);
    assert_eq!(folder.lidra(&["build", "calculator.lid"]).code, 0);
    // `script` gives the program a terminal of its own.
    folder.write("typed.txt", "2\n+ 3\n\u{4}");
    let input = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
    let ran = ran(std::process::Command::new("script").current_dir(&folder.0).args(["-qec", "stty -echo; ./calculator", "/dev/null"]).stdin(input));
    assert!(ran.out.ends_with("> 5\r\n> \r\n"), "{:?}", ran.out);
}

// @spec APP-035
#[test]
fn run_needs_functions_of_the_right_shape() {
    let run = |functions: &str, args: &str| app_problems(&format!("fn main(t: system.Terminal) {{ t.run({args}) }}\naction a() {{ total = 1 }}\n{functions}"));
    let show = "fn show(it: Try) -> Text { it.note }\n";
    let read = "fn read(x: Text) -> Action { a() }\n";
    has(&run(show, "read: a, show: show"), "6: run needs a function that takes a Text and gives an Action for read, and a is not one");
    has(&run(show, "read: show, show: show"), "6: run needs a function that takes a Text and gives an Action for read, and show is not one");
    has(&run(read, "read: read, show: read"), "6: run needs a function that takes the app, gives a Text and cannot fail for show, and read is not one");
    has(&run(&format!("{read}fn show(it: Try) -> Text fails NotANumber {{ fail NotANumber(\"\") }}"), "read: read, show: show"), "6: run needs a function that takes the app, gives a Text and cannot fail for show, and show is not one");
    has(&run(show, "read: red, show: show"), "6: nothing here is called red");
    has(&run(show, "read: \"x\", show: show"), "6: run needs a function that takes a Text and gives an Action for read, and \"x\" is not one");
    let missing = run(&format!("{}{show}", read.replace("x:", "_:")), "show");
    assert_eq!(missing, format!("6: run needs a value for read\n  app Try: Try something.\n"));
    has(&problems("fn main(t: system.Terminal) { t.run(a, b) }"), "3: run needs an app, and this file has a module");
    has(&app_problems(&format!("{read}{show}fn main(t: system.Terminal) {{ read(t) }}")), "8: read needs a Text for x, but got a system.Terminal");
}

// @spec APP-011, ERR-022, TYPE-004
#[test]
fn a_bug_in_an_action_keeps_the_state_and_the_app_carries_on() {
    let big = format!("{}\n{}+ 1\n", "9".repeat(34), "square\n".repeat(9));
    let code = CALCULATOR.replace("action clear()", "action square() {\n  total = total * total\n}\naction clear()").replace("\"clear\" =>", "\"square\" => square()\n    \"clear\" =>");
    let ran = Folder::with("calculator.lid", code).typed(big);
    assert_eq!(ran.code, 0);
    let bug = "calculator.lid:22:11: total * total is too big for a Decimal\n  app Calculator: Quick sums in the terminal, with a running total.\n";
    assert_eq!(ran.err, bug.repeat(2));
    let lines: Vec<&str> = ran.out.lines().collect();
    assert_eq!(lines.len(), 9);
    assert_eq!(lines[7], lines[8]);
}

// @spec APP-036
#[cfg(target_os = "linux")]
#[test]
fn memory_does_not_grow_with_the_lines_typed() {
    let code = "action keep(line: Text) { note = \"{line}{line}\" }\nfn read(line: Text) -> Action { keep(line) }\nfn show(it: Try) -> Text { it.note }\nfn main(t: system.Terminal) { t.run(read, show) }";
    let folder = Folder::with("try.lid", format!("{APP}{code}"));
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    // 200,000 lines of 1,000 letters are 200 MB, and the program may use 20.
    let script = "yes $(printf '%01000d' 7) | head -200000 | (ulimit -v 20000; ./try) | tail -1 | wc -c";
    let ran = ran(std::process::Command::new("sh").current_dir(&folder.0).args(["-c", script]));
    assert_eq!((ran.out.trim(), ran.err.as_str()), ("2001", ""));
}

// Tests

// @spec APP-040, APP-041, STR-063
#[test]
fn after_runs_actions_and_compares_one_state() {
    let code = "action add(n: Decimal) fails DivideByZero {\n  if n == 0 { fail DivideByZero }\n  total = total + n\n}\n";
    app_passes(&format!("{code}test after [add(1), add(2)] total == 3\ntest after [add(1)] total == 1"));
    let shown = app_problems(&format!("{code}test after [\n  add(1)\n] total == 2"));
    has(&shown, "10: test failed");
    has(&shown, "  after [ add(1) ] total gave 1");
    has(&shown, "  expected 2");
    has(&app_problems(&format!("{code}test after [add(1), add(0)] total == 1")), "  add(0) gave back DivideByZero: Can't divide by 0.");
    has(&app_problems(&format!("{code}test after [add(1)] totl == 1")), "10: nothing here is called totl");
    has(&app_problems(&format!("{code}test after [1] total == 1")), "10: after needs actions, but this gives an Int");
    has(&app_problems(&format!("{code}test after [add(1)] total == \"1\"")), "10: == compares two of the same type, but this one compares a Decimal with a Text");
    has(&problems("test after [] total == 1"), "3: after needs an app, and this file has a module");
}

// @spec APP-042, APP-043, APP-044
#[test]
fn typing_runs_a_whole_conversation() {
    let more = |test: &str| {
        let ran = Folder::with("calculator.lid", format!("{CALCULATOR}{test}\n")).lidra(&["check", "calculator.lid"]);
        Ran { err: plain(&ran.err), ..ran }
    };
    let shown = more("test typing [\"1\", \"+ 1\", \"+ 1\"] shows [\"1\", \"3\", \"4\"]").err;
    has(&shown, "47: test failed");
    has(&shown, "  after \"+ 1\" it showed \"2\"");
    has(&shown, "  expected \"3\"");
    has(&more("test typing [\"1\"] shows [\"1\", \"3\"]").err, "47: typing has 1 line, but shows has 2");
    has(&more("test typing [1] shows [\"1\"]").err, "47: this list holds a Text, but this gives an Int");
    has(&app_problems("test typing [\"1\"] shows [\"1\"]"), "6: typing needs a main to run");
    assert_eq!(more("test typing [] shows []").code, 0);
}
