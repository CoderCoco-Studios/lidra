//! Ready-made data, saved results, speed, and ways to run tests: docs/intent/testlib.

mod common;
use common::*;
use std::io::{BufRead, BufReader};
use std::process::Stdio;
use std::time::{Duration, Instant};

const SHOP: &str = r#"goal Shop "Sell things."
  rule adds_up "A receipt adds up."
  rule is_kind "Nobody owes less than nothing."

module Shop for Shop

fn double(n: Int) -> Int { n * 2 }

fn receipt(names: List<Text>) -> Text { names.map(fn(name) { "1 x {name}" }).join("\n") }
"#;

/// The shop with these tests, which start on line 3 of their file.
fn shop(tests: &str) -> Folder {
    let folder = Folder::with("shop.lid", SHOP);
    folder.write("shop.tests.lid", format!("tests for Shop\n\n{tests}"));
    folder
}

/// Checks a run: how it ends, and what both outputs hold.
#[track_caller]
fn says(folder: &Folder, args: &[&str], code: i32, wanted: &[&str]) -> String {
    let ran = folder.lidra(args);
    let all = format!("{}{}", ran.out, ran.err);
    assert_eq!(ran.code, code, "{all}");
    for wanted in wanted {
        assert!(all.contains(wanted), "wanted {wanted:?} in:\n{all}");
    }
    all
}

const TWO: &str = "test adds_up: double(2) == 4\n\ntest is_kind: double(-1) == -2\n";

// ---- Skipping ----

// @spec TESTLIB-030
#[test]
fn a_skipped_test_is_checked_listed_and_proves_nothing() {
    let folder = shop("test adds_up skipped \"The bank changes its answers on Monday.\" {\n  double(2) == 5\n}\n\ntest is_kind skipped \"Later.\": double(1) == 3\n");
    says(&folder, &["check", "shop.lid"], 0, &["2 tests (2 skipped)", "Skipped:\n  shop.tests.lid:3  The bank changes its answers on Monday.\n  shop.tests.lid:7  Later."]);
    says(&folder, &["test", "shop.lid"], 1, &["rule adds_up has no test"]);
    says(&folder, &["intent", "shop.lid"], 0, &["not proved yet"]);
    let folder = shop("test skipped \"Later.\" double(2) == \"5\"\n");
    says(&folder, &["check", "shop.lid"], 1, &["shop.tests.lid:3"]);
    let folder = shop("test adds_up skipped { double(2) == 4 }\n");
    says(&folder, &["check", "shop.lid"], 1, &["why this test is skipped, in quotes"]);
    let folder = shop("test skipped \"\" double(2) == 4\n");
    says(&folder, &["check", "shop.lid"], 1, &["the skipped test does not say why"]);
}

// ---- Running some ----

// @spec TESTLIB-040
#[test]
fn words_choose_the_tests_that_run() {
    let folder = shop(&format!("{TWO}\ntest double(3) == 7\n"));
    says(&folder, &["test", "shop.lid", "adds_up"], 0, &["(1 run, 2 left out)"]);
    // What is asked for by name runs, though it is known to pass.
    says(&folder, &["test", "shop.lid", "adds_up"], 0, &["(1 run, 2 left out)"]);
    says(&folder, &["test", "shop.lid", "double(-1)", "==", "-2"], 0, &["(1 run, 2 left out)"]);
    says(&folder, &["test", "shop.lid", "double(3)"], 1, &["double(3) gave 6"]);
    says(&folder, &["test", "shop.lid", "nothing"], 2, &["no test of shop.lid is of a rule called nothing, or has that on its first line"]);
    // The others stay known.
    folder.write("shop.tests.lid", format!("tests for Shop\n\n{TWO}"));
    says(&folder, &["test", "shop.lid"], 0, &["2 tests (unchanged)"]);
}

// @spec TESTLIB-042
#[test]
fn more_values_find_what_a_few_do_not() {
    let folder = shop("test adds_up: for any n: Int { n < 900000000000000000 or n.remainder(7) != 3 }\n\ntest is_kind: double(1) == 2\n");
    says(&folder, &["check", "shop.lid"], 0, &[]);
    let said = says(&folder, &["test", "shop.lid", "--tries", "20000"], 1, &["with n = ", "repeat it: lidra test shop.lid adds_up --tries 1 --seed "]);
    let seed = said.split("--seed ").nth(1).unwrap().split_whitespace().next().unwrap().to_string();
    let again = says(&folder, &["test", "shop.lid", "adds_up", "--tries", "1", "--seed", &seed], 1, &[]);
    let shown = |said: &str| said.lines().find(|line| line.contains("with n = ")).unwrap().to_string();
    assert_eq!(shown(&said), shown(&again));
    // A failure found this way is one for the next check too.
    says(&folder, &["test", "shop.lid", "--tries", "many"], 2, &["--tries takes a number"]);
}

// @spec TESTLIB-044
#[test]
fn a_test_that_does_not_end_is_stuck() {
    let folder = shop("test adds_up {\n  var n = 1\n  while n != 0 { n = n + 2 - 2 }\n  n == 0\n}\n\ntest is_kind: double(1) == 2\n");
    let start = Instant::now();
    says(&folder, &["test", "shop.lid", "--limit", "1.seconds"], 1, &["shop.tests.lid:3", "this test is stuck: it was still running after 1 second", "rule adds_up"]);
    assert!(start.elapsed() < Duration::from_secs(8));
    says(&folder, &["test", "shop.lid", "--limit", "soon"], 2, &["--limit takes a time such as 60.seconds"]);
}

// @spec TESTLIB-043
#[test]
fn a_report_for_build_servers() {
    let folder = shop("test adds_up: double(2) == 5\n\ntest is_kind: double(1) == 2\n\ntest skipped \"A \\\"big\\\" <one> & more.\" double(1) == 2\n");
    says(&folder, &["test", "shop.lid", "--junit", "report.xml"], 1, &["double(2) gave 4"]);
    let report = std::fs::read_to_string(folder.0.join("report.xml")).unwrap();
    for wanted in [
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites>\n<testsuite name=\"shop.lid\" tests=\"3\" failures=\"1\" errors=\"0\" skipped=\"1\">\n",
        "<testcase name=\"test is_kind: double(1) == 2\" classname=\"Shop\" file=\"shop.tests.lid\" line=\"5\"/>",
        "<testcase name=\"test adds_up: double(2) == 5\" classname=\"Shop\" file=\"shop.tests.lid\" line=\"3\">\n<failure message=\"test failed\">",
        "double(2) gave 4",
        "<skipped message=\"A &quot;big&quot; &lt;one&gt; &amp; more.\"/>",
    ] {
        assert!(report.contains(wanted), "{wanted} is not in {report}");
    }
}

// @spec TESTLIB-041
#[test]
fn watching_runs_what_a_change_affects() {
    let folder = shop(TWO);
    let mut watching = folder.command().args(["test", "shop.lid", "--watch"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut lines = BufReader::new(watching.stdout.take().unwrap()).lines().map(|line| line.unwrap());
    let mut until = |wanted: &str| lines.by_ref().find(|line| line.contains(wanted)).expect("the line");
    until("2 tests (2 run)");
    folder.write("shop.tests.lid", format!("tests for Shop\n\n{}", TWO.replace("== -2", "== -1 - 1")));
    until("2 tests (1 run, 1 unchanged)");
    let _ = watching.kill();
    let _ = watching.wait();
}

// ---- Saved results ----

// @spec TESTLIB-010, TESTLIB-011, TESTLIB-012, TESTLIB-013
#[test]
fn a_result_is_saved_by_name_and_compared() {
    let folder = shop("test adds_up: receipt([\"Tea\", \"Milk\", \"Cake\"]) == saved(\"receipt\")\n\ntest is_kind: double(1) == 2\n");
    says(&folder, &["check", "shop.lid"], 1, &["there is no saved result called receipt", "try: lidra test shop.lid --save receipt"]);
    assert!(!folder.0.join("saved").exists());
    says(&folder, &["test", "shop.lid", "--save", "recipe"], 2, &["no test of shop.lid uses a saved result called recipe"]);
    says(&folder, &["test", "shop.lid", "--save", "receipt"], 0, &["Saved 3 lines in saved/receipt.txt"]);
    assert_eq!(std::fs::read_to_string(folder.0.join("saved/receipt.txt")).unwrap(), "1 x Tea\n1 x Milk\n1 x Cake");
    says(&folder, &["check", "shop.lid"], 0, &["2 tests"]);
    says(&folder, &["check", "shop.lid"], 0, &["2 tests (unchanged)"]);
    // An editor may end the last line.
    folder.write("saved/receipt.txt", "1 x Tea\n1 x Milk\n1 x Cake\n");
    says(&folder, &["check", "shop.lid"], 0, &["(1 run, 1 unchanged)"]);
    folder.write("saved/receipt.txt", "1 x Tea\n2 x Milk\n1 x Cake\nThank you");
    let said = says(&folder, &["check", "shop.lid"], 1, &["shop.tests.lid:3", "receipt is not as it was saved:\n    line 2  - 2 x Milk\n    line 2  + 1 x Milk\n    line 4  - Thank you\n", "if it should be: lidra test shop.lid --save receipt", "rule adds_up"]);
    assert!(!said.contains("Tea\n"), "{said}");
}

// @spec TESTLIB-010
#[test]
fn a_saved_result_is_a_text_for_tests() {
    let folder = shop("test {\n  const now = receipt([\"Tea\"])\n  now == saved(\"tea\")\n  saved(\"tea\").contains(\"Tea\")\n}\n");
    folder.write("shop.lid", SHOP);
    std::fs::create_dir(folder.0.join("saved")).unwrap();
    folder.write("saved/tea.txt", "1 x Tea");
    says(&folder, &["check", "shop.lid"], 0, &[]);
    folder.write("shop.lid", SHOP.replace("n * 2 }", "n * saved(\"tea\").count }"));
    says(&folder, &["check", "shop.lid"], 1, &["only a test or a test fn reads a saved result"]);
    let folder = shop("test {\n  const name = \"tea\"\n  receipt([]) == saved(name)\n}\n");
    says(&folder, &["check", "shop.lid"], 1, &["a saved result's name is written out"]);
}

// ---- Ready-made data ----

const ORDER: &str = r#"
type OrderId: Text "Identifies an order."
  rule no_id "An order has an id." { value != "" }
type Status = Open | Paid(on: Date) | Lost(why: Text)
type Line {
  name: Text
  count: Int
  price: Decimal
  rule sells "A line sells something." { count > 2 }
}
type Order {
  id: OrderId
  status: Status
  lines: List<Line>
  note: Option<Text>
  first: Int
  last: Int
  rule forwards "An order ends after it starts." { first < last }
}
type Email: Text "Where to write to."
  rule has_at "An address has an @." { value.contains("@") }
type Person {
  name: Text
  email: Email
}
type Tree {
  value: Int
  under: List<Tree>
}
"#;

// @spec TESTLIB-001
#[test]
fn data_is_made_for_a_test() {
    let folder = shop(
        r#"test {
  const order = Order.mock(id: OrderId("A-100"))
  order.id == OrderId("A-100")
  order.status == Open
  order.lines.count == 1
  order.lines.all(fn(line) { line.name == "text" and line.count > 2 })
  order.note == None
  order.first < order.last
  order == Order.mock(id: OrderId("A-100"))
}

test {
  Order.mock(first: 40).last > 40
  Order.mock(status: Lost(why: "Rain"), note: Some("Hi")).note == Some("Hi")
}

test Status.mock() == Open

test Line.mock(name: "Tea", count: 3).price == 1

test OrderId.mock() == OrderId("text")

test Date.mock() == Date(year: 2000, month: 1, day: 1)

test Tree.mock(value: 7).value == 7

test Person.mock(email: Email("a@b.example")).name == "text"

test for any n in 1 to 50 { Order.mock(first: n).last > n }
"#,
    );
    folder.write("shop.lid", format!("{SHOP}{ORDER}"));
    says(&folder, &["check", "shop.lid"], 0, &["(9 run)"]);
}

// @spec TESTLIB-002, TESTLIB-003
#[test]
fn data_that_cannot_be_made_is_said() {
    let folder = shop("test Person.mock().name == \"text\"\n");
    folder.write("shop.lid", format!("{SHOP}{ORDER}"));
    says(&folder, &["check", "shop.lid"], 1, &["no plain value was found that keeps rule has_at of Email", "try: Person.mock(email: ...)"]);
    folder.write("shop.tests.lid", "tests for Shop\n\ntest Order.mock(first: 9223372036854775807).last == 1\n");
    says(&folder, &["check", "shop.lid"], 1, &["no plain value was found that keeps rule forwards of Order", "try: Order.mock(id: ..., "]);
    folder.write("shop.tests.lid", "tests for Shop\n\ntest Order.mock(size: 1).last == 1\n");
    says(&folder, &["check", "shop.lid"], 1, &["Order has no size"]);
    folder.write("shop.tests.lid", format!("tests for Shop\n\n{TWO}"));
    folder.write("shop.lid", format!("{SHOP}{ORDER}\ntest Tree.mock().value == 1\n"));
    says(&folder, &["check", "shop.lid"], 1, &["Tree.mock is only for a tests file"]);
}

// ---- Speed ----

// @spec TESTLIB-020, TESTLIB-021
#[test]
fn speed_is_shown_and_never_judged() {
    let folder = shop(&format!("{TWO}\nspeed \"a long receipt\" {{ receipt([\"Tea\", \"Milk\", \"Cake\"]) }}\n\nspeed \"one double\" {{ double(4) }}\n"));
    says(&folder, &["check", "shop.lid"], 0, &["2 tests (2 run)"]);
    let said = says(&folder, &["speed", "shop.lid"], 0, &["a long receipt", "one double", " ns", "±"]);
    assert!(!said.contains("last time"), "{said}");
    says(&folder, &["speed", "shop.lid"], 0, &["last time"]);
    let folder = shop("speed \"odd\" { double(\"4\") }\n");
    says(&folder, &["check", "shop.lid"], 1, &["shop.tests.lid:3"]);
    let folder = shop(TWO);
    says(&folder, &["speed", "shop.lid"], 2, &["shop.lid has no speed to run"]);
}
