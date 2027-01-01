//! What Lidra's library does with values: docs/intent/values.

mod common;
use common::*;

// @spec VAL-001, VAL-002
#[test]
fn a_file_may_use_a_library_name_for_its_own() {
    holds(
        "type Duration {\n  text: Text\n}\nerror NotANumber \"Mine.\"\nfn least(n: Int) -> Int { n + 1 }\nfn mine(n: Int) -> Duration fails NotANumber { if least(n) == 3 { fail NotANumber }\nDuration(\"long\") }\nfn made() -> Text {\n  match mine(1) {\n    all => all.text\n    NotANumber => \"\"\n  }\n}",
        &["least(1) == 2", "made() == \"long\""],
    );
    for (code, what) in [
        ("type List {\n  a: Int\n}", "a type called List"),
        ("type Option {\n  a: Int\n}", "a type called Option"),
        ("type Bytes {\n  a: Int\n}", "a type called Bytes"),
        ("type Text {\n  a: Int\n}", "a type called Text"),
        ("error FileError \"Mine.\"", "an error called FileError"),
        ("error TooSlow \"Mine.\"", "an error called TooSlow"),
    ] {
        has(&problems(code), &format!("3: Lidra already has {what}"));
    }
}

// @spec VAL-002
#[test]
fn names_inside_a_function_may_be_library_names() {
    holds("fn a(least: Int) -> Int {\n  const most = least + 1\n  most\n}", &["a(1) == 2"]);
}

// @spec VAL-003
#[test]
fn a_function_never_changes_the_value_it_is_called_on() {
    holds(
        "fn a() -> List<Int> fails NoSuchItem {\n  const n = [3, 1, 2]\n  const all = [n.add(4), n.drop(1), n.take(1), n.reversed(), n.sorted(), n.joined([5]), try n.insert(at: 0, item: 9), try n.remove(0), try n.replace(at: 0, by: 7)]\n  if all.count == 9 { n } else { [] }\n}
fn b() -> Bytes {\n  const n = \"abc\".bytes\n  const all = [n.drop(1), n.take(1), n.joined(n)]\n  if all.count == 3 { n } else { \"\".bytes }\n}",
        &["a() == [3, 1, 2]", "b() == \"abc\".bytes"],
    );
}

// @spec VAL-004
#[test]
fn a_name_from_another_language_gets_the_one_lidra_uses() {
    for (code, wrong, right) in [
        ("[1].push(2)", "a List<Int> cannot push", "add"),
        ("[1].append(2)", "a List<Int> cannot append", "add"),
        ("[1].length", "a List<Int> has no length", "count"),
        ("[1].size()", "a List<Int> cannot size", "count"),
        ("[1].slice(1)", "a List<Int> cannot slice", "take or drop"),
        ("[1].index_of(1)", "a List<Int> cannot index_of", "place_of"),
        ("[1].some(fn(n) { n == 1 })", "a List<Int> cannot some", "any"),
        ("[1].reduce(1)", "a List<Int> cannot reduce", "a for that changes a var"),
        ("\"a\".toUpperCase()", "a Text cannot toUpperCase", "uppercase"),
        ("\"a\".strip()", "a Text cannot strip", "trimmed"),
        ("\"a\".startsWith(\"a\")", "a Text cannot startsWith", "starts_with"),
        ("1.5.abs()", "a Decimal cannot abs", "size"),
        ("1.toString()", "an Int cannot toString", "to_text"),
        ("Set([1]).union(Set([2]))", "a Set<Int> cannot union", "either"),
    ] {
        let found = problems(&format!("fn a() {{ const n = {code} }}"));
        has(&found, &format!("3: {wrong}"));
        has(&found, &format!("  try: {right}"));
    }
}

// @spec VAL-010
#[test]
fn asks_about_and_tidies_text() {
    holds(
        "",
        &[
            "\"Straße, čaj, ǆ, ω\".uppercase() == \"STRASSE, ČAJ, Ǆ, Ω\"",
            "\"ŉ ﬁ\".uppercase() == \"ʼN FI\"",
            "\"\".uppercase() == \"\"",
            "\"lidra\".starts_with(\"lid\")",
            "not \"lidra\".starts_with(\"id\")",
            "\"lidra\".starts_with(\"\")",
            "\"lidra\".ends_with(\"ra\")",
            "not \"lidra\".ends_with(\"ar\")",
            "not \"ra\".ends_with(\"lidra\")",
            "\"aéж字\".is_letter()",
            "not \"a1\".is_letter()",
            "not \"a b\".is_letter()",
            "not \"\".is_letter()",
            "\" \\t\\n\".is_space()",
            "\"\\u{a0}\\u{2003}\\u{3000}\".is_space()",
            "not \" a\".is_space()",
            "not \"\".is_space()",
            "\"2026\".is_digit()",
            "not \"2x\".is_digit()",
            "not \"\".is_digit()",
        ],
    );
}

// @spec VAL-011
#[test]
fn replaces_every_place_in_a_text() {
    holds(
        "",
        &[
            "\"a-b-c\".replace(each: \"-\", with: \", \") == \"a, b, c\"",
            "\"aaa\".replace(each: \"aa\", with: \"a\") == \"aa\"",
            "\"abc\".replace(each: \"\", with: \"x\") == \"abc\"",
            "\"abc\".replace(each: \"x\", with: \"y\") == \"abc\"",
            "\"abc\".replace(each: \"abc\", with: \"\") == \"\"",
        ],
    );
}

// @spec VAL-012
#[test]
fn gives_what_is_before_and_after_a_part() {
    holds(
        "",
        &[
            "\"key=a=b\".after(\"=\") == Some(\"a=b\")",
            "\"key=a=b\".before(\"=\") == Some(\"key\")",
            "\"key\".after(\"=\") == None",
            "\"key\".before(\"=\") == None",
            "\"key\".after(\"\") == Some(\"key\")",
            "\"key\".before(\"\") == Some(\"\")",
        ],
    );
}

// @spec VAL-013
#[test]
fn pads_a_text() {
    holds(
        "",
        &[
            "\"7\".padded(to: 3, with: \"0\") == \"007\"",
            "\"7\".padded_end(to: 3, with: \".\") == \"7..\"",
            "\"é\".padded(to: 2, with: \" \") == \" é\"",
            "\"long\".padded(to: 3, with: \"0\") == \"long\"",
            "\"a\".padded(to: 4, with: \"xy\") == \"xyxa\"",
            "\"a\".padded_end(to: 4, with: \"xy\") == \"axyx\"",
            "\"a\".padded(to: 4, with: \"\") == \"a\"",
        ],
    );
}

// @spec VAL-020
#[test]
fn rounds_down_up_and_to_the_even_digit() {
    holds(
        "",
        &[
            "2.5.round(0) == 2",
            "3.5.round(0) == 4",
            "(-2.5).round(0) == -2",
            "0.125.round(2) == 0.12",
            "(-1.5).floor() == -2",
            "1.5.floor() == 1",
            "(-0.5).floor() == -1",
            "3.floor() == 3",
            "(-1.5).ceiling() == -1",
            "1.2.ceiling() == 2",
            "0.5.ceiling() == 1",
            "\"{Float(2.5).round(0)}\" == \"2\"",
            "\"{Float(0.125).round(2)}\" == \"0.12\"",
            "\"{Float(1234.5).round(-2)}\" == \"1200\"",
            "\"{Float(-1.5).floor()}\" == \"-2\"",
            "\"{Float(1.2).ceiling()}\" == \"2\"",
        ],
    );
}

// @spec VAL-027
#[test]
fn makes_a_whole_number_of_any_other() {
    holds(
        "const floats: List<Float> = [1e300, -2.5]\nfn of(n: Decimal) -> Int fails TooBig { try n.whole() }\nfn at(n: Int) -> Int fails TooBig { try (floats[n] else 0).whole() }",
        &[
            "of(2.9) == 2",
            "of(-2.9) == -2",
            "of(0.4) == 0",
            "of(9223372036854775807.5) == 9223372036854775807",
            "of(9223372036854775808) fails TooBig",
            "at(0) fails TooBig",
            "at(1) == -2",
        ],
    );
    let found = problems("fn a(n: Decimal) -> Int { Int(n) }");
    has(&found, "3: Int needs a Text or a whole number, but got a Decimal");
    has(&found, "  try: n.whole()");
}

// @spec VAL-021
#[test]
fn gives_a_number_without_its_sign() {
    holds("fn low() -> Int { -9223372036854775807 - 1 }", &["(-5).size() == 5", "5.size() == 5", "(-1.5).size() == 1.5", "\"{Float(-1.5).size()}\" == \"1.5\""]);
    let ran = Folder::with("try.lid", format!("{TOP}fn low() -> Int {{ -9223372036854775807 - 1 }}\nfn main(t: system.Terminal) {{\n  t.print(\"{{low().size()}}\")\n}}\n")).lidra(&["run", "try.lid"]);
    assert_eq!(ran.code, 101);
    assert!(ran.err.contains("too big for an Int"), "{}", ran.err);
}

// @spec VAL-022
#[test]
fn picks_the_least_the_most_and_the_nearest_in_a_range() {
    holds(
        "",
        &[
            "least(a: 3, b: 2) == 2",
            "most(a: 3, b: 2) == 3",
            "most(a: \"a\", b: \"b\") == \"b\"",
            "least(a: 1.5, b: 2) == 1.5",
            "11.within(low: 0, high: 10) == 10",
            "(-1).within(low: 0, high: 10) == 0",
            "5.within(low: 0, high: 10) == 5",
            "1.5.within(low: 0, high: 1) == 1",
            "\"{Float(1.5).within(low: 0, high: 1)}\" == \"1\"",
        ],
    );
}

// @spec VAL-023, VAL-024
#[test]
fn writes_numbers_in_groups_and_bases() {
    holds(
        "",
        &[
            "1234.5.to_text(places: 2, grouped: true) == \"1,234.50\"",
            "(-1234567).to_text(grouped: true) == \"-1,234,567\"",
            "123.4.to_text(places: 0, grouped: true) == \"123\"",
            "123456.789.to_text(places: 3, grouped: true) == \"123,456.789\"",
            "1234.5.to_text(1) == \"1234.5\"",
            "5.to_text(places: 2) == \"5.00\"",
            "5.to_text() == \"5\"",
            "255.to_text(base: 16) == \"ff\"",
            "(-5).to_text(base: 2) == \"-101\"",
            "0.to_text(base: 2) == \"0\"",
            "35.to_text(base: 36) == \"z\"",
            "Int.read(text: \"ff\", base: 16) == 255",
            "Int.read(text: \" -FF \", base: 16) == -255",
            "Int.read(text: \"-8000000000000000\", base: 16) == -9223372036854775807 - 1",
            "Int.read(text: \"8000000000000000\", base: 16) fails NotANumber(\"8000000000000000\")",
            "Int.read(text: \"12\", base: 2) fails NotANumber(\"12\")",
            "Int.read(text: \"\", base: 2) fails NotANumber(\"\")",
            "Int.read(text: \"-\", base: 2) fails NotANumber(\"-\")",
        ],
    );
    let ran = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal) {{\n  t.print(5.to_text(base: 1))\n}}\n")).lidra(&["run", "try.lid"]);
    assert!(ran.code == 101 && ran.err.contains("a base from 2 to 36"), "{}", ran.err);
}

// @spec VAL-025
#[test]
fn works_out_curves_the_same_everywhere() {
    // Each answer is the nearest Float to the true one.
    holds(
        "fn f(n: Float) -> Text { \"{n}\" }",
        &[
            "f(Float(2).sqrt()) == \"1.4142135623730951\"",
            "f(Float(1).sin()) == \"0.8414709848078965\"",
            "f(Float(0).sin()) == \"0\"",
            "f(Float(3).sin()) == \"0.1411200080598672\"",
            "f(Float(-1000000).sin()) == \"0.34999350217129294\"",
            "f(Float(1).cos()) == \"0.5403023058681398\"",
            "f(Float(0).cos()) == \"1\"",
            "f(Float(3).cos()) == \"-0.9899924966004454\"",
            "f(Float(1).tan()) == \"1.5574077246549023\"",
            "f(Float(1).exp()) == \"2.718281828459045\"",
            "f(Float(-1).exp()) == \"0.36787944117144233\"",
            "f(Float(700).exp()) == \"1.0142320547350045e304\"",
            "f(Float(0).exp()) == \"1\"",
            "f(Float(10).log()) == \"2.302585092994046\"",
            "f(Float(0.5).log()) == \"-0.6931471805599453\"",
            "f(Float(1).log()) == \"0\"",
            "f(Float.angle(up: 1, across: 1)) == \"0.7853981633974483\"",
            "f(Float.angle(up: 1, across: 0)) == \"1.5707963267948966\"",
            "f(Float.angle(up: -1, across: -2)) == \"-2.677945044588987\"",
            "f(Float.angle(up: 0, across: -1)) == \"3.141592653589793\"",
            "f(Float.angle(up: 3, across: 4)) == \"0.6435011087932844\"",
        ],
    );
}

// @spec VAL-026
#[test]
fn gives_a_decimal_root_to_34_digits() {
    holds(
        "",
        &[
            "\"{2.0.sqrt()}\" == \"1.414213562373095048801688724209698\"",
            "0.25.sqrt() == 0.5",
            "0.0.sqrt() == 0",
            "144.sqrt() == 12",
            "\"{10.0.sqrt()}\" == \"3.162277660168379331998893544432719\"",
            "1000000.0.sqrt() == 1000",
            "0.000004.sqrt() == 0.002",
            "\"{0.1.sqrt()}\" == \"0.3162277660168379331998893544432719\"",
        ],
    );
    let ran = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal) {{\n  t.print(\"{{(-1).sqrt()}}\")\n}}\n")).lidra(&["run", "try.lid"]);
    assert!(ran.code == 101 && ran.err.contains("has no root, because it is below zero"), "{}", ran.err);
}

// @spec VAL-030
#[test]
fn gives_changed_lists() {
    holds(
        "const n = [1, 2, 3]",
        &[
            "n.take(2) == [1, 2]",
            "n.take(9) == n",
            "n.drop(2) == [3]",
            "n.drop(0) == n",
            "n.drop(9).is_empty()",
            "n.drop(-1) == n",
            "n.reversed() == [3, 2, 1]",
            "n.joined([4, 5]) == [1, 2, 3, 4, 5]",
            "n.take(0).joined(n) == n",
            "n.insert(at: 0, item: 9) == [9, 1, 2, 3]",
            "n.insert(at: 3, item: 9) == [1, 2, 3, 9]",
            "n.insert(at: 4, item: 9) fails NoSuchItem(4)",
            "n.insert(at: -1, item: 9) fails NoSuchItem(-1)",
            "n.remove(1) == [1, 3]",
            "n.remove(3) fails NoSuchItem(3)",
            "n.replace(at: 2, by: 9) == [1, 2, 9]",
            "n.replace(at: 3, by: 9) fails NoSuchItem(3)",
            "[\"a\", \"b\"].joined([\"c\"]).reversed().drop(1) == [\"b\", \"a\"]",
        ],
    );
}

// @spec VAL-031, VAL-032
#[test]
fn looks_for_items() {
    holds(
        "error Bad \"Bad.\"
fn odd(n: Int) -> Bool fails Bad { if n == 9 { fail Bad }\n(n.remainder(2)) == 1 }
fn any_odd(n: List<Int>) -> Bool fails Bad { try n.any(odd) }
fn all_odd(n: List<Int>) -> Bool fails Bad { try n.all(odd) }",
        &[
            "[1, 2, 4].find(fn(n) { n > 1 }) == Some(2)",
            "[1].find(fn(n) { n > 1 }) == None",
            "[\"a\", \"b\", \"b\"].place_of(\"b\") == Some(1)",
            "[\"a\"].place_of(\"b\") == None",
            "any_odd([1, 9])",
            "not all_odd([2, 9])",
            "not [1].any(fn(n) { n == 2 })",
            "[1].all(fn(n) { n == 1 })",
            "all_odd([])",
            "not any_odd([])",
        ],
    );
}

// @spec VAL-033
#[test]
fn adds_up_a_list_and_finds_its_largest() {
    holds(
        "const none: List<Decimal> = []\nconst small: List<UInt8> = [200, 100]\nconst floats: List<Float> = [1.5, 2.5]\nfn high() -> Float { floats.largest() else 0 }",
        &[
            "[1, 2, 3].sum() == 6",
            "[0.1, 0.2].sum() == 0.3",
            "none.sum() == 0",
            "small.sum() == 300",
            "\"{floats.sum()}\" == \"4\"",
            "[2, 3, 1].largest() == Some(3)",
            "[2, 1, 3].smallest() == Some(1)",
            "none.largest() == None",
            "[\"b\", \"a\"].smallest() == Some(\"a\")",
            "high() > 2",
        ],
    );
    has(&problems("fn a() { const n = [\"a\"].sum() }"), "3: a List<Text> cannot sum");
    let ran = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal) {{\n  const n = [9223372036854775807, 1]\n  t.print(\"{{n.sum()}}\")\n}}\n")).lidra(&["run", "try.lid"]);
    assert!(ran.code == 101 && ran.err.contains("too big for an Int") && ran.err.contains("try.lid:5"), "{}", ran.err);
}

// @spec VAL-034, VAL-035, VAL-036
#[test]
fn groups_cuts_and_pairs_lists() {
    holds(
        "const words = [\"bee\", \"ant\", \"bat\", \"axe\", \"bee\"]
const by = words.grouped_by(fn(word) { word.characters[0] else \"\" })",
        &[
            "by.keys() == [\"b\", \"a\"]",
            "by.values() == [[\"bee\", \"bat\", \"bee\"], [\"ant\", \"axe\"]]",
            "words.without_repeats() == [\"bee\", \"ant\", \"bat\", \"axe\"]",
            "[1, 2, 3].pieces(of: 2) == [[1, 2], [3]]",
            "[1, 2].pieces(of: 2) == [[1, 2]]",
            "[1, 2].take(0).pieces(of: 2).is_empty()",
            "[[1], [], [2, 3]].flat() == [1, 2, 3]",
            "[1, 2].paired(with: [\"a\", \"b\"]) == [Pair(left: 1, right: \"a\"), Pair(left: 2, right: \"b\")]",
        ],
    );
    for (code, why) in [("[1].pieces(of: 0)", "Pieces hold at least 1 item."), ("[1].paired(with: [1, 2])", "Lists that are paired have as many items as each other.")] {
        let ran = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal) {{\n  t.print(\"{{{code}.count}}\")\n}}\n")).lidra(&["run", "try.lid"]);
        assert!(ran.code == 101 && ran.err.contains(why), "{}", ran.err);
    }
}

// @spec VAL-037
#[test]
fn sorting_keeps_the_order_of_equal_items() {
    holds(
        "const words = [\"bb\", \"a\", \"cc\", \"d\", \"aa\"]",
        &[
            "words.sorted_by(fn(word) { word.characters.count }) == [\"a\", \"d\", \"bb\", \"cc\", \"aa\"]",
            "words.sorted_by(fn(word) { word.characters.count }, largest_first: true) == [\"bb\", \"cc\", \"aa\", \"a\", \"d\"]",
            "words.sorted() == [\"a\", \"aa\", \"bb\", \"cc\", \"d\"]",
        ],
    );
}

/// Orders that share a customer, a total, or both.
const ORDERS: &str = "\
type Order {
  customer: Text
  total: Decimal
  number: Int
}
const orders = [Order(customer: \"Bo\", total: 2, number: 1), Order(customer: \"Al\", total: 1, number: 2), Order(customer: \"Bo\", total: 5, number: 3), Order(customer: \"Al\", total: 1, number: 4), Order(customer: \"Al\", total: 3, number: 5)]
fn numbers(of: List<Order>) -> List<Int> { of.map(fn(order) { order.number }) }
";

// @spec VAL-039, VAL-045, VAL-046
#[test]
fn a_list_is_sorted_by_several_things() {
    holds(
        &format!("{ORDERS}fn a() -> List<Order> {{\n  orders.sorted_by_each([\n    rising(fn(order) {{ order.customer }}),\n    falling(fn(order) {{ order.total }}),\n  ])\n}}\nfn b() -> List<Order> {{\n  const by_total = falling(fn(order: Order) {{ order.total }})\n  orders.sorted_by_each([by_total, rising(fn(order) {{ order.customer }})])\n}}\nfn c(by: List<Rank<Order>>) -> List<Int> {{ numbers(orders.sorted_by_each(by)) }}\nfn total(order: Order) -> Decimal {{ order.total }}"),
        &["numbers(a()) == [5, 2, 4, 3, 1]", "numbers(b()) == [3, 5, 1, 2, 4]", "c([]) == [1, 2, 3, 4, 5]", "c([rising(total)]) == [2, 4, 1, 5, 3]", "c([falling(total)]) == [3, 5, 1, 2, 4]", "numbers(orders.take(0).sorted_by_each([rising(total)])).is_empty()"],
    );
    has(&problems(&format!("{ORDERS}fn a() -> List<Order> {{ orders.sorted_by_each([rising(fn(order) {{ order.price }})]) }}")), "10: an Order has no field called price");
    has(&problems(&format!("{ORDERS}fn a() -> List<Order> {{ orders.sorted_by_each([rising(fn(order) {{ order }})]) }}")), "10: rising needs a type that < works on, and an Order is a record");
}

// @spec VAL-044
#[test]
fn a_sort_may_give_up_the_order_of_equal_items() {
    let many = "fn kind(of: Int, kinds: Int) -> Int {\n  match of.remainder(kinds) {\n    left => left\n    DivideByZero => 0\n  }\n}\nfn many(count: Int, kinds: Int) -> List<Order> {\n  var made: List<Order> = []\n  var next = 7\n  for number in 0 until count {\n    next = (next * 1103 + 12345).remainder(65536)\n    const kind_here = kind(of: next, kinds)\n    made = made.add(Order(customer: \"{kind_here}\", total: Decimal(kind_here), number))\n  }\n  made\n}\nfn totals(of: List<Order>) -> List<Decimal> { of.map(fn(order) { order.total }) }\nfn quick(items: List<Order>, largest_first: Bool = false) -> List<Order> { items.sorted_by(fn(order) { order.total }, largest_first, stable: false) }\nfn both(items: List<Order>, stable: Bool) -> List<Order> {\n  items.sorted_by_each([falling(fn(order) { order.total }), rising(fn(order) { order.number })], stable)\n}\nfn right(items: List<Order>) -> Bool {\n  const kept = items.sorted_by(fn(order) { order.total })\n  totals(quick(items)) == totals(kept) and totals(quick(items, largest_first: true)) == totals(kept).reversed() and quick(items) == quick(items) and numbers(quick(items)).sorted() == numbers(items).sorted()\n}";
    holds(
        &format!("{ORDERS}{many}"),
        &["right(many(count: 5000, kinds: 7))", "right(many(count: 5000, kinds: 60000))", "right(many(count: 3000, kinds: 1))", "right(quick(many(count: 3000, kinds: 60000)))", "right([])", "right(many(count: 17, kinds: 3))", "both(items: many(count: 500, kinds: 5), stable: false) == both(items: many(count: 500, kinds: 5), stable: true)"],
    );
}

// @spec VAL-038
#[test]
fn joins_maps_and_sets() {
    holds(
        "const one = [\"x\": 1, \"y\": 2]\nconst two = [\"y\": 3, \"z\": 4]\nconst some = Set([1, 2, 3])\nconst other = Set([2, 3, 4])",
        &[
            "one.joined(two) == [\"x\": 1, \"y\": 3, \"z\": 4]",
            "some.both(other) == Set([2, 3])",
            "some.either(other) == Set([1, 2, 3, 4])",
            "some.without(other) == Set([1])",
            "some.remove(1) == Set([2, 3])",
        ],
    );
}

// @spec VAL-040, VAL-041
#[test]
fn works_with_bytes() {
    holds(
        "const b = \"né\".bytes",
        &[
            "b.count == 3",
            "b[0] == Some(110)",
            "b[1] == Some(195)",
            "b[3] == None",
            "b[-1] == None",
            "b.take(1).to_text() == \"n\"",
            "b.drop(1).to_text() == \"é\"",
            "b.drop(2).to_text() fails NotText",
            "b.take(9).joined(\"!\".bytes).to_text() == \"né!\"",
            "b.drop(9).to_text() == \"\"",
        ],
    );
}

// @spec VAL-047, VAL-048, VAL-049
#[test]
fn numbers_become_bytes_and_come_back() {
    holds(
        "fn big(n: Int, size: Int) -> Text { Bytes.from_number(number: n, size, order: Big).to_hex() }
fn little(n: Int, size: Int) -> Text { Bytes.from_number(number: n, size, order: Little).to_hex() }
const b = Bytes.from_list([1, 244, 255, 254])
const full = Bytes.from_list([255, 255, 255, 255, 255, 255, 255, 254])",
        &[
            "b.to_hex() == \"01f4fffe\"",
            "Bytes.from_list([]).count == 0",
            "big(n: 500, size: 2) == \"01f4\"",
            "little(n: 500, size: 4) == \"f4010000\"",
            "big(n: -2, size: 2) == \"fffe\"",
            "big(n: 255, size: 1) == \"ff\"",
            "big(n: -128, size: 1) == \"80\"",
            "little(n: -2, size: 8) == \"feffffffffffffff\"",
            "b.number(at: 0, size: 2, order: Big) == Some(500)",
            "b.number(at: 0, size: 2, order: Little) == Some(62465)",
            "b.number(at: 2, size: 2, order: Big) == Some(65534)",
            "b.number(at: 2, size: 2, order: Big, signed: true) == Some(-2)",
            "b.number(at: 3, size: 2, order: Big) == None",
            "b.number(at: -1, size: 2, order: Big) == None",
            "full.number(at: 0, size: 8, order: Big) == None",
            "full.number(at: 0, size: 8, order: Big, signed: true) == Some(-2)",
        ],
    );
    test_fails("test Bytes.from_list([256]).count == 1", "is given 256, and a byte is a number from 0 to 255");
    test_fails("test Bytes.from_number(number: 256, size: 1, order: Big).count == 1", "is given 256, which does not fit in 1 byte");
    test_fails("test Bytes.from_number(number: -129, size: 1, order: Big).count == 1", "is given -129, which does not fit in 1 byte");
    test_fails("test Bytes.from_number(number: 1, size: 9, order: Big).count == 9", "is given size 9, and a number takes 1 to 8 bytes");
}

/// Runs a test that a mistake stops, which says this.
fn test_fails(code: &str, says: &str) {
    let ran = Folder::with("try.lid", format!("{TOP}{code}\n")).lidra(&["test", "try.lid"]);
    let said = ran.err + &ran.out;
    assert!(ran.code == 1 && said.contains(says), "{said}");
}

// @spec VAL-042
#[test]
fn writes_bytes_as_text_and_back() {
    holds(
        "fn back(text: Text) -> Text fails NotBytes, NotText { try Bytes.from_base64(text).to_text() }\nfn hex(text: Text) -> Text fails NotBytes, NotText { try Bytes.from_hex(text).to_text() }",
        &[
            "\"Lidra\".bytes.to_base64() == \"TGlkcmE=\"",
            "\"\".bytes.to_base64() == \"\"",
            "\"ab\".bytes.to_base64() == \"YWI=\"",
            "\"abc\".bytes.to_base64() == \"YWJj\"",
            "\"a\".bytes.to_base64() == \"YQ==\"",
            "back(\"TGlkcmE=\") == \"Lidra\"",
            "back(\"YQ==\") == \"a\"",
            "back(\"\") == \"\"",
            "back(\"YQ\") fails NotBytes",
            "back(\"YR==\") fails NotBytes",
            "back(\"Y Q=\") fails NotBytes",
            "back(\"=YQ=\") fails NotBytes",
            "\"hé\".bytes.to_hex() == \"68c3a9\"",
            "hex(\"68c3A9\") == \"hé\"",
            "hex(\"6\") fails NotBytes",
            "hex(\"6g\") fails NotBytes",
        ],
    );
}

// @spec VAL-043
#[test]
fn seals_bytes() {
    // From FIPS 180-4's examples and RFC 4231.
    holds(
        "fn many(n: Int) -> Text { \"\".padded(to: n, with: \"a\") }",
        &[
            "\"abc\".bytes.sha256().to_hex() == \"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\"",
            "\"\".bytes.sha256().to_hex() == \"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\"",
            "\"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq\".bytes.sha256().to_hex() == \"248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1\"",
            "many(1000).bytes.sha256().to_hex() == \"41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3\"",
            "\"what do ya want for nothing?\".bytes.sealed_with(key: \"Jefe\".bytes).to_hex() == \"5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843\"",
            "\"a\".bytes.sealed_with(key: many(131).bytes).to_hex() == \"d489e2e8340e37376326917ccb831ade3f505b74359dde106b94c32729339848\"",
        ],
    );
}
