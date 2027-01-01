//! Records, cases, collections and generics: docs/intent/data.

mod common;
use common::*;

const ORDER: &str = "type Line {\n  item: Text\n  price: Decimal\n}\ntype Order { id: Int, lines: List<Line>, note: Option<Text> }\nfn sample() -> Order { Order(id: 1, lines: [Line(item: \"Tea\", price: 4.5)], note: None) }\n";

// Records and cases

// @spec DATA-001
#[test]
fn a_record_holds_named_fields() {
    holds(ORDER, &["sample().id == 1", "sample().lines.count == 1", "(sample().lines[0] else bug \"There is one.\").price == 4.5"]);
}

// @spec DATA-002
#[test]
fn a_record_has_every_field_and_no_other() {
    has(&problems(&format!("{ORDER}fn a() -> Line {{ Line(item: \"\") }}")), "9: Line needs a value for price");
    has(&problems(&format!("{ORDER}fn a() -> Text {{ sample().nte }}")), "9: an Order has no field called nte");
    has(&problems(&format!("{ORDER}fn a() -> Text {{ sample().nte }}")), "  try: note");
}

// @spec DATA-003
#[test]
fn a_type_can_be_one_of_its_cases() {
    holds(
        "type Payment = Cash | Card(last4: Text) | Transfer(sender: Text, day: Int)\nfn words(payment: Payment) -> Text {\n  match payment {\n    Cash => \"cash\"\n    Card(last4) => last4\n    Transfer(sender, day) => \"{sender} {day}\"\n  }\n}",
        &["words(Cash) == \"cash\"", "words(Card(\"12\")) == \"12\"", "words(Transfer(sender: \"Ann\", day: 3)) == \"Ann 3\"", "words(Payment.Cash) == \"cash\"", "Card(\"1\") != Cash"],
    );
}

// @spec DATA-004
#[test]
fn a_case_two_types_share_needs_its_type() {
    let code = "type Lamp = On | Off\ntype Tap = On | Shut\n";
    has(&problems(&format!("{code}test On == On")), "5: On is a case of Lamp and of Tap");
    has(&problems(&format!("{code}test On == On")), "  try: Lamp.On or Tap.On");
    holds(code, &["Lamp.On == Lamp.On", "Tap.On != Shut", "Off != Lamp.On"]);
}

// @spec DATA-005
#[test]
fn a_type_that_holds_itself_can_end() {
    has(&problems("type A { next: A }"), "3: an A would hold another A without end. Let it end with an Option, a list or a case");
    has(&problems("type A { b: B }\ntype B { a: A }"), "3: an A would hold another A without end. Let it end with an Option, a list or a case");
    has(&problems("type A = More(next: A)"), "3: an A would hold another A without end. Let it end with an Option, a list or a case");
    holds("type A { next: Option<A>, kids: List<A> }\ntype Sum = Number(value: Int) | Both(left: Sum, right: Sum)\nrecursive fn worth(sum: Sum) -> Int\n  ends \"At a number.\"\n{\n  match sum {\n    Number(value) => value\n    Both(left, right) => worth(left) + worth(right)\n  }\n}", &["worth(Both(left: Number(1), right: Both(left: Number(2), right: Number(3)))) == 6", "A(next: None, kids: []) != A(next: Some(A(next: None, kids: [])), kids: [])"]);
}

// @spec DATA-006
#[test]
fn a_type_can_hold_any_type() {
    holds("type Page<T> { items: List<T>, next: Option<Int> }\ntype Tree<T> = Leaf | Node(left: Tree<T>, value: T, right: Tree<T>)\nfn a() -> Page<Text> { Page(items: [\"a\"], next: Some(2)) }\nfn b(tree: Tree<Int>) -> Int { if tree is Node(value) { value } else { 0 } }", &["a().items == [\"a\"]", "b(Node(left: Leaf, value: 4, right: Leaf)) == 4", "b(Leaf) == 0"]);
}

const FULL: &str = "type Full {\n  lines: List<Int>\n  most: Int\n  rule not_empty \"It has at least one line.\" { lines.count > 0 }\n  rule fits \"It holds no more than its most.\" { lines.count <= most }\n}\n";

// @spec DATA-007
#[test]
fn a_records_rules_guard_its_making() {
    holds(
        &format!("{FULL}fn full(lines: List<Int>, most: Int) -> Full fails Full.not_empty, Full.fits {{ try Full(lines, most) }}\nfn words(lines: List<Int>) -> Text {{\n  match full(lines, most: 1) {{\n    made => \"{{made.lines.count}}\"\n    Full.not_empty as problem => problem.message\n    Full.fits => \"too many\"\n  }}\n}}"),
        &["full(lines: [1], most: 1).most == 1", "full(lines: [], most: 0) fails Full.not_empty", "full(lines: [1, 2], most: 1) fails Full.fits", "words([]) == \"It has at least one line.\"", "words([1, 2]) == \"too many\"", "words([1]) == \"1\""],
    );
    has(&problems(&format!("{FULL}fn a(lines: List<Int>) -> Full {{ Full(lines, most: 1) }}")), "9: Full(lines, most: 1) can fail with Full.not_empty, and a does not list it");
}

// @spec DATA-008
#[test]
fn rules_are_run_while_building_when_every_value_is_known() {
    holds(&format!("{FULL}const some = [1, 2]\nfn a() -> Full {{ Full(lines: some, most: 2) }}"), &["a().most == 2"]);
    has(&problems(&format!("{FULL}fn a() -> Full {{ Full(lines: [], most: 2) }}")), "9: this breaks rule not_empty of Full: It has at least one line.");
}

// @spec DATA-009
#[test]
fn copy_changes_some_fields() {
    holds(&format!("{ORDER}{FULL}fn a() -> Full fails Full.not_empty, Full.fits {{\n  const full = Full(lines: [1], most: 5)\n  try full.copy(lines: [])\n}}"), &["sample().copy(id: 2).id == 2", "sample().copy(id: 2).lines == sample().lines", "sample().copy(id: 2, note: Some(\"x\")).note == Some(\"x\")", "a() fails Full.not_empty"]);
}

// @spec DATA-010
#[test]
fn a_part_of_a_record_with_rules_is_changed_by_copy() {
    let found = problems(&format!("{FULL}fn a(full: Full) -> Full {{\n  var now = full\n  now.most = 3\n  now\n}}"));
    has(&found, "11: a Full has rules, so a part of it cannot be changed alone");
    has(&found, "  try: now = try now.copy(most: 3)");
}

// Changing data

// @spec DATA-020, DATA-021, LANG-053
#[test]
fn a_part_of_a_var_can_be_given_a_new_value() {
    holds(
        &format!("{ORDER}fn a() -> Order {{\n  var order = sample()\n  const before = order\n  order.note = Some(\"door\")\n  order.lines[0] = Line(item: \"Cup\", price: 2)\n  order.lines = order.lines.add(Line(item: \"Pot\", price: 9))\n  order.id += before.lines.count\n  order\n}}\nfn boards() -> List<List<Int>> {{\n  var board = [[1, 2], [3, 4]]\n  const old = board\n  board[1][0] = 9\n  board[0] = old[1] else []\n  board\n}}\nfn stocks() -> Map<Text, Int> {{\n  var stock = [\"a\": 1]\n  stock[\"b\"] = 2\n  stock[\"a\"] = 5\n  stock\n}}\nfn deep() -> Map<Text, List<Int>> {{\n  var all = [\"a\": [1, 2]]\n  all[\"a\"][1] = 7\n  all\n}}"),
        &["a().note == Some(\"door\")", "a().id == 2", "a().lines.map(fn(line) { line.item }) == [\"Cup\", \"Pot\"]", "boards() == [[3, 4], [9, 4]]", "stocks() == [\"a\": 5, \"b\": 2]", "stocks().keys() == [\"a\", \"b\"]", "deep() == [\"a\": [1, 7]]"],
    );
}

// @spec DATA-022
#[test]
fn writing_past_the_end_of_a_list_is_a_bug() {
    let stops = |body: &str| {
        let ran = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal) {{\n{body}\n  t.print(\"{{x.count}}\")\n}}")).lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.out.as_str()), (101, ""));
        ran.err
    };
    has(&stops("  var x = [1]\n  x[1] = 2"), "try.lid:5:3: x[1] has nothing to change, because the list has 1 item");
    has(&stops("  var x = [\"a\": [1]]\n  x[\"b\"][0] = 2"), "try.lid:5:3: x[\"b\"][0] has nothing to change, because the map has no such key");
}

// @spec DATA-023
#[test]
fn looking_something_up_may_find_nothing() {
    holds("const list = [5, 6]\nconst map = [\"a\": 1]", &["list[0] == Some(5)", "list[1] == Some(6)", "list[2] == None", "list[-1] == None", "map[\"a\"] == Some(1)", "map[\"b\"] == None"]);
}

// @spec DATA-024
#[test]
fn a_map_keeps_the_order_things_were_added() {
    holds("fn a() -> Map<Int, Int> {\n  var map: Map<Int, Int> = [:]\n  for n in 1 to 1000 { map[(n * 7919).remainder(1009)] = n }\n  map\n}\nfn right() -> Bool {\n  var n = 0\n  for _, value in a() {\n    n += 1\n    if value != n { return false }\n  }\n  true\n}", &["a().count == 1000", "right()", "a()[7919.remainder(1009)] == Some(1)", "Set([3, 1, 3]).count == 2", "Set([3, 1]).contains(1)", "not Set([3, 1]).contains(2)"]);
}

// @spec DATA-025
#[test]
fn a_key_is_something_equality_works_on() {
    has(&problems("fn a(map: Map<Float, Int>) -> Int { map.count }"), "3: a Map's key needs ==, and a Float has none");
    has(&problems("fn a(set: Set<system.Terminal>) -> Int { set.count }"), "3: a Set's item needs ==, and a system.Terminal is not data");
}

// Working for many types

const LARGEST: &str = "fn largest<T: Ordered>(items: List<T>) -> Option<T> {\n  var best = items.first() else return None\n  for item in items {\n    if item > best { best = item }\n  }\n  Some(best)\n}\n";

// @spec DATA-030, DATA-035
#[test]
fn a_function_can_work_for_many_types() {
    holds(&format!("{LARGEST}fn same<T: Equal>(a: T, b: T) -> Bool {{ a == b }}\nfn one<T>(item: T) -> List<T> {{ [item] }}\nfn empty<T>() -> List<T> {{ [] }}\nfn none() -> List<Int> {{ empty() }}"), &["largest([1, 5, 2]) == Some(5)", "largest([\"a\", \"c\", \"b\"]) == Some(\"c\")", "same(a: [1], b: [1])", "one(\"x\") == [\"x\"]", "none() == []"]);
}

// @spec DATA-031, DATA-032
#[test]
fn what_a_type_name_stands_for_is_never_written_in_a_call() {
    has(&problems("fn empty<T>() -> List<T> { [] }\nfn a() {\n  const _ = empty()\n}"), "5: nothing here says what T is in empty. Give the name a type, such as const names: List<Text> = ...");
    has(&problems("fn one<T>(item: T) -> List<T> { [item] }\ntest one<Int>(1) == [1]"), "4: a call does not write its types. Give the name that holds the result a type, such as const found: List<Text> = ...");
}

// @spec DATA-033
#[test]
fn a_type_name_needs_the_promise_its_use_asks_for() {
    has(&problems("fn a<T>(x: T, y: T) -> Bool { x == y }"), "3: == needs to know that every T can be compared");
    has(&problems("fn a<T>(x: T, y: T) -> Bool { x == y }"), "  try: <T: Equal>");
    has(&problems("fn a<T: Equal>(x: T, y: T) -> Bool { x < y }"), "  try: <T: Ordered>");
}

// @spec DATA-034
#[test]
fn a_call_must_keep_the_promises_asked() {
    has(&problems(&format!("{LARGEST}type P {{ x: Float }}\nfn a(list: List<P>) -> Option<P> {{ largest(list) }}")), "11: largest needs a type that < works on, and a P is a record");
    has(&problems("fn same<T: Equal>(a: T, b: T) -> Bool { a == b }\ntype P { x: Float }\nfn a(p: P) -> Bool { same(a: p, b: p) }"), "5: same needs a type that == works on, and a P's x is a Float");
}

// Functions that can fail, given to others

// @spec DATA-041, DATA-043
#[test]
fn a_function_passes_on_the_errors_of_the_one_it_is_given() {
    let code = "fn each<T, E>(items: List<T>, do: fn(T) fails E) fails E {\n  for item in items { try do(item) }\n}\nfn both<T, E>(item: T, do: fn(T) -> Int fails E) -> Text {\n  match do(item) {\n    n => \"{n}\"\n    E as problem => problem.message\n  }\n}\nfn read(texts: List<Text>) -> Int fails NotANumber {\n  try each(items: texts, do: fn(text) {\n    const _ = try Int(text)\n  })\n  texts.count\n}\n";
    holds(
        &format!("{code}fn sums(texts: List<Text>) -> List<Int> fails NotANumber {{ try texts.map(fn(text) {{ try Int(text) }}) }}\nfn sizes(texts: List<Text>) -> List<Int> {{ texts.map(fn(text) {{ text.characters.count }}) }}"),
        &["read([\"1\", \"2\"]) == 2", "read([\"1\", \"x\"]) fails NotANumber(\"x\")", "both(item: \"5\", do: fn(x) { try Int(x) }) == \"5\"", "both(item: \"y\", do: fn(x) { try Int(x) }) == \"\\\"y\\\" is not a number.\"", "both(item: 1, do: fn(x) { x }) == \"1\"", "sums([\"1\", \"2\"]) == [1, 2]", "sums([\"1\", \"b\"]) fails NotANumber", "sizes([\"ab\", \"c\"]) == [2, 1]"],
    );
    has(&problems(&format!("{code}fn a(texts: List<Text>) -> List<Int> {{ texts.map(fn(text) {{ try Int(text) }}) }}")), "18: texts.map(fn(text) { try Int(text) }) can fail with NotANumber, and a does not list it");
}

// @spec DATA-042
#[test]
fn a_type_name_is_a_type_or_a_list_of_errors() {
    has(&problems("fn a<E>(x: E, do: fn(E) fails E) fails E { try do(x) }"), "3: E stands for errors here, so it cannot also be a type");
}

// What is data

// @spec DATA-050, DATA-051, DATA-052
#[test]
fn a_record_of_functions_is_not_data() {
    let code = "type Store { save: fn(Int) -> Text, name: Text }\nfn store() -> Store { Store(save: fn(n) { \"saved {n}\" }, name: \"s\") }\n";
    holds(code, &["store().save(3) == \"saved 3\"", "store().name == \"s\""]);
    has(&problems(&format!("{code}fn a(x: Store) -> Bool {{ x == x }}")), "5: == cannot compare a Store, because its save is a function, which is not data");
    has(&whole_file_problems(&format!("app Try \"One.\"\n  state x: Store = store()\n{code}")), "2: a state holds only data, and a Store's save is a function");
    has(&problems(&format!("{code}error Bad(x: Store) \"Bad.\"")), "5: an error holds only data, and a Store's save is a function");
    has(&problems(&format!("{code}const x = store()")), "5: a const outside a function holds only data, and a Store's save is a function");
}

// Collections

// @spec DATA-030
#[test]
fn collections_give_new_collections() {
    holds(
        "const list = [3, 1, 2]\nconst map = [\"a\": 1, \"b\": 3]",
        &[
            "list.add(4) == [3, 1, 2, 4]",
            "list.map(fn(n) { n * 2 }) == [6, 2, 4]",
            "list.filter(fn(n) { n > 1 }) == [3, 2]",
            "list.take(2) == [3, 1]",
            "list.take(9) == list",
            "list.sorted() == [1, 2, 3]",
            "list.sorted_by(fn(n) { n }, largest_first: true) == [3, 2, 1]",
            "list.first() == Some(3)",
            "list.last() == Some(2)",
            "list.contains(1)",
            "not list.is_empty()",
            "list.replace(at: 1, by: 9) == [3, 9, 2]",
            "list.replace(at: 5, by: 9) fails NoSuchItem",
            "[\"x\", \"y\"].join(\", \") == \"x, y\"",
            "map.keys() == [\"a\", \"b\"]",
            "map.values() == [1, 3]",
            "map.entries().map(fn(entry) { \"{entry.key}{entry.value}\" }) == [\"a1\", \"b3\"]",
            "map.contains(\"a\")",
            "map.remove(\"a\") == [\"b\": 3]",
        ],
    );
    has(&problems("fn a(list: List<Int>) { list.add(1) }"), "3: list.add(1) gives a new List<Int>, and nothing keeps it");
}
