//! Programs of many files: docs/intent/structure.

mod common;
use common::*;

/// A folder with these files, the first of which is the program.
fn folder(files: &[(&str, &str)]) -> Folder {
    let folder = Folder::new();
    for (name, code) in files {
        folder.write(name, code);
    }
    folder
}

fn intent(files: &[(&str, &str)]) -> Ran {
    folder(files).lidra(&["intent", files[0].0])
}

fn works(files: &[(&str, &str)]) {
    let ran = intent(files);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{files:?}");
}

/// The problems, each with the name of its file in front.
fn wrong(files: &[(&str, &str)]) -> String {
    let ran = intent(files);
    assert_eq!((ran.code, ran.out.as_str()), (1, ""), "{files:?}");
    let mut found = String::new();
    for line in ran.err.lines() {
        if let Some((file, rest)) = line.split_once(".lid:") {
            if !file.contains(' ') {
                let mut parts = rest.splitn(3, ':');
                let (at, _, what) = (parts.next().unwrap(), parts.next(), parts.next().unwrap());
                found += &format!("{file} {at}:{what}\n");
            }
        }
    }
    found
}

const ORDERS: &str = "\
module Orders \"Know what was bought.\"
  rule whole \"An order is counted once.\"

export const vat = 0.2
export type Size = Small | Large(extra: Int)
export type Order {
  size: Size
  price: Decimal
}
export error TooMany(count: Int) \"{count} is too many.\"
export fn total(order: Order) -> Decimal
  keeps whole
{
  order.price * (1 + vat)
}
fn hidden() -> Int { 2 }
test hidden() == 2
test whole: total(Order(size: Small, price: 10)) == 12
";

fn shop(rest: &str) -> String {
    format!("module Shop \"Sell things.\"\n\n{rest}")
}

// Files

// @spec STR-001, STR-004, STR-006, STR-031
#[test]
fn files_use_what_others_export() {
    let code = shop(
        "import Order, Size, TooMany, total, vat from Orders

fn price(order: Order) -> Decimal fails TooMany {
  const extra = match order.size {
    Small => 0
    Large(extra) => extra
  }
  if extra > 9 { fail TooMany(extra) }
  total(order) + extra
}
test price(Order(size: Large(3), price: 10)) == 15
test price(Order(size: Large(10), price: 10)) fails TooMany(10)
test vat == 0.2
",
    );
    works(&[("shop.lid", &code), ("orders.lid", ORDERS)]);
}

// @spec STR-001
#[test]
fn a_module_is_found_by_its_name() {
    let count = "module WordCount \"Count.\"\nexport fn two() -> Int { 2 }\n";
    works(&[("shop.lid", &shop("import two from WordCount\ntest two() == 2\n")), ("word_count.lid", count)]);
    let found = wrong(&[("shop.lid", &shop("import two from WordCount\ntest two() == 2\n"))]);
    assert_eq!(found, "shop 3: there is no file word_count.lid beside this one\n");
}

// @spec STR-001
#[test]
fn files_reached_through_others_are_part_of_the_program() {
    let middle = "module Middle \"Pass on.\"\nimport two from Last\nexport fn four() -> Int { two() + two() }\n";
    let last = "module Last \"Two.\"\nexport fn two() -> Int { 2 }\ntest two() == 3\n";
    let ran = intent(&[("shop.lid", &shop("import four from Middle\ntest four() == 4\n")), ("middle.lid", middle), ("last.lid", last)]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.starts_with("last.lid:3:1: test failed\n"), "{}", ran.err);
    assert!(ran.err.ends_with("  module Last: Two.\n"), "{}", ran.err);
}

// @spec STR-002
#[test]
fn a_file_is_named_after_its_module() {
    let ran = Folder::with("other.lid", "module WordCount \"A.\"\nfn a() -> Int { 1 }\n").lidra(&["intent", "other.lid"]);
    assert_eq!(plain(&ran.err), "1: this file holds WordCount, so its name should be word_count.lid\n  module WordCount: A.\n");
    let ran = Folder::with("other.lid", "app Todo \"A.\"\n  state n: Int = 0\naction up() { n += 1 }\n").lidra(&["intent", "other.lid"]);
    assert_eq!(plain(&ran.err), "1: this file holds Todo, so its name should be todo.lid\n  app Todo: A.\n");
}

// @spec STR-003
#[test]
fn imports_come_first() {
    let early = "import vat from Orders\nmodule Shop \"Sell.\"\ntest vat == 0.2\n";
    assert_eq!(wrong(&[("shop.lid", early), ("orders.lid", ORDERS)]), "shop 1: a file starts with its module or app line\n");
    let late = shop("const two = 2\nimport vat from Orders\ntest vat == 0.2 * (two - 1)\n");
    assert_eq!(wrong(&[("shop.lid", &late), ("orders.lid", ORDERS)]), "shop 4: imports come straight after the module or app line\n");
}

// @spec STR-004
#[test]
fn only_what_is_exported_can_be_imported() {
    assert_eq!(
        wrong(&[("shop.lid", &shop("import hidden, totl from Orders\n")), ("orders.lid", ORDERS)]),
        "shop 3: Orders keeps hidden to itself. Put export before it there\nshop 3: Orders has nothing called totl\n"
    );
}

// @spec STR-005
#[test]
fn a_test_an_action_and_an_import_are_not_exported() {
    has(&problems("export test 1 == 1\n"), "3: a test is not something another file can use, so it is not exported");
    has(&app_problems("export action add() { total += 1 }\n"), "6: an action belongs to its app, so it is not exported");
    has(&problems("export import two from Other\n"), "3: an import is not exported. Other files import it from where it is declared");
}

// @spec STR-006
#[test]
fn a_case_comes_with_its_type() {
    let code = shop("import Order from Orders\nfn small(order: Order) -> Bool { order.size is Small }\n");
    let ran = intent(&[("shop.lid", &code), ("orders.lid", ORDERS)]);
    assert!(ran.err.contains(": this is a case of Size, which this file does not import\n"), "{}", ran.err);
    assert!(ran.err.contains("\n  try: import Size from Orders\n"), "{}", ran.err);
    works(&[("shop.lid", &code.replace("import Order", "import Order, Size")), ("orders.lid", ORDERS)]);
}

// @spec STR-007
#[test]
fn as_gives_an_import_another_name() {
    works(&[("shop.lid", &shop("import vat as tax from Orders\nconst vat = 3\ntest tax * vat == 0.6\n")), ("orders.lid", ORDERS)]);
    has(&wrong(&[("shop.lid", &shop("import vat as tax from Orders\ntest tax == vat\n")), ("orders.lid", ORDERS)]), "shop 4: nothing here is called vat");
}

// @spec STR-008
#[test]
fn an_imported_name_is_not_used_twice() {
    let own = shop("import vat from Orders\nconst vat = 3\ntest vat == 3\n");
    assert_eq!(wrong(&[("shop.lid", &own), ("orders.lid", ORDERS)]), "shop 4: vat is already imported on line 3\n");
    let ran = intent(&[("shop.lid", &own), ("orders.lid", ORDERS)]);
    assert!(ran.err.contains("\n  try: import vat as another_name from Orders\n"), "{}", ran.err);
    let other = "module Other \"Other.\"\nexport const vat = 1\n";
    let twice = shop("import vat from Orders\nimport vat from Other\ntest vat == 3\n");
    assert_eq!(wrong(&[("shop.lid", &twice), ("orders.lid", ORDERS), ("other.lid", other)]), "shop 4: vat is already imported on line 3\n");
}

// @spec STR-009
#[test]
fn every_import_is_used() {
    let code = shop("import Order, TooMany, total, vat from Orders\ntest vat == 0.2\n");
    assert_eq!(
        wrong(&[("shop.lid", &code), ("orders.lid", ORDERS)]),
        "shop 3: nothing in this file uses Order\nshop 3: nothing in this file uses TooMany\nshop 3: nothing in this file uses total\n"
    );
    let used = shop("import Order, TooMany, total from Orders\nfn all(of: Order) -> Decimal fails TooMany { if of.price > 9 { fail TooMany(9) } else { [of].map(total)[0] else 0 } }\n");
    works(&[("shop.lid", &used), ("orders.lid", ORDERS)]);
}

// @spec STR-010
#[test]
fn files_do_not_go_round_in_a_circle() {
    let a = "module A \"A.\"\nimport two from B\nexport fn one() -> Int { two() }\n";
    let b = "module B \"B.\"\nimport three from C\nexport fn two() -> Int { three() }\n";
    let c = "module C \"C.\"\nimport one from A\nexport fn three() -> Int { one() }\n";
    assert!(wrong(&[("a.lid", a), ("b.lid", b), ("c.lid", c)]).contains("a 2: files cannot import each other in a circle: A, B, C, A\n"));
    let own = "module A \"A.\"\nimport one from A\nexport fn one() -> Int { 1 }\n";
    has(&wrong(&[("a.lid", own)]), "a 2: a file does not import itself");
}

// @spec STR-011
#[test]
fn a_program_has_one_main() {
    let other = "module Other \"Other.\"\nexport const two = 2\nfn main(terminal: system.Terminal) { terminal.print(\"b\") }\n";
    let code = shop("import two from Other\nfn main(terminal: system.Terminal) { terminal.print(\"{two}\") }\n");
    assert_eq!(wrong(&[("shop.lid", &code), ("other.lid", other)]), "other 3: a program has one main, and shop.lid already holds it\n");
}

// Names

// @spec STR-015
#[test]
fn a_name_inside_a_function_is_new() {
    has(&problems("fn two() -> Int { 2 }\nfn f(two: Int) -> Int { two }\n"), "4: two is already a function on line 3, and one name means one thing");
    has(&problems("const big = 9\nfn f() -> Int {\n  const big = 2\n  big\n}\n"), "5: big is already a const on line 3, and one name means one thing");
    has(&problems("fn f(a: Int) -> Int {\n  const a = 2\n  a\n}\n"), "4: a is already a parameter on line 3, and one name means one thing");
    has(&problems("fn f(all: List<Int>) -> Int {\n  var a = 2\n  for a in all { a += a }\n  a\n}\n"), "5: a is already a var on line 4, and one name means one thing");
    let code = shop("import vat from Orders\nfn f(vat: Int) -> Int { vat }\n");
    has(&wrong(&[("shop.lid", &code), ("orders.lid", ORDERS)]), "shop 4: vat is already imported on line 3, and one name means one thing");
}

// @spec STR-016, STR-017
#[test]
fn a_name_that_is_not_needed_is_an_underscore() {
    has(&problems("fn f(a: Int) -> Int { 2 }\n"), "3: a is never used");
    has(&problems("fn f(all: List<Int>) -> Int {\n  var n = 0\n  for a in all { n += 1 }\n  n\n}\n"), "5: a is never used");
    has(&problems("fn f(_: Int) -> Int { _ }\n"), "3: _ stands for a value that is not needed, so there is nothing to use");
    passes("fn f(_: Int) -> Int {\n  const _ = 2\n  const _ = 3\n  3\n}\nfn run(do: fn(a: Int, b: Text) -> Int) -> Int { do(a: 1, b: \"\") }\ntest f(1) == 3\ntest run(fn(_, _) { 4 }) == 4\n");
}

// Reasons across files

// @spec STR-020
#[test]
fn a_module_is_in_one_that_exists() {
    let code = "module Shop in Company \"Sell.\"\n";
    assert_eq!(wrong(&[("shop.lid", code)]), "shop 1: there is no module or app called Company in this folder\n");
    let up = "module Up in Shop \"B.\"\nexport const two = 2\n";
    let found = wrong(&[("shop.lid", "module Shop in Up \"A.\"\nconst one = 1\n"), ("up.lid", up)]);
    has(&found, "shop 1: Shop would be in itself, through Up");
    has(&whole_file_problems("module Try in Try \"A.\"\nconst one = 1\n"), "1: Try would be in itself");
}

// @spec STR-020
#[test]
fn a_module_above_needs_no_import() {
    // Nothing here imports the shop, which the orders are in.
    let orders = ORDERS.replace("module Orders", "module Orders in Shop");
    let code = shop("import vat from Orders\ntest vat == 0.2\n");
    works(&[("orders.lid", &orders), ("shop.lid", &code)]);
}

// @spec STR-020, TOOL-011
#[test]
fn a_module_can_serve_the_goal_of_another() {
    let shop = "module Shop \"Sell.\"\n  rule fair \"One price for all.\"\n";
    let orders = "module Orders in Shop\nexport fn one() -> Int\n  keeps Shop.fair\n{ 1 }\ntest Shop.fair: one() == 1\n";
    works(&[("orders.lid", orders), ("shop.lid", shop)]);
    let broken = orders.replace("== 1", "== 2");
    let folder = Folder::with("orders.lid", &broken);
    folder.write("shop.lid", shop);
    let ran = folder.lidra(&["test", "orders.lid"]);
    assert!(ran.err.contains("  rule fair: One price for all.\n  module Shop: Sell.\n"), "{}", ran.err);
}

// @spec STR-025, LANG-011
#[test]
fn a_module_without_code_is_proved_by_those_in_it() {
    let folder = Folder::with("shop.lid", "module Shop \"Sell.\"\n  rule fair \"One price for all.\"\n");
    folder.write("till.lid", "module Till in Shop\n");
    let orders = "module Orders in Till \"Count.\"\nexport fn one() -> Int\n  keeps Shop.fair\n{\n  1\n}\n";
    folder.write("orders.lid", orders);
    folder.write("apart.lid", "module Apart \"Not read.\"\nfn wrong( {\n");
    let ran = folder.lidra(&["test", "shop.lid"]);
    assert_eq!((ran.code, plain(&ran.err)), (1, "2: rule fair has no test\n  module Shop: Sell.\n".into()));
    folder.write("orders.lid", format!("{orders}test Shop.fair: one() == 1\n"));
    let ran = folder.lidra(&["test", "shop.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    let told = folder.lidra(&["intent", "shop.lid"]).out;
    assert!(told.starts_with("module Shop: Sell.\n  rule fair: One price for all.\n    kept by fn one\n    proved by the test on line 7 of orders.lid\n  module Till\n    module Orders: Count.\n"), "{told}");
}

// @spec STR-022
#[test]
fn a_rule_of_a_module_above_can_be_kept() {
    let code = "module Shop \"Sell.\"\n  rule every_sale \"Every sale is counted.\"\nimport one from Orders\ntest every_sale: one() == 1\n";
    let orders = "module Orders in Shop \"Count.\"\nexport fn one() -> Int\n  keeps Shop.every_sale\n{\n  1\n}\ntest Shop.every_sale: one() == 1\n";
    works(&[("shop.lid", code), ("orders.lid", orders)]);
    let apart = orders.replace("Orders in Shop", "Orders");
    has(&wrong(&[("shop.lid", code), ("orders.lid", &apart)]), "orders 3: this file is not in Shop, so its rules are not kept here");
}

// @spec STR-023
#[test]
fn misusing_an_imported_function_shows_the_rule_it_keeps() {
    let ran = intent(&[("shop.lid", &shop("import total from Orders\ntest total(3) == 3\n")), ("orders.lid", ORDERS)]);
    assert!(ran.err.contains("\n  rule whole: An order is counted once.\n"), "{}", ran.err);
}

// @spec STR-024
#[test]
fn intent_puts_a_goal_under_the_one_above_it() {
    let orders = ORDERS.replace("module Orders", "module Orders in Shop");
    let ran = intent(&[("shop.lid", &shop("import vat from Orders\ntest vat == 0.2\n")), ("orders.lid", &orders)]);
    let goals: Vec<&str> = ran.out.lines().filter(|line| line.trim_start().starts_with("module ")).collect();
    assert_eq!(goals, ["module Shop: Sell things.", "  module Orders: Know what was bought."]);
    assert!(ran.out.contains("\n    rule whole: An order is counted once.\n"), "{}", ran.out);
}

// Fixed values

// @spec STR-030
#[test]
fn a_const_that_takes_too_long_stops_the_build() {
    let code = "fn long(turns: Int) -> Int {\n  var sum = 0\n  for n in 1 to turns { sum += n.remainder(3) }\n  sum\n}\n";
    has(&problems(&format!("{code}const much = long(20_000_000)\n")), "8: much cannot be worked out: it takes more than ten million turns and calls");
    passes(&format!("{code}const some = long(5_000_000)\ntest some > 5\n"));
}

// @spec LANG-051, LANG-052
#[test]
fn a_var_is_inside_a_function_and_changes() {
    has(&problems("var a = 2\n"), "3: a var lives inside one function. Outside, use const, or a state in an app");
    has(&problems("fn f() -> Int {\n  var a = 2\n  a\n}\n"), "4: a never changes, so it is a const");
}

// @spec LANG-055
#[test]
fn a_const_that_fails_stops_the_build() {
    has(&problems("const a = Int(\"x\")\n"), "3: a cannot be worked out: \"x\" is not a number.");
}

// @spec LANG-054, TOOL-036
#[test]
fn consts_are_worked_out_while_building() {
    let code = "type Size = Small | Large(extra: Int)\ntype Pair {\n  a: Int\n  b: Bool\n}\ntype Line {\n  name: Text\n  size: Size\n  pair: Pair\n  next: Option<Text>\n}\n\
        error Bad(n: Int) \"{n} is bad.\"\n\
        const words = [\"a\\\"\\n?é\", \"\", long]\nconst long = \"x{1 + 1}\"\n\
        const numbers = [1.5, -2, 12345678901234567890.12345]\nconst floats: List<Float> = [0.1, -2.5, 1e300]\nconst ints: List<Int8> = [-128, 127]\nconst least: List<Int> = [-9223372036854775807 - 1]\n\
        const ages: Map<Text, Int> = [\"Ann\": 1, \"Bo\": 2, long: 3]\nconst none: Map<Text, Int> = [:]\nconst some = Set([3, 4])\n\
        const lines = [Line(name: long, size: Large(2), pair: Pair(a: 1, b: true), next: Some(long)), Line(name: \"\", size: Small, pair: Pair(a: 2, b: false), next: None)]\n\
        const whys: List<Error> = [Bad(7), DivideByZero]\nconst bytes = \"hé\".bytes\nconst total = added()\nconst sizes = [Small]\n\
        fn added() -> Int {\n  var sum = 0\n  for n in 1 to 1000 { sum += n }\n  sum\n}\n\
        fn main(t: system.Terminal) {\n  var mine = words\n  mine = mine.add(\"new\")\n  mine[0] = \"changed\"\n  t.print(\"{mine.join(\"|\")} {words.join(\"|\")}\")\n  for n in numbers { t.print(\"{n}\") }\n  for n in floats { t.print(\"{n}\") }\n  for n in ints { t.print(\"{n}\") }\n  for n in least { t.print(\"{n}\") }\n  var older = ages\n  older[\"Cy\"] = 9\n  for name, age in older { t.print(\"{name} {age}\") }\n  t.print(\"{ages[long] else 0} {ages[\"Cy\"] else 0} {none.count} {some.count}\")\n  for line in lines {\n    const extra = match line.size {\n      Small => 0\n      Large(extra) => extra\n    }\n    const next = line.next else \"none\"\n    t.print(\"{line.name} {extra} {line.pair.a} {next}\")\n  }\n  for why in whys { t.print(why.message) }\n  t.print(\"{bytes.count} {total} {sizes.count}\")\n}\n"
        .replace("{mine.join(\"|\")} {words.join(\"|\")}\")", "{one} {two}\")")
        .replace("  t.print(\"{one}", "  const one = mine.join(\"|\")\n  const two = words.join(\"|\")\n  t.print(\"{one}")
        .replace("{ages[long] else 0} {ages[\"Cy\"] else 0} {none.count}", "{known} {unknown} {none.count}")
        .replace("  t.print(\"{known}", "  const known = ages[long] else 0\n  const unknown = ages[\"Cy\"] else 0\n  t.print(\"{known}");
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(
        ran.out,
        "changed||x2|new a\"\n?é||x2\n1.5\n-2\n12345678901234567890.12345\n0.1\n-2.5\n1e300\n-128\n127\n-9223372036854775808\nAnn 1\nBo 2\nx2 3\nCy 9\n3 0 0 2\nx2 2 1 x2\n 0 2 none\n7 is bad.\nCan't divide by 0.\n3 500500 1\n"
    );
    // Nothing that works one out is in the program.
    let code = folder.written();
    assert!(!code.contains("k_c_"), "{}", code.lines().filter(|line| line.contains("k_c_")).collect::<Vec<_>>().join("\n"));
    assert!(!code.contains("f_Try_added"));
}

// @spec STR-073
#[test]
fn a_program_may_use_the_names_that_screens_use() {
    holds(
        "type Size = Little | Big
type Key {
  size: Size
  drop: Drop
}
type Drop {
  size: Size
}
view Page(size: Size) { Words(if size == Big { \"big\" } else { \"little\" }) }
view Chart() { Drawing(label: \"Room\", draw: fn(room) { [Part(label: \"{room.wide}\", shapes: [])] }) }
",
        &["Key(size: Big, drop: Drop(Little)).drop.size == Little", "Page(Big).read() == [\"big\"]", "Chart().read() == [\"Room\", \"300\"]"],
    );
    has(&problems("type List {\n  a: Int\n}"), "3: Lidra already has a type called List");
}

// @spec STR-072
#[test]
fn the_inside_of_lidras_own_library_is_not_in_the_way() {
    holds("fn order_of(n: Int) -> Int { n }\nfn make_queue(n: Int) -> Int { n + 1 }", &["order_of(1) == 1", "make_queue(1) == 2"]);
    has(&problems("fn a() -> List<Int> { order_of(keys: [2, 1], largest_first: false) }"), "3: there is no function called order_of");
}
