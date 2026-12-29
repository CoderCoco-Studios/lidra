//! Goals, rules and choices that stand on the code they are about.

mod common;
use common::*;

const FEES: &str = "\
goal Fees \"Tell a library what each reader owes.\"

module Fees for Fees

const most_per_book = 5
  choice five \"The fee readers accepted. Ten lost: people stopped coming.\"

fn fee(days: Int) -> Decimal
  goal \"What one late book costs its reader.\"
  rule top_fee \"One book never costs more than the most.\"
{
  const each = 0.25
    choice by_day \"Counts whole days. Hours lost: the desk writes only dates.\"
  (each * days).within(low: 0, high: most_per_book)
}
test top_fee: fee(90) == 5
";

fn fees(text: &str) -> Folder {
    Folder::with("fees.lid", text)
}

fn written(folder: &Folder, name: &str) -> String {
    std::fs::read_to_string(folder.0.join(name)).unwrap()
}

/// What `lidra check` says is wrong with code after `TOP`.
fn wrong(code: &str) -> String {
    let ran = Folder::with("try.lid", format!("goal Try \"Try something.\"\n\nmodule Try for Try\n\n{code}")).lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    ran.err
}

// @spec STR-080, STR-081, STR-085
#[test]
fn reasons_stand_on_functions_and_values() {
    let folder = fees(FEES);
    let ran = folder.lidra(&["test", "fees.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    assert!(!ran.out.contains("Not proved"), "{}", ran.out);
    // It is in Lidra's layout already.
    assert_eq!(written(&folder, "fees.lid"), FEES);
}

// @spec STR-080, STR-081
#[test]
fn reasons_stand_on_all_that_can_have_them() {
    let app = "\
goal Count \"Count presses.\"

app Count for Count
  state count: Int = 0
    choice from_zero \"Starts at nothing. One lost: nobody pressed yet.\"

type Size
  goal \"How big a step is.\"
  choice two \"Two sizes are enough.\"
= Small | Big

type Step
  goal \"One step.\"
{
  by: Size
}

action add(step: Step) fails TooMany
  goal \"One more press.\"
  rule grows \"Every press counts.\"
  choice big_ten \"A big one is ten.\"
{
  var by = 1
    choice one \"Small is one.\"
  if step.by == Big { by = 10 }
  if count > 100 { fail TooMany }
  count += by
}
test grows: after [add(Step(Small)), add(Step(Big))] count == 11

error TooMany \"That is too many.\"
";
    let folder = Folder::with("count.lid", app);
    let ran = folder.lidra(&["test", "count.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    assert_eq!(written(&folder, "count.lid"), app);
}

// @spec STR-081
#[test]
fn a_value_has_only_choices() {
    has(&wrong("const most = 5\n  rule top \"No more.\"\n"), "try.lid:6:3: a const takes only a choice. A rule about a value goes in its type, which checks it wherever it is used");
    has(&wrong("fn a() -> Int {\n  var b = 1\n    goal \"Count.\"\n  b += 1\n  b\n}\n"), "try.lid:7:5: a var takes only a choice. Its name says what it is for");
}

// @spec STR-080
#[test]
fn a_function_has_one_goal_and_says_it_first() {
    let of = |lines: &str| wrong(&format!("fn a() -> Int\n{lines}{{\n  1\n}}\ntest x: a() == 1\n"));
    has(&of("  goal \"One.\"\n  goal \"Two.\"\n  rule x \"One.\"\n"), "try.lid:7:3: a has a goal already");
    has(&of("  rule x \"One.\"\n  goal \"Two.\"\n"), "try.lid:7:3: goal comes before rule and choice");
    has(&of("  goal Named \"Two.\"\n  rule x \"One.\"\n"), "try.lid:6:8: a goal on a function has only its reason, and no name");
    has(&of("  goal \"\"\n  rule x \"One.\"\n"), "try.lid:6:8: the goal of a does not say why");
    has(&of("  ends \"At one.\"\n  rule x \"One.\"\n"), "try.lid:7:3: goal, rule and choice come before keeps and ends");
}

// @spec STR-082, STR-087
#[test]
fn a_problem_shows_the_reasons_of_its_function() {
    let said = wrong("fn a() -> Int\n  goal \"Count to one.\"\n  rule x \"It is one.\"\n{\n  \"one\"\n}\ntest x: a() == 1\n");
    has(&said, "  its goal: Count to one.");
    has(&said, "  rule x: It is one.");
    let folder = fees(FEES);
    folder.write("fees.lid", FEES.replace("\nfn fee", "\nexport fn fee"));
    folder.write("try.lid", format!("{TOP}import fee from Fees\n\nfn a() -> Decimal {{ fee(\"ten\") }}\n"));
    let said = folder.lidra(&["check", "try.lid"]).err;
    has(&said, "  its goal: What one late book costs its reader.");
    has(&said, "  rule top_fee: One book never costs more than the most.");
}

// @spec STR-080, STR-081
#[test]
fn reasons_stand_beside_what_a_type_or_function_has() {
    let code = "\
goal Try \"Try something.\"
  choice both \"More than one keeps it.\"

module Try for Try

type Reader
  goal \"Who borrows.\"
  choice by_name \"A name is enough.\"
  keeps both
{
  name: Text

  rule named \"A reader has a name.\" { name != \"\" }
}

type Cents: Int \"Money in cents.\"
  choice cents \"No halves.\"
  rule owed \"Nobody is paid.\" { value >= 0 }

fn a(of: Reader) -> Cents
  goal \"What one owes.\"
  rule twice \"Ann pays double.\"
  keeps both
{
  if of.name == \"Ann\" { Cents(4) } else { Cents(1) }
}
test twice: a(Reader(\"Ann\")) == Cents(4)
test a(Reader(\"Ben\")) == Cents(1)
";
    let folder = Folder::with("try.lid", code);
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    assert_eq!(written(&folder, "try.lid"), code);
    let said = wrong("type A\n  goal \"One.\"\n{\n  b: Nope\n}\n");
    has(&said, "  its goal: One.");
}

// @spec STR-083, STR-084
#[test]
fn a_reason_on_something_is_its_own() {
    has(&wrong("fn a() -> Int\n  rule x \"One.\"\n{\n  1\n}\ntest x: a() == 1\n\nfn b() -> Int\n  keeps x\n{\n  1\n}\n"), "try.lid:13:9: x stands on a. A reason that more than one keeps goes at the top of the file");
    has(&wrong("fn a() -> Int\n  rule x \"One.\"\n{\n  1\n}\ntest x: a() == 1\n\nconst b = 2\n  choice x \"Two.\"\n"), "try.lid:13:10: there is already a rule called x");
}

// @spec STR-085, STR-086
#[test]
fn a_rule_on_a_function_needs_a_test() {
    let folder = fees(FEES);
    folder.write("fees.lid", FEES.replace("test top_fee: ", "test "));
    let ran = folder.lidra(&["test", "fees.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    has(&ran.err, "fees.lid:10:8: rule top_fee has no test");
    let ran = folder.lidra(&["check", "fees.lid"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(ran.out.contains("\nNot proved yet:\n  rule top_fee: One book never costs more than the most.") && !ran.out.contains("choice"), "{}", ran.out);
}

// @spec STR-086
#[test]
fn intent_shows_reasons_where_they_stand() {
    let ran = fees(FEES).lidra(&["intent", "fees.lid"]);
    assert_eq!(
        ran.out,
        "\
goal Fees: Tell a library what each reader owes.
  const most_per_book
    choice five: The fee readers accepted. Ten lost: people stopped coming.
  fn fee: What one late book costs its reader.
    rule top_fee: One book never costs more than the most.
      proved by the test on line 16
    const each
      choice by_day: Counts whole days. Hours lost: the desk writes only dates.
"
    );
}

// @spec STR-088
#[test]
fn a_tests_file_has_no_reasons_of_its_own() {
    let folder = fees(FEES);
    folder.write("fees.tests.lid", "tests for Fees\n\nfn twice(a: Int) -> Int\n  goal \"Twice.\"\n{\n  a * 2\n}\ntest fee(twice(2)) == 1\n");
    has(&folder.lidra(&["check", "fees.lid"]).err, "fees.tests.lid:4:3: a tests file has no reasons of its own. They go in the program's file");
}
