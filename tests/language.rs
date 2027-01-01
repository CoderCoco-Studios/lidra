//! What a Lidra file may say and what it means: docs/intent/language.

mod common;
use common::*;

// Files and names

// @spec LANG-001
#[test]
fn accepts_goals_then_a_module_then_functions_and_tests_in_any_order() {
    whole_file_passes(HELLO);
    passes("test a() == \"x\"\nfn a() -> Text { \"x\" }\ntest a() == \"x\"");
    whole_file_passes("module M \"One.\"\nfn a() -> Int { 1 }");
}

// @spec LANG-001
#[test]
fn accepts_windows_line_endings_and_a_byte_order_mark() {
    whole_file_passes(&format!("\u{feff}{}", HELLO.replace('\n', "\r\n")));
}

// @spec LANG-002
#[test]
fn rejects_a_file_that_does_not_start_with_one_module() {
    let start = "1: a file starts with its module or app line";
    has(&whole_file_problems(""), start);
    has(&whole_file_problems("fn a() -> Text { \"\" }"), start);
    has(&whole_file_problems("rule a \"One.\"\nmodule M \"Two.\""), start);
    has(&problems("module Other \"Other.\""), "3: a file has only one module or app");
}

// @spec LANG-002
#[test]
fn shows_the_first_line_for_a_goal_with_a_name() {
    let shown = |code: &str, line: &str| {
        let found = whole_file_problems(code);
        assert_eq!(found, format!("1: a file starts with its module or app line, which holds its goal\n  try: {line}\n"));
    };
    shown("goal A \"One.\"\n", "module A \"One.\"");
    shown("goal A \"One.\"\n  rule b \"Two.\"\n\nmodule M for A\n", "module M \"One.\"");
    shown("goal A in B \"Say \\\"hi\\\".\"\n\napp M for A on page, native window\n", "app M in B on page, native window \"Say \\\"hi\\\".\"");
}

// @spec LANG-001
#[test]
fn rejects_a_goal_that_stands_alone() {
    has(&problems("goal \"Late.\""), "3: a goal stands on a function or type, and the file's own on its first line");
}

// @spec LANG-003
#[test]
fn rejects_the_later_of_two_things_with_one_name() {
    has(&problems("fn a() -> Text { \"\" }\nfn a() -> Text { \"\" }"), "4: there is already a function called a");
    has(&problems("fn a(b: Text, b: Text) -> Text { b }"), "3: a already has a parameter called b");
}

// @spec LANG-004
#[test]
fn rejects_names_that_start_with_the_wrong_kind_of_letter() {
    has(&whole_file_problems("module m \"One.\""), "1: a module's name starts with a capital: m");
    has(&problems("fn Big() -> Text { \"\" }"), "3: a function's name starts with a small letter: Big");
    has(&problems("fn _a() -> Text { \"\" }"), "3: a function's name starts with a small letter: _a");
    has(&problems("fn a(Big: Text) -> Text { Big }"), "3: a parameter's name starts with a small letter: Big");
    has(&problems("fn a(b: text) -> Text { b }"), "3: there is no type called text");
}

// @spec LANG-005
#[test]
fn allows_a_function_to_be_used_above_its_definition() {
    assert_eq!(printed("fn main(t: system.Terminal) { t.print(late()) }\nfn late() -> Text { \"late\" }"), "late\n");
}

// @spec LANG-006
#[test]
fn rejects_comments_and_points_to_reasons() {
    let expected = "Lidra has no comments. Put the reason in a goal, rule or choice, where it is checked";
    has(&problems("// hi"), &format!("3: {expected}"));
    has(&problems("fn a() -> Text { \"\" } # hi"), &format!("3: {expected}"));
    passes("test \"// #\" == \"// #\"");
}

// @spec LANG-007
#[test]
fn rejects_lidra_words_and_other_alphabets_as_names() {
    const WHERE: &str = ". Reasons stand above the { of what they are about, or at the top of the file";
    let words = "goal rule choice module app state action fn error test keeps fails fail try match if else";
    for word in words.split(' ') {
        has(&problems(&format!("fn {word}() -> Text {{ \"\" }}")), &format!("3: {word} is a Lidra word, so it cannot be a name{}", if ["goal", "rule", "choice"].contains(&word) { WHERE } else { "" }));
    }
    has(&problems("fn café() -> Text { \"\" }"), "3: names use only the letters a to z, digits and _, not é");
}

// Intent

// @spec LANG-010
#[test]
fn a_first_line_says_what_the_file_is_for() {
    assert_eq!(whole_file_problems("module M"), "1: M says neither what it is for nor which module it is in\n  try: module M \"What it is for.\"\n");
    has(&whole_file_problems("app M on page\n  state n: Int = 0"), "  try: app M \"What it is for.\"");
    has(&whole_file_problems("module M for G"), "1: M says neither what it is for nor which module it is in");
}

// @spec LANG-011
#[test]
fn rejects_a_module_with_no_code_and_none_in_it() {
    has(&whole_file_problems("module M \"One.\"\n  choice a \"Two.\""), "1: M holds no code, and no other module is in it");
}

// @spec LANG-012
#[test]
fn rejects_a_goal_that_says_nothing() {
    has(&whole_file_problems("module M \"\""), "1: module M does not say why");
    has(&whole_file_problems("module M \" \\n \""), "1: module M does not say why");
}

// Types and functions

// @spec LANG-020
#[test]
fn rejects_names_that_do_not_exist() {
    has(&problems("fn a() -> Text { nowhere }"), "3: nothing here is called nowhere");
    has(&problems("fn a() -> Text { nowhere() }"), "3: there is no function called nowhere");
    has(&problems("fn a() { nowhere.print(\"\") }"), "3: nothing here is called nowhere");
    has(&problems("fn a(t: system.Terminal) { t.shout(\"\") }"), "3: a system.Terminal cannot shout");
    has(&problems("fn a(b: Text) { b.print(\"\") }"), "3: a Text cannot print");
}

// @spec LANG-020
#[test]
fn says_when_a_function_is_named_without_being_called() {
    has(&problems("fn a() -> Text { b }\nfn b() -> Text { \"\" }"), "3: b is a function, so it needs parentheses");
}

// @spec LANG-021
#[test]
fn rejects_calls_that_do_not_fit() {
    let two = "fn two(a: Text, b: Text) -> Text { \"{a}{b}\" }\n";
    has(&problems(&format!("{two}test two(\"\") == \"\"")), "4: two needs 2 values, but got 1");
    has(&problems(&format!("{two}test two(a: \"\", b: \"\", \"\") == \"\"")), "4: two needs 2 values, but got 3");
    has(&problems(&format!("{two}fn b(t: system.Terminal) -> Text {{ two(a: \"\", b: t) }}")), "4: two needs a Text for b, but got a system.Terminal");
    has(&problems(&format!("{two}fn b(t: system.Terminal) -> Text {{ two(a: t.print(\"\"), b: \"\") }}")), "4: two needs a Text for a, but got nothing");
    has(&problems("fn a(t: system.Terminal) { t.print() }"), "3: print needs 1 value, but got 0");
    has(&problems("fn a(t: system.Terminal) { t.print(t) }"), "3: print needs a Text, but got a system.Terminal");
}

// @spec LANG-022
#[test]
fn rejects_types_that_do_not_exist() {
    has(&problems("fn a(_: Number) -> Text { \"\" }"), "3: there is no type called Number");
}

// @spec LANG-023
#[test]
fn gives_back_the_last_expression() {
    assert_eq!(
        printed("fn say(t: system.Terminal) -> Text {\n  t.print(\"first\")\n  \"last\"\n}\nfn main(t: system.Terminal) { t.print(say(t)) }"),
        "first\nlast\n"
    );
}

// @spec LANG-024
#[test]
fn rejects_a_result_that_differs_from_the_declared_one() {
    has(&problems("fn a(t: system.Terminal) -> Text { t }"), "3: a should give a Text, but its last line gives a system.Terminal");
    has(&problems("fn a(t: system.Terminal) -> Text { t.print(\"\") }"), "3: a should give a Text, but its last line gives nothing");
    has(&problems("fn a() { \"x\" }"), "3: a gives a Text, but does not say so");
}

// @spec LANG-025
#[test]
fn rejects_a_value_nobody_uses() {
    has(&problems("fn a() -> Text {\n  \"lost\"\n  \"kept\"\n}"), "4: this gives a Text that nothing uses");
}

// @spec FLOW-043
#[test]
fn rejects_functions_that_call_themselves() {
    assert_eq!(problems("fn a() -> Text { a() }"), format!("3: a calls itself. Use a loop, or mark it recursive if its data is nested\n{GOAL}"));
    assert_eq!(
        problems("fn a() -> Text { b() }\nfn b() -> Text { c() }\nfn c() -> Text { b() }"),
        format!("4: b calls itself through c. Use a loop, or mark each of them recursive if their data is nested\n{GOAL}")
    );
}

// @spec LANG-027
#[test]
fn rejects_an_empty_function() {
    has(&problems("fn a() { }"), "3: a does nothing");
    has(&problems("fn a() -> Text {\n\n}"), "3: a does nothing");
}

// @spec LANG-001
#[test]
fn a_line_break_ends_an_expression_except_inside_parentheses() {
    passes("fn a(\n  b: Text,\n  c: Text\n) -> Text { \"{b}{c}\" }\ntest a(\n  b: \"x\",\n  c: \"y\"\n) == \"xy\"");
    has(&problems("fn a() -> Text { \"x\" \"y\" }"), "3: expected a line break or }, but found \"y\"");
    has(&problems("test \"a\"\n== \"a\""), "3: expected fn, action, type, error, const or test, but found the end of the line");
}

// Text and printing

// @spec LANG-030
#[test]
fn inserts_values_into_text() {
    passes("fn a(b: Decimal) -> Text { \"{b * 2} { c(b) }\" }\nfn c(b: Decimal) -> Text { \"<{b}>\" }\ntest a(1.50) == \"3 <1.5>\"");
    passes("fn a(b: Text, c: Text) -> Text { \"{b}-{c}{b}\" }\ntest a(b: \"é\", c: \"\") == \"é-é\"");
}

// @spec LANG-031
#[test]
fn rejects_anything_else_in_braces() {
    has(&problems("fn a() -> Text { \"{b}\" }"), "3: nothing here is called b");
    has(&problems("fn a(t: system.Terminal) -> Text { \"{t}\" }"), "3: only a Text or a number can go in braces, and t is a system.Terminal");
    let only = "3: braces in a text hold a value, without quotes. For a plain brace, write \\{ or \\}";
    for text in ["{}", "{b c}", "{b(}", "{b", "}", "{{b}}", "{\"x\"}", "{//}"] {
        has(&problems(&format!("fn a(b: Text) -> Text {{ \"{text}\" }}")), only);
    }
    has(&whole_file_problems("module M \"{b}\""), "1: a reason is only words, so it has nothing to insert. For a plain brace, write \\{");
}

// @spec LANG-032
#[test]
fn reads_escapes() {
    assert_eq!(printed("fn main(t: system.Terminal) { t.print(\"\\\" \\\\ \\{ \\}\\nnext\") }"), "\" \\ { }\nnext\n");
}

// @spec LANG-033
#[test]
fn rejects_other_escapes_and_open_quotes() {
    has(&problems("test \"\\q\" == \"\""), "3: a text cannot hold \\q. It can hold \\\", \\\\, \\n, \\t, \\r, \\{, \\} and \\u{...}");
    has(&problems("test \"a == b\n"), "3: this text has no closing quote on its line");
    has(&problems("test \"a\\"), "3: this text has no closing quote on its line");
}

// @spec LANG-034
#[test]
fn prints_any_character_as_utf8() {
    let folder = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal) {{ t.print(\"é 👋 \0 ??/ %s\") }}"));
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "é 👋 \0 ??/ %s\n");
}

// @spec LANG-035
#[test]
fn works_out_values_from_left_to_right() {
    assert_eq!(
        printed(
            "fn say(t: system.Terminal, what: Text) -> Text {\n  t.print(what)\n  what\n}\n\
             fn both(a: Text, b: Text) -> Text { \"{a}{b}\" }\n\
             fn main(t: system.Terminal) { t.print(both(a: say(t, what: \"1\"), b: both(a: say(t, what: \"2\"), b: say(t, what: \"3\")))) }"
        ),
        "1\n2\n3\n123\n"
    );
}

/// Doubles a text 50 times, which no computer has room for.
fn too_big() -> String {
    format!("fn twice(a: Text) -> Text {{ \"{{a}}{{a}}\" }}\nfn huge() -> Text {{ {}\"x\"{} }}\n", "twice(".repeat(50), ")".repeat(50))
}

// @spec LANG-036
#[cfg(target_os = "linux")]
#[test]
fn says_when_it_runs_out_of_memory() {
    let folder = Folder::with("try.lid", format!("{TOP}{}fn main(t: system.Terminal) {{ t.print(huge()) }}", too_big()));
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    let ran = ran(std::process::Command::new("sh").current_dir(&folder.0).args(["-c", "ulimit -v 500000; ./try"]));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "", "this program ran out of memory\n"));
}

// @spec TOOL-018
#[cfg(target_os = "linux")]
#[test]
fn reports_a_test_that_stops_before_it_finishes() {
    let folder = Folder::with("try.lid", format!("{TOP}{}test \"a\" == \"a\"\ntest huge() == \"\"", too_big()));
    let script = format!("ulimit -v 3000000; '{}' intent try.lid", env!("CARGO_BIN_EXE_lidra"));
    let ran = ran(std::process::Command::new("sh").current_dir(&folder.0).args(["-c", &script]));
    assert_eq!(ran.code, 1);
    assert_eq!(ran.err, format!("try.lid:6:1: this test stopped before it finished\n  test huge() == \"\"\n  ^\n  this program ran out of memory\n{GOAL}"));
}

// Main and tests

// @spec LANG-040
#[test]
fn rejects_a_main_with_the_wrong_shape() {
    has(&problems("fn main() -> Text { \"\" }"), "3: main gives nothing back. It ends well, or with an error that it lists");
    has(&problems("fn main(a: Text) { b(a) }\nfn b(_: Text) { c() }\nfn c() { bug \"No.\" }"), "3: main asks for what the program may touch, such as a Terminal, and a Text is not that");
    has(&problems("fn main(t: system.Terminal, u: system.Terminal) {\n  t.print(\"\")\n  u.print(\"\")\n}"), "3: main already asks for a Terminal");
}

// @spec LANG-041
#[test]
fn rejects_a_call_to_main() {
    has(&problems("fn main(t: system.Terminal) { t.print(\"\") }\nfn a(t: system.Terminal) { main(t) }"), "4: only Lidra itself calls main");
}

// @spec LANG-042
#[test]
fn compares_every_character_of_a_test() {
    passes("test \"\" == \"\"");
    has(&problems("test \"a\" == \"a \""), "3: test failed");
    has(&problems("test \"a\0b\" == \"a\0c\""), "3: test failed");
}

// @spec LANG-043
#[test]
fn rejects_a_test_of_something_that_cannot_be_compared() {
    let none = "fn none() { bug \"No.\" }\n";
    has(&problems(&format!("{none}test none() == \"\"")), "4: == compares two of the same type, but this one compares nothing with a Text");
    has(&problems(&format!("{none}test none()")), "4: a test needs something that holds or not, but this gives nothing");
}

// @spec LANG-020
#[test]
fn copes_with_very_deep_calls() {
    let deep = 5000;
    passes(&format!("fn same(a: Text) -> Text {{ a }}\ntest {}\"x\"{} == \"x\"", "same(".repeat(deep), ")".repeat(deep)));
}
