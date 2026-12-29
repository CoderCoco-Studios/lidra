//! Long tests in a file of their own: docs/intent/testing.

mod common;
use common::*;

const SHOP: &str = "\
goal Shop \"Sell tea.\"
  rule whole \"Nothing is free.\"

module Shop for Shop

type Tea = Green | Black

const least = 2

fn price(tea: Tea) -> Int
  keeps whole
{
  match tea {
    Green => least
    Black => 3
  }
}
";

/// A folder with the shop and this file of tests for it.
fn shop(tests: &str) -> Folder {
    let folder = Folder::with("shop.lid", SHOP);
    folder.write("shop.tests.lid", format!("tests for Shop\n\n{tests}"));
    folder
}

fn passes(folder: &Folder) -> String {
    let ran = folder.lidra(&["check", "shop.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    ran.out
}

/// What the tool says is wrong, with each file's name and line numbers as they are.
fn says(folder: &Folder) -> String {
    let ran = folder.lidra(&["intent", "shop.lid"]);
    assert_eq!((ran.code, ran.out.as_str()), (1, ""));
    ran.err
}

/// The problems in a file of tests for the shop, one to a line.
fn wrong(tests: &str) -> String {
    plain(&says(&shop(tests)))
}

fn has(found: &str, wanted: &str) {
    assert!(found.contains(wanted), "wanted {wanted:?} in:\n{found}");
}

// Tests files

// @spec TEST-001, TEST-003
#[test]
fn a_tests_file_belongs_to_the_file_beside_it() {
    let folder = shop("test whole: price(Green) == least\ntest whole: price(Black) == 3\n");
    has(&passes(&folder), "2 tests (2 run)");
    has(&folder.lidra(&["intent", "shop.lid"]).out, "proved by the tests on lines 3 of shop.tests.lid and 4 of shop.tests.lid");
    has(&wrong("test whole: price(Green) == 3\n"), "3: test failed\n  price(Green) gave 2\n  expected 3\n  rule whole: Nothing is free.\n  goal Shop: Sell tea.\n");
}

// @spec TEST-001
#[test]
fn files_that_are_imported_have_their_tests_too() {
    let folder = Folder::with("shop.lid", "goal Shop \"Sell.\"\nmodule Shop for Shop\nimport two from Orders\ntest two() == 2\n");
    folder.write("orders.lid", "goal Orders \"Count.\"\nmodule Orders for Orders\nexport fn two() -> Int { one() + 1 }\nfn one() -> Int { 1 }\n");
    folder.write("orders.tests.lid", "tests for Orders\n\ntest one() == 2\n");
    has(&says(&folder), "orders.tests.lid:3:1: test failed\n");
}

// @spec TEST-002
#[test]
fn a_tests_file_names_its_program() {
    let start = "a tests file starts with the name of the file beside it";
    for first in ["tests for Shops\n", "goal Shop \"Sell.\"\n", "tests Shop\n", ""] {
        let folder = Folder::with("shop.lid", SHOP);
        folder.write("shop.tests.lid", first);
        let found = plain(&says(&folder));
        has(&found, &format!("1: {start}\n  try: tests for Shop\n"));
    }
    let ran = shop("test price(Green) == 2\n").lidra(&["check", "shop.tests.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (2, "shop.tests.lid holds the tests of shop.lid, which are run with it: lidra check shop.lid\n"));
}

// @spec TEST-003
#[test]
fn a_tests_file_has_names_of_its_own() {
    let folder = shop("type Cup {\n  tea: Tea\n}\n\nconst cups = [Cup(tea: Green), Cup(tea: Black)]\n\nfn cost(cup: Cup) -> Int { price(cup.tea) }\n\ntest cups.map(cost) == [2, 3]\n");
    passes(&folder);
    has(&wrong("const least = 3\ntest least == 3\n"), "3: there is already a const called least in shop.lid\n");
    has(&wrong("fn main() { price(Green) }\n"), "3: main belongs in the program's own file");
    has(&wrong("action up() {}\n"), "3: a tests file holds tests, and what they need: mock, test fn, fn, type, error and const");
    let folder = Folder::with("shop.lid", SHOP.to_string() + "test cup() == 2\n");
    folder.write("shop.tests.lid", "tests for Shop\n\nfn cup() -> Int { 2 }\ntest cup() == 2\n");
    has(&plain(&says(&folder)), "there is no function called cup");
}

// @spec TEST-004
#[test]
fn what_only_tests_do_stands_in_a_tests_file() {
    let only = "stands only in a tests file, which is shop.tests.lid for shop.lid";
    has(&problems("test {\n  step \"one\" { 1 == 1 }\n}\n"), &format!("4: a step {only}"));
    has(&problems("test fn two() -> Int { 2 }\n"), &format!("3: a test fn {only}"));
    // These are names anywhere else.
    works("fn step(swap: Int) -> Int { swap }\nfn mock(tests: Int) -> Int { step(tests) }\ntest mock(2) == 2\n");
}

fn works(code: &str) {
    assert_eq!(problems_of(code), "");
}

fn problems_of(code: &str) -> String {
    let ran = Folder::with("try.lid", format!("{TOP}{code}")).lidra(&["intent", "try.lid"]);
    plain(&ran.err)
}

// @spec TEST-005
#[test]
fn a_tests_file_uses_what_another_exports() {
    let folder = shop("import cups from tests Cups\n\ntest cups(2) == 4\n");
    folder.write("cups.lid", "goal Cups \"Hold.\"\nmodule Cups for Cups\nconst each = 2\n");
    folder.write("cups.tests.lid", "tests for Cups\n\nexport test fn cups(count: Int) -> Int { count * each }\ntest fn own() -> Int { 1 }\nexport fn plain() -> Int { own_plain() }\nfn own_plain() -> Int { 1 }\ntest own() == plain()\n");
    has(&says(&folder), "cups.tests.lid:5:1: only a mock or a test fn is exported from a tests file\n");
    folder.write("cups.tests.lid", "tests for Cups\n\nexport test fn cups(count: Int) -> Int { count * each }\ntest fn own() -> Int { 1 }\ntest own() == 1\n");
    passes(&folder);
    folder.write("shop.tests.lid", "tests for Shop\n\nimport own from tests Cups\n\ntest own() == 1\n");
    has(&says(&folder), "shop.tests.lid:3:8: the tests for Cups keep own to themselves. Put export before it there\n");
    folder.write("shop.tests.lid", "tests for Shop\n\nimport a from tests Mugs\n\ntest a() == 1\n");
    has(&says(&folder), "shop.tests.lid:3:21: there is no file mugs.tests.lid beside this one\n");
    let folder = Folder::with("shop.lid", "goal Shop \"Sell.\"\nmodule Shop for Shop\nimport cups from tests Cups\ntest cups(2) == 4\n");
    has(&says(&folder), "shop.lid:3:18: only a tests file imports from tests\n");
}

// @spec TEST-006
#[test]
fn a_program_holds_nothing_of_its_tests() {
    let folder = Folder::with("try.lid", format!("{TOP}fn main(terminal: Terminal) {{ terminal.print(\"hi\") }}\n"));
    let before = folder.written();
    folder.write("try.tests.lid", "tests for Try\n\nconst far = 123456\n\ntest far == 123456\n");
    assert_eq!(folder.written(), before);
}

// Steps and checks

// @spec TEST-010, TEST-013
#[test]
fn every_line_that_holds_or_not_is_a_check() {
    passes(&shop(
        "test {\n  const green = price(Green)\n  green == 2\n  step \"black costs more\" {\n    const black = price(Black)\n    black > green\n  }\n  step \"and by one\" {\n    for more in 0 until 1 { black - more >= green }\n    if black == 3 { green == 2 }\n  }\n}\n",
    ));
    let found = |line: &str| wrong(&format!("test {{\n  {line}\n  price(Green) == 2\n}}\n"));
    has(&found("price(Black) == 4"), "4: test failed\n  price(Black) gave 3\n  expected 4\n");
    has(&found("price(Black) > 4"), "4: test failed\n  price(Black) > 4 gave false\n  expected true\n");
    has(&found("for n in 1 to 3 { price(Green) >= n }"), "4: test failed\n  price(Green) >= n gave false\n  expected true\n");
    has(&found("if price(Green) == 2 { price(Black) == 2 }"), "4: test failed\n  price(Black) gave 3\n  expected 2\n");
    // The same goes for a test beside the code.
    has(&problems("test {\n  1 + 1 == 3\n  2 == 2\n}\n"), "4: test failed\n  1 + 1 gave 2\n  expected 3\n");
    has(&wrong("test for any n: Int in 0 to 9 {\n  n < 5\n  n >= 0\n}\n"), "4: test failed\n  with n = 5\n  n < 5 gave false\n  expected true\n");
}

// @spec TEST-010
#[test]
fn one_test_that_fails_leaves_the_others() {
    let found = wrong("test {\n  price(Green) == 1\n  price(Black) == 3\n}\ntest price(Green) == 2\ntest {\n  price(Green) == 2\n  price(Black) == 1\n}\ntest price(Black) == 0\n");
    assert_eq!(found.matches("test failed").count(), 3, "{found}");
    has(&found, "4: test failed\n  price(Green) gave 2\n  expected 1\n");
    has(&found, "10: test failed\n  price(Black) gave 3\n  expected 1\n");
    has(&found, "12: test failed\n  price(Black) gave 3\n  expected 0\n");
}

// @spec TEST-011
#[test]
fn a_test_checks_something() {
    let none = "nothing in this test holds or not, so it proves nothing";
    has(&wrong("test {\n  const _ = price(Green)\n}\n"), &format!("3: {none}"));
    has(&wrong("test {\n  step \"one\" { const _ = price(Green) }\n}\n"), &format!("3: {none}"));
    has(&wrong("test {\n  price(Green) == 2\n  price(Green)\n}\n"), "5: the last line of a test holds or not, but this gives an Int");
}

// @spec TEST-012, TEST-014
#[test]
fn a_failure_lists_the_steps() {
    let found = wrong("test whole {\n  step \"green is cheap\" { price(Green) == 2 }\n  step \"black is cheaper\" {\n    price(Black) == 1\n    price(Green) == 0\n  }\n  step \"both\" { price(Green) == price(Black) }\n}\n");
    has(&found, "6: test failed\n  ok        green is cheap\n  failed    black is cheaper\n    price(Black) gave 3\n    expected 1\n  not run   both\n  rule whole: Nothing is free.\n");
    assert!(!found.contains("price(Green) gave"), "{found}");
    let bug = wrong("fn none(tea: Tea) -> Int { if tea == Green { bug \"no tea\" } else { 1 } }\n\ntest {\n  step \"one\" { price(Green) == 2 }\n  step \"two\" { none(Green) == 1 }\n}\n");
    has(&bug, "5: this test stopped before it finished\n  ok        one\n  failed    two\n    shop.tests.lid:3:");
    let any = wrong("test for any tea: Tea {\n  step \"small\" { price(tea) < 9 }\n  step \"even\" { price(tea) == 2 }\n}\n");
    has(&any, "5: test failed\n  with tea = Black\n  ok        small\n  failed    even\n    price(tea) gave 3\n    expected 2\n");
}

// @spec TEST-013
#[test]
fn steps_stand_straight_in_a_test() {
    let straight = "a step stands straight in a test, not inside something else";
    has(&wrong("test {\n  if price(Green) == 2 {\n    step \"one\" { 1 == 1 }\n  }\n}\n"), &format!("5: {straight}"));
    has(&wrong("test {\n  step \"one\" {\n    step \"two\" { 1 == 1 }\n  }\n}\n"), &format!("5: {straight}"));
    has(&wrong("test {\n  step \"\" { 1 == 1 }\n}\n"), "4: a step says what happens in it");
    has(&wrong("test {\n  step \"one\" {}\n  1 == 1\n}\n"), "4: this step does nothing");
}

// Shared setup

// @spec TEST-004, TEST-010, TEST-014
#[test]
fn a_test_fn_holds_what_tests_share() {
    let setup = "test fn green_is(wanted: Int) -> Int {\n  step \"green\" { price(Green) == wanted }\n  price(Black)\n}\n\n";
    passes(&shop(&format!("{setup}test {{ green_is(2) == 3 }}\n")));
    let found = wrong(&format!("{setup}test {{\n  step \"first\" {{ price(Black) == 3 }}\n  const black = green_is(1)\n  step \"last\" {{ black == 3 }}\n}}\n"));
    has(&found, "4: test failed\n  ok        first\n  failed    green\n    price(Green) gave 2\n    expected 1\n    in the test at shop.tests.lid:8:1\n  not run   last\n");
    has(&wrong(&format!("{setup}fn plain() -> Int {{ green_is(2) }}\n\ntest plain() == 3\n")), "8: only a test or a test fn calls green_is");
    has(&wrong("test fn a() fails NotANumber { try Int(\"a\") == 2 }\n\ntest {\n  a()\n  1 == 1\n}\n"), "3: a test fn lists no errors, since one that turns up ends the test");
}

// @spec TEST-012
#[test]
fn an_error_in_a_test_fn_ends_the_test() {
    let found = wrong("test fn read(words: Text) -> Int { Int(words) }\n\ntest {\n  step \"well\" { read(\"1\") == 1 }\n  step \"badly\" { read(\"a\") == 1 }\n}\n");
    has(&found, "5: test failed\n  ok        well\n  failed    badly\n    Int(words) gave back NotANumber: ");
}

// @spec TEST-001
#[test]
fn a_tests_file_is_put_in_the_layout() {
    let folder = shop("test fn  two()->Int{2}\n\ntest whole {\nstep   \"one\"  {\nconst a=two()\na==2 }\n}\n");
    has(&passes(&folder), "Put shop.tests.lid in Lidra's layout: ");
    let text = std::fs::read_to_string(folder.0.join("shop.tests.lid")).unwrap();
    assert_eq!(text, "tests for Shop\n\ntest fn two() -> Int { 2 }\n\ntest whole {\n  step \"one\" {\n    const a = two()\n    a == 2\n  }\n}\n");
}
