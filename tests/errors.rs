//! Errors that are given back: docs/intent/errors, and the conditions of docs/intent/apps.

mod common;
use common::*;

const BAD: &str = "error Bad(what: Text) \"{what} is bad.\"\nerror Worse \"Much worse.\"\n";

/// Code that follows two errors, so that its first line is line 5.
fn bad(code: &str) -> String {
    format!("{BAD}{code}")
}

// @spec ERR-001, ERR-005
#[test]
fn fail_ends_the_function_and_try_passes_it_up() {
    let code = bad(
        "fn a(t: Terminal, x: Text) -> Text fails Bad {\n  if x == \"x\" { fail Bad(x) }\n  t.print(\"after\")\n  x\n}\n\
         fn b(t: Terminal, x: Text) -> Text fails Bad {\n  const_free(t, x: try a(t, x: x))\n}\n\
         fn const_free(t: Terminal, x: Text) -> Text {\n  t.print(\"got {x}\")\n  x\n}\n\
         fn c(t: Terminal, x: Text) -> Text {\n  match b(t, x: x) {\n    y => y\n    Bad => \"handled\"\n  }\n}\n\
         fn main(t: Terminal) {\n  t.print(c(t, x: \"y\"))\n  t.print(c(t, x: \"x\"))\n}",
    );
    assert_eq!(printed(&code), "after\ngot y\ny\nhandled\n");
}

// @spec ERR-002
#[test]
fn rejects_an_error_that_is_not_listed() {
    has(&problems(&bad("fn a() -> Text { fail Worse }")), "5: a gives back Worse, but does not list it");
    let give = "fn a() -> Text fails Worse { fail Worse }\n";
    has(&problems(&bad(&format!("{give}fn b() -> Text {{ try a() }}"))), "6: a() can fail with Worse, and b does not list it");
    has(&problems("fn a(n: Decimal) -> Decimal { 1 / n }"), "3: 1 / n can fail with DivideByZero, and a does not list it");
    has(&problems(&bad(&format!("{give}fn main(t: Terminal) {{ t.print(a()) }}"))), "6: a() can fail with Worse, and main does not list it");
}

// @spec ERR-003
#[test]
fn rejects_a_listed_error_that_never_happens() {
    has(&problems(&bad("fn a() -> Text fails Worse { \"\" }")), "5: a lists Worse, but never gives it back");
    has(&problems(&bad("fn a() -> Text fails Worse, Worse { fail Worse }")), "5: a lists Worse twice");
    has(&problems(&bad("fn a() -> Text fails Wors { fail Worse }")), "  try: Worse");
}

// @spec ERR-004
#[test]
fn rejects_a_failing_call_that_is_not_handled() {
    let give = "fn a() -> Text fails Worse { fail Worse }\n";
    has(&problems(&bad(&format!("{give}fn b() -> Text fails Worse {{ a() }}"))), "6: a() can fail with Worse, so it needs try or match");
}

// @spec ERR-006
#[test]
fn a_match_needs_a_branch_for_the_value_and_each_error() {
    let give = "fn a(x: Text) -> Text fails Worse, Bad {\n  if x == \"\" { fail Worse }\n  fail Bad(x)\n}\n";
    let of = |branches: &str| problems(&bad(&format!("{give}fn b() -> Text {{\n  match a(\"\") {{\n{branches}\n  }}\n}}")));
    has(&of("x => x\nWorse => \"\""), "10: this match has no branch for Bad");
    has(&of("Bad => \"\"\nWorse => \"\""), "10: this match has no branch for the value, such as value => value");
    has(&of("x => x\nBad => \"\"\nWorse => \"\"\nDivideByZero => \"\""), "14: a(\"\") cannot fail with DivideByZero");
    has(&of("x => x\nBad => \"\"\nWorse => \"\"\nBad => \"\""), "14: this branch can never be reached");
    has(&of("x => x\n_ => \"\"\nBad => \"\"\nWorse => \"\""), "12: this branch can never be reached");
    has(&of("x => x\nBad => \"\"\nWorse => 1"), "13: this branch gives an Int, but an earlier one gives a Text");
    passes(&bad(&format!("{give}fn b() -> Text {{\n  match a(\"\") {{\n    _ => \"v\"\n    Bad => \"b\"\n    Worse => \"w\"\n  }}\n}}\ntest b() == \"w\"")));
    has(&problems("fn a() -> Text { match \"a\".b { _ => \"\" } }"), "3: a Text has no b");
}

// @spec ERR-007
#[test]
fn a_program_can_end_with_an_error() {
    let ran = Folder::with("try.lid", format!("{TOP}{BAD}fn main(t: Terminal) fails Bad {{\n  t.print(\"Hi\")\n  fail Bad(\"Milk\")\n}}")).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "Hi\n", "Milk is bad.\n"));
}

// @spec ERR-008
#[test]
fn an_unexpected_error_fails_a_test_and_shows_its_words() {
    let give = "fn a(x: Text) -> Text fails Bad { fail Bad(x) }\n";
    assert_eq!(
        problems(&bad(&format!("{give}test a(\"Milk\") == \"x\""))),
        format!("6: test failed\n  a(\"Milk\") gave back Bad: Milk is bad.\n{GOAL}")
    );
    passes(&bad(&format!("{give}test a(\"Milk\") fails Bad")));
    has(&problems(&bad(&format!("{give}test a(\"Milk\") fails Worse"))), "6: a(\"Milk\") cannot fail with Worse");
    let two = "fn a(x: Text) -> Text fails Bad, Worse { if x == \"\" { fail Worse } else { fail Bad(x) } }\n";
    has(&problems(&bad(&format!("{two}test a(\"Milk\") fails Worse"))), "  a(\"Milk\") gave back Bad: Milk is bad.");
    has(&problems(&bad("fn b(x: Decimal) -> Decimal fails Worse {\n  if x == 0 { fail Worse }\n  x\n}\ntest b(4) fails Worse")), "  b(4) gave 4");
    has(&problems(&bad(&format!("{give}test a(\"\") fails Wors"))), "6: there is no error called Wors");
}

// @spec ERR-009
#[test]
fn fail_fits_where_any_value_is_expected() {
    passes(&bad("fn two(x: Text, y: Decimal) -> Text { \"{x}{y}\" }\nfn a() -> Text fails Worse { two(x: fail Worse, y: 1) }\ntest a() fails Worse"));
    passes(&bad("fn a(x: Text) -> Decimal fails Worse { if x == \"\" { fail Worse } else { 1 } }\ntest a(\"\") fails Worse\ntest a(\"b\") == 1"));
}

// @spec ERR-048
#[test]
fn one_try_covers_the_expression_after_it() {
    passes("fn a(x: Text, y: Text) -> Decimal fails NotANumber { try Decimal(x) + Decimal(y) }\ntest a(x: \"1\", y: \"2\") == 3\ntest a(x: \"1\", y: \"b\") fails NotANumber");
}

// @spec ERR-020
#[test]
fn division_can_fail_unless_the_divisor_is_known_not_to_be_zero() {
    passes("fn a(n: Decimal) -> Decimal { n / 2 + n / -0.5 }\ntest a(1) == -1.5");
    passes("fn a(n: Decimal) -> Decimal { if n == 0 { 0 } else { 1 / n } }\ntest a(0) == 0\ntest a(4) == 0.25");
    passes("fn a(n: Decimal) -> Decimal { if n != 0 { 1 / n } else { 0 } }");
    passes(&bad("fn a(n: Decimal) -> Decimal fails Worse {\n  if 0 == n { fail Worse }\n  1 / n\n}"));
    passes("fn a(n: Decimal) -> Decimal fails DivideByZero { try 1 / n }\ntest a(0) fails DivideByZero");
    let cannot_see = "can fail with DivideByZero, and a does not list it";
    has(&problems("fn a(n: Decimal) -> Decimal { n / 0.0 }"), &format!("3: n / 0.0 {cannot_see}"));
    has(&problems("fn a(n: Decimal) -> Decimal { if n == 1 { 0 } else { 1 / n } }"), &format!("3: 1 / n {cannot_see}"));
    has(&problems("fn a(n: Decimal, m: Decimal) -> Decimal { if n == 0 { 0 } else { 1 / m } }"), &format!("3: 1 / m {cannot_see}"));
    has(&problems("fn a(n: Decimal, t: Terminal) -> Decimal {\n  if n == 0 { t.print(\"\") }\n  1 / n\n}"), &format!("5: 1 / n {cannot_see}"));
    has(&problems("test 1 / 0 == 1"), "  1 / 0 gave back DivideByZero: Can't divide by 0.");
}

#[test]
fn rejects_errors_that_make_no_sense() {
    has(&problems("error bad \"x\""), "3: an error's name starts with a capital: bad");
    has(&problems("error Bad \" \""), "3: error Bad does not say what went wrong");
    has(&problems("error Bad \"x\"\nerror Bad \"y\""), "4: there is already an error called Bad");
    has(&problems("error FileError \"x\""), "3: Lidra already has an error called FileError");
    has(&problems("error Bad \"{x}\""), "3: nothing here is called x");
    has(&problems("error Bad(t: Terminal) \"x\""), "3: an error holds only data, and a Terminal is not data");
    has(&problems("error Bad(n: Decimal) \"{1 / n}\""), "3: 1 / n can fail with DivideByZero, and an error's words cannot");
    has(&problems("fn a() -> Text { fail Gone }"), "3: there is no error called Gone");
    has(&problems(&bad("fn a() -> Text fails Bad { fail Bad }")), "5: Bad needs 1 value, but got 0");
    has(&problems(&bad("test (fail Worse) == \"\"")), "5: a test cannot fail on purpose");
}

// Errors as values

const GIVE: &str = "fn a(x: Text) -> Text fails Bad, Worse { if x == \"\" { fail Worse } else { fail Bad(x) } }\n";

// @spec ERR-011
#[test]
fn an_error_has_its_words_and_its_values() {
    let of = |code: &str| bad(&format!("{GIVE}{code}"));
    passes(&of("fn b(x: Text) -> Text {\n  match a(x) {\n    text => text\n    Bad as why => \"{why.message} {why.what}\"\n    Worse as why => why.message\n  }\n}\ntest b(\"Milk\") == \"Milk is bad. Milk\"\ntest b(\"\") == \"Much worse.\""));
    passes(&of("fn b(x: Text) -> Text {\n  match a(x) {\n    text => text\n    Bad(\"Milk\") => \"milk\"\n    Bad(what) => what\n    Worse => \"\"\n  }\n}\ntest b(\"Milk\") == \"milk\"\ntest b(\"Tea\") == \"Tea\""));
    has(&problems(&of("fn b() -> Text {\n  match a(\"\") {\n    text => text\n    Bad as why => why.wat\n    Worse => \"\"\n  }\n}")), "9: a Bad has no wat");
}

// @spec ERR-012
#[test]
fn fail_gives_a_caught_error_back_as_it_is() {
    let of = |fails: &str| bad(&format!("{GIVE}fn b(x: Text) -> Text fails {fails} {{\n  match a(x) {{\n    text => text\n    Bad | Worse as why => fail why\n  }}\n}}\ntest b(\"Milk\") fails Bad(\"Milk\")\ntest b(\"\") fails Worse"));
    passes(&of("Bad, Worse"));
    has(&problems(&of("Bad")), "9: b gives back Worse, but does not list it");
    passes(&bad(&format!("{GIVE}fn b(x: Text) -> Text fails Worse {{\n  match a(x) {{\n    text => text\n    Bad(what) => what\n    Worse as why => fail why\n  }}\n}}\ntest b(\"\") fails Worse")));
}

// @spec ERR-013
#[test]
fn one_of_several_errors_has_only_a_message() {
    let of = |last: &str| bad(&format!("{GIVE}fn b(x: Text) -> Text {{\n  match a(x) {{\n    text => text\n    Bad | Worse as why => {last}\n  }}\n}}\ntest b(\"Milk\") == \"Milk is bad.\"\ntest b(\"\") == \"Much worse.\""));
    passes(&of("why.message"));
    has(&problems(&of("why.what")), "9: an Error has no what");
}

// @spec ERR-014
#[test]
fn any_error_fits_where_an_error_is_asked_for() {
    passes(&bad("fn told(why: Error, all: List<Error>) -> Text { \"{why.message} {all.count}\" }\ntest told(why: Bad(\"Tea\"), all: [Worse, Bad(\"Milk\")]) == \"Tea is bad. 2\""));
    passes(&bad("type Report {\n  why: Error\n}\ntest Report(Worse).why.message == \"Much worse.\"\ntest Report(Worse) == Report(Worse)\ntest Report(Bad(\"a\")) != Report(Bad(\"b\"))\ntest Report(Bad(\"a\")) != Report(Worse)"));
    has(&problems(&bad("fn b() fails Error { fail Worse }")), "5: fails lists exactly which errors, and Error could be any");
    has(&problems(&bad("fn b(why: Error) fails Worse { fail why }")), "5: why could be any error, so nothing could list it. Give back one that says what went wrong here");
    has(&problems(&bad("fn b(why: Error) -> Text { why.message }\ntest b(\"x\") == \"\"")), "6: b needs an Error for why, but got a Text");
}

// Conditions and matching

// @spec APP-056, APP-057
#[test]
fn if_runs_one_body_and_can_give_a_value() {
    passes("fn a(x: Text) -> Text { if x == \"a\" { \"yes\" } else { if x != \"b\" { \"no\" } else { \"b\" } } }\ntest a(\"a\") == \"yes\"\ntest a(\"b\") == \"b\"\ntest a(\"c\") == \"no\"");
    passes("fn a(x: Decimal) -> Text {\n  if x == 1 {\n    \"one\"\n  } else if x == 2 {\n    \"two\"\n  } else {\n    \"many\"\n  }\n}\ntest a(2.0) == \"two\"\ntest a(3) == \"many\"");
    assert_eq!(printed("fn main(t: Terminal) {\n  if 1 == 1 { t.print(\"yes\") }\n  if 1 == 2 { t.print(\"no\") }\n  if 1 != 1 { t.print(\"no\") } else { t.print(\"else\") }\n}"), "yes\nelse\n");
    has(&problems("fn a() -> Text { if 1 == 1 { \"x\" } }"), "3: this gives a Text that nothing uses");
    has(&problems("fn a() -> Text { if 1 == 1 { \"x\" } else { 2 } }"), "3: this if gives a Text, but its else gives an Int");
    has(&problems("fn a() { if 1 == 1 { } }"), "3: this if does nothing");
}

// @spec APP-058
#[test]
fn rejects_a_condition_between_things_that_differ() {
    has(&problems("fn a(x: Text) -> Text { if x == 1 { \"\" } else { \"\" } }"), "3: == compares two of the same type, but this one compares a Text with an Int");
    has(&problems("fn a(x: Terminal) -> Text { if x == x { \"\" } else { \"\" } }"), "3: == cannot compare a Terminal, because it is not data");
    has(&problems("fn a(x: Text) -> Text { if x { \"\" } else { \"\" } }"), "3: if needs a Bool, but got a Text");
}

// @spec APP-054
#[test]
fn a_match_on_a_text_uses_the_first_branch_that_fits() {
    let code = "fn a(x: Text) -> Text {\n  match x {\n    \"clear\" => \"C\"\n    \"cl{rest}\" => \"cl+{rest}\"\n    \"\" => \"empty\"\n    _ => {\n      \"other\"\n    }\n  }\n}\n";
    passes(&format!("{code}test a(\"clear\") == \"C\"\ntest a(\"clears\") == \"cl+ears\"\ntest a(\"cl\") == \"cl+\"\ntest a(\"c\") == \"other\"\ntest a(\"\") == \"empty\""));
}

// @spec APP-055
#[test]
fn rejects_branches_that_are_missing_or_never_reached() {
    let of = |branches: &str| problems(&format!("fn a(x: Text) -> Text {{\n  match x {{\n{branches}\n  }}\n}}"));
    has(&of("\"a\" => \"\""), "4: this match has no _ branch for every other text");
    let never = |line: usize| format!("{line}: this branch can never be reached");
    has(&of("\"a{b}\" => b\n\"ab\" => \"\"\n_ => \"\""), &never(6));
    has(&of("\"a{b}\" => b\n\"ab{c}\" => c\n_ => \"\""), &never(6));
    has(&of("\"a\" => \"\"\n\"a\" => \"\"\n_ => \"\""), &never(6));
    has(&of("_ => \"\"\n\"a\" => \"\""), &never(6));
    has(&of("\"{b}\" => b\n\"x\" => \"\""), &never(6));
    has(&of("\"{b}-{_}\" => b\n\"a-b\" => \"\"\n_ => \"\""), &never(6));
    has(&of("\"a{b}{c}\" => \"{b}{c}\"\n_ => \"\""), "5: {b} and {c} touch, so nothing says where one ends");
    has(&of("\"a{b * 2}\" => \"\"\n_ => \"\""), "5: braces in a pattern hold a new name, or _");
    has(&of("b => b\n_ => \"\""), "6: this branch can never be reached");
    has(&of("\"a{x}\" => x\n_ => \"\""), "5: x is already a parameter on line 3, and one name means one thing");
}

// @spec APP-059
#[test]
fn rejects_code_after_a_line_that_always_fails() {
    has(&problems(&bad("fn a() -> Text fails Worse {\n  fail Worse\n  \"x\"\n}")), "7: this never runs, because fail always leaves before it");
}

// @spec TOOL-029
#[test]
fn a_value_that_is_wrong_is_reported_once() {
    let shown = problems("fn same<T>(it: T) -> T { it }\nfn a() {\n  const b = same(missing)\n  const c = [missing]\n}");
    assert!(!shown.contains("nothing here says"), "{shown}");
}

// @spec ERR-020
#[test]
fn a_field_of_a_const_is_seen_not_to_be_zero() {
    holds(
        "type Court {
  wide: Decimal
  deep: Int
}
const court = Court(wide: 100, deep: 0)
fn part(of: Decimal) -> Decimal { of / court.wide }
",
        &["part(50) == 0.5"],
    );
    let found = problems("type Court {\n  wide: Decimal\n  deep: Int\n}\nconst court = Court(wide: 100, deep: 0)\nfn part(of: Decimal) -> Decimal { of / court.deep }");
    has(&found, "8: of / court.deep can fail with DivideByZero, and part does not list it");
}
