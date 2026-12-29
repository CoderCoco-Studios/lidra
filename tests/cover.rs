//! Coverage: docs/intent/coverage.

mod common;
use common::*;

const SHOP: &str = r#"goal Shop "Sell tea."
  rule paid_once "Nobody pays twice for one order."
  choice whole_cups "Cups are sold whole."

module Shop for Shop

fn pay(paid: List<Int>, order: Int) -> List<Int>
  keeps paid_once
{
  if paid.contains(order) { return paid }
  paid.add(order)
}

fn total(cups: Int) -> Int { cups * 3 }

test paid_once { total(2) == 6 }
"#;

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

// @spec COVER-001, COVER-002
#[test]
fn a_rule_whose_tests_miss_its_code_is_not_proved() {
    let folder = Folder::with("shop.lid", SHOP);
    let missed = "no test of rule paid_once runs fn pay, which keeps it";
    // The same is said when the test is only remembered.
    for _ in 0..2 {
        says(&folder, &["check", "shop.lid"], 0, &["Not proved yet:", "\n  shop.lid:7  ", missed]);
        says(&folder, &["test", "shop.lid"], 1, &["shop.lid:7:4: ", missed]);
        let told = says(&folder, &["intent", "shop.lid"], 0, &["\n    not proved: no test of it runs fn pay\n"]);
        assert!(!told.contains("proved by"), "{told}");
    }
    folder.write("shop.lid", format!("{SHOP}\ntest paid_once {{ pay(paid: [1], order: 1) == [1] }}\n"));
    let said = says(&folder, &["test", "shop.lid"], 0, &[]);
    assert!(!said.contains("which keeps it"), "{said}");
    says(&folder, &["intent", "shop.lid"], 0, &["\n    proved by the tests on lines "]);
}

/// Code that its tests run in part. Two lines of `total` never run, and no test is of
/// `refund` or `loud`.
const PARTLY: &str = r#"goal Shop "Sell tea."
  rule paid_once "Nobody pays twice for one order."

module Shop for Shop

fn pay(paid: List<Int>, order: Int) -> List<Int>
  keeps paid_once
{
  if paid.contains(order) { return paid }
  paid.add(order)
}

fn total(cups: Int) -> Int {
  if cups > 10 {
    const cheap = cups * 2
    return cheap
  }
  cups * 3
}

fn refund(cups: Int) -> Int {
  const all = total(cups)
  all - 1
}

fn loud() -> Int
  untested "Only a person can hear it."
{
  4
}

test paid_once { pay(paid: [1], order: 2) == [1, 2] }

test { total(2) == 6 }
"#;

// @spec COVER-011, COVER-020, COVER-021, COVER-025
#[test]
fn the_report_lists_what_never_ran() {
    let folder = Folder::with("shop.lid", PARTLY);
    let first = says(&folder, &["cover", "shop.lid"], 0, &[]);
    assert_eq!(first, "\
Rules     1 of 1 have a test that runs the code that keeps them
Lines     50%    4 of 8
Branches  50%    2 of 4

Never run:
  shop.lid:6 fn pay
    rule paid_once: Nobody pays twice for one order.
    line 9, never true: if paid.contains(order) { return paid }
  shop.lid:13 fn total
    Nothing here gives it a reason. Test it, or remove it.
    lines 15 to 16: const cheap = cups * 2
  shop.lid:21 fn refund

Untested:
  shop.lid:26 fn loud: Only a person can hear it.
");
    // Remembered tests count as much as those that run.
    assert_eq!(says(&folder, &["cover", "shop.lid"], 0, &[]), first);
    says(&folder, &["intent", "shop.lid"], 0, &["fn loud untested: Only a person can hear it."]);
}

// @spec COVER-012
#[test]
fn every_way_that_a_line_can_go_is_a_branch() {
    let folder = Folder::with("ways.lid", r#"goal Ways "Try them."

module Ways for Ways

error Empty() "nothing is there"

fn first(items: List<Int>) -> Int fails Empty {
  if items.count == 0 { fail Empty() }
  items[0] else 0
}

fn sort_of(n: Int, items: List<Int>) -> Text fails Empty {
  const one = try first(items)
  const other = items[5] else 0
  match n {
    0 => "none"
    1 if one == 1 or other == 2 => "one"
    _ => "many"
  }
}

test { sort_of(n: 1, items: [1]) == "one" }
"#);
    says(&folder, &["cover", "ways.lid"], 0, &[
        "\n    line 8, never true: if items.count == 0",
        "\n    line 13, never an error to pass on: const one",
        "\n    line 9, never the value after else: items[0] else 0",
        "\n    line 14, never a value before else: const other",
        "\n    line 16: 0 => \"none\"",
        "\n    line 17, never got to its second part: 1 if one == 1",
        "\n    line 18: _ => \"many\"",
    ]);
}

// @spec COVER-024
#[test]
fn a_bar_fails_when_too_little_ran() {
    let folder = Folder::with("shop.lid", PARTLY);
    says(&folder, &["test", "shop.lid", "--lines", "50", "--branches", "50%"], 0, &["OK: "]);
    says(&folder, &["test", "shop.lid", "--lines", "51"], 1, &["Tests run 50% of the lines (4 of 8), and 51% was asked for.", "shop.lid:21 fn refund"]);
    says(&folder, &["test", "shop.lid", "--branches", "80"], 1, &["Tests run 50% of the branches (2 of 4), and 80% was asked for."]);
    says(&folder, &["test", "shop.lid", "--lines", "101"], 2, &["--lines takes a share from 0 to 100, and this is 101."]);
}

// @spec COVER-025
#[test]
fn untested_needs_a_reason_and_no_rule() {
    let folder = Folder::with("shop.lid", PARTLY.replace("\"Only a person can hear it.\"", "\"\""));
    says(&folder, &["check", "shop.lid"], 1, &["shop.lid:27:12: ", "does not say why"]);
    folder.write("shop.lid", PARTLY.replace("  keeps paid_once\n", "  keeps paid_once\n  untested \"No.\"\n"));
    says(&folder, &["check", "shop.lid"], 1, &["shop.lid:8:12: pay keeps the rule paid_once, so a test has to run it"]);
}

// @spec COVER-023
#[test]
fn the_report_is_written_for_other_tools() {
    let folder = Folder::with("shop.lid", PARTLY);
    let out = folder.0.join("lcov.info");
    says(&folder, &["cover", "shop.lid", "--lcov", &out.to_string_lossy(), "--page"], 0, &["Wrote ", "shop.cover.html"]);
    let lcov = std::fs::read_to_string(&out).unwrap();
    for wanted in ["SF:", "shop.lid\n", "FN:6,shop_pay\n", "FNDA:0,shop_refund\n", "BRDA:9,0,0,0\nBRDA:9,0,1,1\n", "DA:9,1\n", "DA:15,0\n", "LF:8\nLH:4\nend_of_record\n"] {
        assert!(lcov.contains(wanted), "wanted {wanted:?} in:\n{lcov}");
    }
    assert!(!lcov.contains("loud"), "{lcov}");
    let page = std::fs::read_to_string(folder.0.join("shop.cover.html")).unwrap();
    for wanted in ["<td>9</td><td>never true</td>", "<td>10</td><td>1 test</td>", "<td>15</td><td>never run</td>", "<td>29</td><td>untested</td>", "-&gt; List&lt;Int&gt;"] {
        assert!(page.contains(wanted), "wanted {wanted:?} in:\n{page}");
    }
}

// @spec COVER-022
#[test]
fn only_what_changed_is_reported() {
    let folder = Folder::with("shop.lid", PARTLY);
    says(&folder, &["cover", "shop.lid", "--changed"], 2, &["--changed needs Git"]);
    let git = |args: &[&str]| {
        let given = ["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false"];
        let done = std::process::Command::new("git").arg("-C").arg(&folder.0).args(given).args(args).output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    };
    git(&["init", "--quiet", "--initial-branch=main"]);
    git(&["add", "shop.lid"]);
    git(&["commit", "--quiet", "-m", "Tea"]);
    says(&folder, &["cover", "shop.lid", "--changed"], 0, &["Lines     none here, of what changed"]);
    git(&["switch", "--quiet", "-c", "cheaper"]);
    folder.write("shop.lid", PARTLY.replace("cups * 2", "cups * 1"));
    git(&["commit", "--quiet", "-a", "-m", "Cheaper"]);
    folder.write("shop.lid", PARTLY.replace("cups * 2", "cups * 1").replace("all - 1", "all - 2"));
    let said = says(&folder, &["cover", "shop.lid", "--changed"], 0, &["Lines     0%     0 of 2, of what changed", "line 15: const cheap = cups * 1", "shop.lid:21 fn refund"]);
    assert!(!said.contains("fn pay"), "{said}");
    // One that Git does not know yet is new in every line.
    folder.write("other.lid", PARTLY.replace("module Shop", "module Other"));
    says(&folder, &["cover", "other.lid", "--changed"], 0, &["Lines     50%    4 of 8, of what changed"]);
}

/// Tests that run every line and yet miss what some of them do.
const WEAK: &str = r#"goal Shop "Sell tea."
  rule paid_once "Nobody pays twice for one order."
  rule cheap_tens "Ten cups or more cost one less."

module Shop for Shop

fn pay(paid: List<Int>, order: Int) -> List<Int>
  keeps paid_once
{
  if paid.contains(order) { return paid }
  paid.add(order)
}

fn total(cups: Int) -> Int
  keeps cheap_tens
{
  var sum = cups * 3
  if cups >= 10 {
    sum -= 1
  }
  sum
}

fn waste(cups: Int) -> Int { cups + 1 }

test paid_once { pay(paid: [1], order: 1) == [1] }
test paid_once { pay(paid: [1], order: 2) == [1, 2] }
test cheap_tens { total(12) == 35 }
test cheap_tens { total(2) == 6 }
test { waste(2) > 0 }
"#;

// @spec COVER-030, COVER-031, COVER-032
#[test]
fn broken_lines_that_tests_miss_are_listed() {
    let folder = Folder::with("shop.lid", WEAK);
    let said = says(&folder, &["cover", "shop.lid", "--break"], 0, &["\
shop.lid:18: the tests did not notice
  if cups >= 10 {
  if cups > 10 {     2 tests still pass
  rule cheap_tens: Ten cups or more cost one less.
", "Broke 4 lines, one at a time. The tests noticed 3 and missed 1."]);
    assert!(!said.contains("waste"), "{said}");
    assert_eq!(std::fs::read_to_string(folder.0.join("shop.lid")).unwrap(), WEAK);
    says(&folder, &["cover", "shop.lid", "--break", "--all"], 0, &["  fn waste(cups: Int) -> Int { cups - 1 }     1 test still passes\n", "Broke 5 lines"]);
}

// @spec COVER-034
#[test]
fn a_change_that_never_ends_is_noticed_and_one_that_cannot_be_is_not_counted() {
    let folder = Folder::with("count.lid", r#"goal Count "Count down."
  rule to_none "It ends at none."

module Count for Count

fn down(from: Int) -> Int
  keeps to_none
{
  var left = from
  while left > 0 {
    left -= 1
  }
  left
}

error Low "too low"

fn low(n: Int) -> Int fails Low
  keeps to_none
{
  match n {
    0 => fail Low
    _ => n
  }
}

test to_none { down(3) == 0 }
test to_none { low(3) == 3 }
test to_none: low(0) fails Low
"#);
    says(&folder, &["cover", "count.lid", "--break"], 0, &["Broke 2 lines, one at a time. The tests noticed 2."]);
}

// @spec COVER-033
#[test]
fn how_a_screen_looks_is_not_broken() {
    let folder = Folder::with("hello.lid", r#"goal Hello "Greet."
  rule greets "It says hello."

app Hello for Hello
  state times: Int = 0

action more() { times += 1 }

view Front(shown: Hello) {
  Page(title: "Hello") {
    Column(gap: Exactly(2 + 2)) { Button(label: "More", press: more()) }
    if shown.times > 3 { Words("Many") }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test greets: after [more()] times == 1
test doing [Press("More")] shows ["More"]
"#);
    let said = says(&folder, &["cover", "hello.lid", "--break", "--all"], 0, &[]);
    assert!(!said.contains("gap"), "{said}");
    assert!(said.contains("hello.lid:12: the tests did not notice\n  if shown.times > 3"), "{said}");
}

/// Calls that take the place of the one that makes them, which fails when they do.
const ROUND: &str = r#"goal Round "Count down."

module Round for Round

error Late(left: Int) "{left} left."

recursive fn own(n: Int) -> Int fails Late
  ends "Near zero."
{
  if n < 0 { fail Late(n) }
  if n == 0 { return 7 }
  try own(n - 2)
}

recursive fn ping(n: Int) -> Int fails Late
  ends "Near zero."
{
  if n < 0 { fail Late(n) }
  if n == 0 { return 7 }
  try pong(n - 2)
}
recursive fn pong(n: Int) -> Int fails Late { try ping(n - 1) }

test own(4) == 7
test own(3) fails Late
test ping(3) == 7
test ping(4) fails Late
"#;

// @spec COVER-010, LLVM-040
#[test]
fn a_call_that_takes_the_place_of_another_is_reached() {
    let folder = Folder::with("round.lid", ROUND);
    says(&folder, &["cover", "round.lid"], 0, &["100%"]);
}
