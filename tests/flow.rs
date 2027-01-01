//! Choosing, repeating, leaving and stopping: docs/intent/flow.

mod common;
use common::*;

const PAYMENT: &str = "type Payment = Cash | Card(last4: Text) | Transfer(sender: Text, day: Int) | Voucher\n";

// Choosing

// @spec FLOW-001
#[test]
fn tries_each_condition_in_turn() {
    holds("fn a(n: Int) -> Text {\n  if n < 0 {\n    \"below\"\n  } else if n == 0 {\n    \"zero\"\n  } else if n < 10 {\n    \"small\"\n  } else {\n    \"big\"\n  }\n}", &["a(-1) == \"below\"", "a(0) == \"zero\"", "a(5) == \"small\"", "a(50) == \"big\""]);
}

// @spec FLOW-002, FLOW-008, FLOW-009, FLOW-013, FLOW-014, FLOW-015
#[test]
fn runs_the_first_branch_that_fits() {
    let code = format!(
        "{PAYMENT}fn a(payment: Payment, today: Int) -> Text {{\n  match payment {{\n    Cash => \"cash\"\n    Card(last4: \"0000\") => \"test\"\n    Transfer(day) if day > today => \"due {{day}}\"\n    Card(last4: digits) => \"card {{digits}}\"\n    Transfer(sender, day: 1) as whole => \"{{sender}} {{whole is Transfer(day: 1)}}\"\n    Transfer(_) | Voucher => \"paid\"\n  }}\n}}"
    );
    let code = code.replace("{whole is Transfer(day: 1)}", "{same(whole)}") + "\nfn same(payment: Payment) -> Text { if payment is Transfer(day: 1) { \"first\" } else { \"other\" } }";
    let code = code.replace("Transfer(_) |", "Transfer |");
    holds(
        &code,
        &[
            "a(payment: Cash, today: 1) == \"cash\"",
            "a(payment: Card(\"0000\"), today: 1) == \"test\"",
            "a(payment: Card(\"1234\"), today: 1) == \"card 1234\"",
            "a(payment: Transfer(sender: \"Ann\", day: 5), today: 1) == \"due 5\"",
            "a(payment: Transfer(sender: \"Ann\", day: 1), today: 1) == \"Ann first\"",
            "a(payment: Transfer(sender: \"Ann\", day: 0), today: 1) == \"paid\"",
            "a(payment: Voucher, today: 1) == \"paid\"",
        ],
    );
}

// @spec FLOW-003, FLOW-004
#[test]
fn a_capital_is_always_a_case_that_exists() {
    has(&problems(&format!("{PAYMENT}fn a(payment: Payment) -> Int {{\n  match payment {{\n    Cahs => 1\n    _ => 2\n  }}\n}}")), "6: a Payment has no case called Cahs");
    has(&problems(&format!("{PAYMENT}fn a(payment: Payment) -> Int {{\n  match payment {{\n    Cahs => 1\n    _ => 2\n  }}\n}}")), "  try: Cash");
}

// @spec FLOW-005
#[test]
fn fits_values_and_ranges() {
    holds(
        "fn a(n: Int) -> Text {\n  match n {\n    0 => \"none\"\n    -1 => \"minus\"\n    1 to 9 => \"few\"\n    10 until 20 => \"some\"\n    _ => \"many\"\n  }\n}\nfn b(x: Bool) -> Int {\n  match x {\n    true => 1\n    false => 0\n  }\n}\nfn c(x: Decimal) -> Text {\n  match x {\n    0.5 => \"half\"\n    1 to 2 => \"one or so\"\n    _ => \"other\"\n  }\n}",
        &["a(0) == \"none\"", "a(-1) == \"minus\"", "a(9) == \"few\"", "a(10) == \"some\"", "a(20) == \"many\"", "b(true) == 1", "b(false) == 0", "c(0.50) == \"half\"", "c(1.5) == \"one or so\"", "c(3) == \"other\""],
    );
}

// @spec FLOW-006
#[test]
fn splits_a_text_at_its_fixed_parts() {
    holds(
        "fn a(x: Text) -> Text {\n  match x {\n    \"add {title}\" => \"<{title}>\"\n    \"{key}={value}\" => \"{key}|{value}\"\n    \"{start}--{end}.\" => \"{start}|{end}|\"\n    _ => \"none\"\n  }\n}",
        &["a(\"add milk\") == \"<milk>\"", "a(\"add \") == \"<>\"", "a(\"a=b=c\") == \"a|b=c\"", "a(\"a--b--c.\") == \"a|b--c|\"", "a(\"a--b\") == \"none\"", "a(\"\") == \"none\"", "a(\"=\") == \"|\""],
    );
}

// @spec FLOW-007
#[test]
fn two_names_in_a_text_cannot_touch() {
    has(&problems("fn a(x: Text) -> Text {\n  match x {\n    \"{b}{c}\" => \"{b}{c}\"\n    _ => \"\"\n  }\n}"), "5: {b} and {c} touch, so nothing says where one ends");
}

// @spec FLOW-010
#[test]
fn fields_of_a_case_are_fitted_by_name() {
    let of = |pattern: &str| problems(&format!("{PAYMENT}fn a(payment: Payment) -> Int {{\n  match payment {{\n    {pattern} => 1\n    _ => 2\n  }}\n}}"));
    has(&of("Transfer(person)"), "6: Transfer has no field called person. To name a field something else, write field: person");
    has(&of("Transfer(\"Ann\")"), "6: Transfer has 2 fields, so this pattern needs a field's name");
    has(&of("Card(last5: \"1\")"), "6: Card has no field called last5");
}

// @spec FLOW-011
#[test]
fn fits_a_list_by_its_length() {
    holds(
        "fn a(list: List<Int>) -> Text {\n  match list {\n    [] => \"none\"\n    [only] => \"one {only}\"\n    [1, second] => \"from one {second}\"\n    [first, ..rest] => \"{first} and {rest.count}\"\n  }\n}\nfn b(list: List<Int>) -> Bool { list is [_, _, .._] }",
        &["a([]) == \"none\"", "a([7]) == \"one 7\"", "a([1, 2]) == \"from one 2\"", "a([5, 6, 7]) == \"5 and 2\"", "b([1, 2])", "not b([1])"],
    );
}

// @spec FLOW-012
#[test]
fn the_rest_of_a_list_comes_last() {
    has(&problems("fn a(list: List<Int>) -> Int {\n  match list {\n    [..rest, _] => rest.count\n    _ => 0\n  }\n}"), "5: .. comes last in a list");
}

// @spec FLOW-013
#[test]
fn either_of_two_patterns_names_nothing() {
    has(&problems(&format!("{PAYMENT}fn a(payment: Payment) -> Text {{\n  match payment {{\n    Card(last4) | Transfer(sender: last4) => last4\n    _ => \"\"\n  }}\n}}")), "6: patterns joined by | make no names, because only one of them fits");
}

// @spec FLOW-016
#[test]
fn every_value_has_a_branch() {
    let of = |branches: &str| problems(&format!("{PAYMENT}type Pair {{ x: Int }}\nfn a(payment: Payment, found: Option<Payment>) -> Int {{\n{branches}\n}}"));
    has(&of("match payment {\nCash => 1\nCard => 2\nVoucher => found.count\n}"), "6: this match has no branch for Transfer");
    has(&of("match payment {\nCash => 1\nCard(last4: \"1\") => 2\nTransfer | Voucher => 3\n}"), "6: this match has no branch for every Card(last4: _)");
    has(&of("match found {\nNone => 1\nSome(Cash) => 2\nSome(Voucher | Transfer) => 3\n}"), "6: this match has no branch for Some(Card)");
    has(&of("match payment {\nCash if found == None => 1\nCard | Transfer | Voucher => 2\n}"), "6: this match has no branch for Cash");
}

// @spec FLOW-017
#[test]
fn numbers_texts_and_lists_need_a_branch_for_the_rest() {
    has(&problems("fn a(n: Int) -> Int {\n  match n {\n    1 => 1\n  }\n}"), "4: this match has no _ branch for every other number");
    has(&problems("fn a(n: UInt8) -> Int {\n  match n {\n    0 to 255 => 1\n  }\n}"), "4: this match has no _ branch for every other number");
    has(&problems("fn a(n: Text) -> Int {\n  match n {\n    \"a\" => 1\n  }\n}"), "4: this match has no _ branch for every other text");
    has(&problems("fn a(n: List<Int>) -> Int {\n  match n {\n    [] => 1\n    [_] => 2\n  }\n}"), "4: this match has no branch for longer lists, such as [first, ..rest]");
    has(&problems("fn a(n: List<Int>) -> Int {\n  match n {\n    [_, .._] => 2\n  }\n}"), "4: this match has no branch for []");
}

// @spec FLOW-018
#[test]
fn rejects_a_branch_that_nothing_reaches() {
    let of = |branches: &str| problems(&format!("{PAYMENT}fn a(payment: Payment) -> Int {{\n  match payment {{\n{branches}\n  }}\n}}"));
    has(&of("_ => 1\nCash => 2"), "7: this branch can never be reached");
    has(&of("Cash => 1\nCard => 2\nTransfer => 3\nVoucher => 4\n_ => 5"), "10: this branch can never be reached");
    has(&of("Card => 1\nCard(last4: \"1\") => 2\n_ => 5"), "7: this branch can never be reached");
}

// @spec FLOW-019
#[test]
fn a_branch_may_do_nothing() {
    assert_eq!(printed("fn a(t: system.Terminal, n: Int) {\n  match n {\n    1 => {}\n    2 => {\n      t.print(\"two\")\n      t.print(\"2\")\n    }\n    _ => t.print(\"other\")\n  }\n}\nfn main(t: system.Terminal) {\n  a(t, n: 1)\n  a(t, n: 2)\n  a(t, n: 3)\n}"), "two\n2\nother\n");
    has(&problems("fn a(b: Bool) { if b { } }"), "3: this if does nothing");
    has(&problems("fn a(b: Bool) { while b { } }"), "3: this while does nothing");
}

// @spec FLOW-020, FLOW-021
#[test]
fn a_match_can_take_errors_apart() {
    let code = "error Low(by: Int) \"Too low by {by}.\"\nerror High \"Too high.\"\nfn check(n: Int) -> Int fails Low, High {\n  if n < 0 { fail Low(-n) }\n  if n > 9 { fail High }\n  n\n}\nfn a(n: Int) -> Text {\n  match check(n) {\n    0 => \"zero\"\n    n_now => \"fine {n_now}\"\n    Low(by: 1) => \"just low\"\n    Low(by) => \"low {by}\"\n    High => \"high\"\n  }\n}\n";
    holds(code, &["a(0) == \"zero\"", "a(3) == \"fine 3\"", "a(-1) == \"just low\"", "a(-5) == \"low 5\"", "a(10) == \"high\""]);
    let nothing = "fn test_it(n: Int) fails High { if n > 1 { fail High } }\n";
    passes(&format!("{code}{nothing}fn b(n: Int) -> Int {{\n  match test_it(n) {{\n    High => return 1\n  }}\n  2\n}}\ntest b(5) == 1\ntest b(0) == 2"));
    has(&problems(&format!("{code}{nothing}fn b(n: Int) {{\n  match test_it(n) {{\n    _ => {{}}\n    High => {{}}\n  }}\n}}")), "22: test_it(n) gives nothing, so its branches are only errors");
}

// @spec FLOW-022
#[test]
fn a_match_on_cases_reads_the_case_once() {
    let body = Folder::with("try.lid", format!("{TOP}{PAYMENT}fn a(payment: Payment) -> Int {{\n  match payment {{\n    Cash => 1\n    Card => 2\n    Transfer => 3\n    Voucher => 4\n  }}\n}}\nfn main(t: system.Terminal) {{\n  t.print(\"{{a(Cash)}}\")\n}}"));
    let body = body.body("a");
    let (choice, case) = ("switch i32 ", "getelementptr inbounds %Try_Payment, ");
    assert_eq!((body.matches(choice).count(), body.matches(case).count()), (1, 1), "{body}");
}

// Repeating

// @spec FLOW-030, FLOW-031, DATA-024
#[test]
fn a_loop_goes_through_a_collection_in_order() {
    assert_eq!(
        printed("fn main(t: system.Terminal) {\n  for x in [\"a\", \"b\"] { t.print(x) }\n  for position, x in [\"c\", \"d\"] { t.print(\"{position}{x}\") }\n  for key in [\"z\": 1, \"a\": 2] { t.print(key) }\n  for key, value in [\"z\": 1, \"a\": 2] { t.print(\"{key}{value}\") }\n  for x in Set([3, 1, 3, 2]) { t.print(\"{x}\") }\n  for n in 2 to 4 { t.print(\"{n}\") }\n  for x in \"hé\".characters { t.print(x) }\n}"),
        "a\nb\n0c\n1d\nz\na\nz1\na2\n3\n1\n2\n2\n3\n4\nh\né\n"
    );
    has(&problems("fn a() { for x, y in 1 to 2 { b(x + y) } }\nfn b(n: Int) { b(n) }"), "3: a range gives one name, not two");
}

// @spec FLOW-032
#[test]
fn changing_the_collection_does_not_disturb_the_loop() {
    holds("fn a() -> List<Int> {\n  var list = [1, 2, 3]\n  for n in list { list = list.add(n * 10) }\n  list\n}", &["a() == [1, 2, 3, 10, 20, 30]"]);
}

// @spec FLOW-033
#[test]
fn a_text_is_not_a_collection() {
    has(&problems("fn a(x: Text) { for c in x { a(c) } }"), "3: for cannot go through a Text. Its characters can be, with x.characters");
    has(&problems("fn a(x: Int) { for c in x { a(c) } }"), "3: for cannot go through an Int");
}

// @spec FLOW-035, FLOW-036
#[test]
fn while_break_and_continue() {
    holds(
        "fn a(most: Int) -> Int {\n  var n = 0\n  var sum = 0\n  while true {\n    n += 1\n    if n > most { break }\n    if n.remainder(2) == 0 { continue }\n    for x in 1 to 3 {\n      if x == 2 { break }\n      sum += n * x\n    }\n  }\n  sum\n}\nfn b() -> Int {\n  var n = 5\n  while n < 5 { n += 1 }\n  n\n}",
        &["a(5) == 9", "b() == 5"],
    );
    has(&problems("fn a() { break }"), "3: break leaves a loop, and there is none here");
    has(&problems("fn a(list: List<Int>) {\n  for _ in list {\n    const _ = list.map(fn(_) { continue })\n  }\n}"), "5: continue starts a loop's next turn, and there is none here");
}

// @spec FLOW-037
#[test]
fn a_loop_gives_no_value() {
    has(&problems("fn a() -> Int {\n  for n in 1 to 2 { b(n) }\n}\nfn b(n: Int) { b(n) }"), "4: a should give an Int, but its last line gives nothing");
    has(&problems("fn a() -> Int {\n  const x = for n in 1 to 2 { n }\n  x\n}"), "4: for gives no value, so it stands on a line of its own");
}

// Leaving a function

// @spec FLOW-040
#[test]
fn return_leaves_with_a_value() {
    holds(
        "fn a(list: List<Int>) -> Option<Int> {\n  for n in list {\n    if n > 5 { return Some(n) }\n  }\n  None\n}\nfn b(list: List<Int>) -> List<Int> {\n  list.map(fn(n) {\n    if n > 5 { return 0 }\n    n\n  })\n}",
        &["a([1, 7, 9]) == Some(7)", "a([1]) == None", "b([1, 7]) == [1, 0]"],
    );
    assert_eq!(printed("fn main(t: system.Terminal) {\n  t.print(\"a\")\n  if 1 < 2 { return }\n  t.print(\"b\")\n}"), "a\n");
}

// @spec FLOW-041
#[test]
fn return_is_only_for_leaving_early() {
    let needless = "return is for leaving early, and this is the result anyway";
    has(&problems("fn a() -> Int { return 1 }"), &format!("3: {needless}"));
    has(&problems("fn a(b: Bool) -> Int {\n  if b { return 1 } else { 2 }\n}"), &format!("4: {needless}"));
    has(&problems("fn a(b: Bool) -> Int {\n  match b {\n    true => return 1\n    false => 2\n  }\n}"), &format!("5: {needless}"));
}

// @spec FLOW-042
#[test]
fn return_gives_what_the_function_does() {
    has(&problems("fn a(b: Bool) -> Int {\n  if b { return \"x\" }\n  1\n}"), "4: a should give an Int, but this return gives a Text");
    has(&problems("fn a(b: Bool) -> Int {\n  if b { return }\n  1\n}"), "4: a should give an Int, but this return gives nothing");
    has(&problems("fn a(b: Bool, t: system.Terminal) {\n  if b { return 1 }\n  t.print(\"\")\n}"), "4: a gives nothing, but this return gives an Int");
}

// @spec FLOW-043
#[test]
fn a_function_that_calls_itself_says_so() {
    has(&problems("fn a(n: Int) -> Int { a(n) }"), "3: a calls itself. Use a loop, or mark it recursive if its data is nested");
    has(&problems("fn a(n: Int) -> Int { b(n) }\nfn b(n: Int) -> Int { a(n) }"), "3: a calls itself through b. Use a loop, or mark each of them recursive if their data is nested");
    has(&problems("recursive fn a(n: Int) -> Int\n  ends \"Now.\"\n{ n }"), "3: a is marked recursive, but never calls itself");
}

// @spec FLOW-044, LANG-028
#[test]
fn every_circle_of_calls_says_where_it_ends() {
    has(&problems("recursive fn a(n: Int) -> Int {\n  if n == 0 { 0 } else { a(n - 1) }\n}"), "3: nothing says where a stops calling itself. Add a line such as ends \"At zero.\"");
    has(&problems("recursive fn a(n: Int) -> Int\n  ends \"Never.\"\n{\n  a(n - 1)\n}"), "3: a says where it ends, but every way through it calls itself again");
    has(&problems("recursive fn a(n: Int) -> Int\n  ends \"\"\n{\n  if n == 0 { 0 } else { a(n - 1) }\n}"), "4: ends does not say where a stops");
    holds("recursive fn even(n: Int) -> Bool\n  ends \"At zero.\"\n{\n  if n == 0 { true } else { odd(n - 1) }\n}\nrecursive fn odd(n: Int) -> Bool {\n  if n == 0 { false } else { even(n - 1) }\n}", &["even(10)", "odd(7)", "not even(3)"]);
}

// @spec FLOW-046
#[test]
fn a_last_call_to_itself_uses_no_call_space() {
    holds("recursive fn sum(from: Int, so_far: Int) -> Int\n  ends \"At zero.\"\n{\n  if from == 0 { return so_far }\n  sum(from: from - 1, so_far: so_far + from)\n}\nrecursive fn grow(left: Int, list: List<Int>) -> List<Int>\n  ends \"At zero.\"\n{\n  match left {\n    0 => list\n    _ => grow(left: left - 1, list: list.add(left))\n  }\n}", &["sum(from: 3000000, so_far: 0) == 4500001500000", "grow(left: 200000, list: []).count == 200000"]);
}

// @spec LLVM-040
#[test]
fn last_calls_in_a_circle_use_no_call_space() {
    let circle = "recursive fn even(n: Int, by: Text) -> Bool
  ends \"At zero.\"
{
  if n == 0 { true } else { odd(n: n - 1, half: 0.5, said: [\"{by}\"]) }
}
recursive fn odd(n: Int, half: Decimal, said: List<Text>) -> Bool {
  match n {
    0 => half > 1
    _ => even(n: n - 1, by: said.first() else \"none\")
  }
}
error Late(left: Int) \"{left} left.\"
recursive fn ping(n: Int) -> Int fails Late
  ends \"Near zero.\"
{
  if n < 0 { fail Late(n) }
  if n == 0 { return 7 }
  try pong(n - 2)
}
recursive fn pong(n: Int) -> Int fails Late { try ping(n - 1) }
recursive fn count(n: Int) -> Int
  ends \"At zero.\"
{
  if n == 0 { 0 } else { 1 + counted(n - 1) }
}
recursive fn counted(n: Int) -> Int { count(n) }";
    holds(circle, &[
        "even(n: 300000, by: \"a\")",
        "not even(n: 300001, by: \"a\")",
        "odd(n: 300001, half: 0.5, said: [])",
        "ping(300000) == 7",
        "ping(300001) fails Late",
        "count(4000) == 4000",
    ]);
    // What still has something to do after the call is as deep as before.
    let ran = Folder::with("try.lid", format!("{TOP}{circle}\nfn main(t: system.Terminal) {{ t.print(\"{{count(20000)}}\") }}\n")).lidra(&["run", "try.lid"]);
    assert_eq!(ran.code, 101);
    assert!(ran.err.contains("counted calls itself more than 10,000 calls deep"), "{}", ran.err);
}

// @spec FLOW-047, FLOW-063
#[test]
fn intent_lists_ends_and_bugs() {
    let code = format!("{TOP}recursive fn a(n: Int) -> Int\n  ends \"At zero.\"\n{{\n  if n == 0 {{ 0 }} else {{ a(n - 1) + 1 }}\n}}\nfn b(n: Int) -> Int {{ if n > 0 {{ n }} else {{ bug \"The caller checks.\" }} }}\n");
    let ran = Folder::with("try.lid", code).lidra(&["intent", "try.lid"]);
    has(&ran.out, "fn a ends: At zero.");
    has(&ran.out, "bug on line 8: The caller checks.");
}

// @spec FLOW-045
#[test]
fn rejects_code_that_never_runs() {
    let of = |leave: &str| problems(&format!("fn a() -> Int {{\n  while true {{\n    {leave}\n    b()\n  }}\n  1\n}}\nfn b() {{ b() }}"));
    for (leave, word) in [("return 1", "return"), ("break", "break"), ("continue", "continue"), ("bug \"x\"", "bug"), ("fail NotANumber(\"\")", "fail")] {
        has(&of(leave), &format!("6: this never runs, because {word} always leaves before it"));
    }
}

// When something should be impossible

// @spec FLOW-060, FLOW-061, FLOW-062
#[test]
fn a_bug_stops_the_program_with_its_reason() {
    let folder = Folder::with("try.lid", format!("{TOP}fn a(list: List<Int>) -> Int {{ list[0] else bug \"Never empty.\" }}\nfn main(t: system.Terminal) {{\n  t.print(\"{{a([1])}}\")\n  t.print(\"{{a([])}}\")\n}}"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (101, "1\n", "try.lid:3:45: Never empty.\n  module Try: Try something.\n"));
    has(&problems("fn a() { bug \"\" }"), "3: this bug does not say why it should be impossible");
    has(&problems("fn a() { bug }"), "3: expected the reason in quotes, but found }");
}

// @spec FLOW-023
#[test]
fn compares_letters_only_of_texts_as_long() {
    let folder = Folder::with("try.lid", format!("{TOP}fn a(x: Text) -> Int {{\n  match x {{\n    \"ab\" => 1\n    \"cde\" => 2\n    _ => 3\n  }}\n}}\nfn main(t: system.Terminal) {{\n  const n = a(\"cde\")\n  t.print(\"{{n}}\")\n}}\n"));
    let code = folder.body("a");
    let tests = [", 2\n", "@lidra.letters.", ", i64 2)", ", 3\n", "@lidra.letters.", ", i64 3)"];
    let mut rest = code.as_str();
    for test in tests {
        rest = rest.split_once(test).unwrap_or_else(|| panic!("no {test} in {code}")).1;
    }
}
