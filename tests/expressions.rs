//! Values, operators, calls and functions as values: docs/intent/expressions.

mod common;
use common::*;

// Values written in code

// @spec EXPR-001, TYPE-001, TYPE-002
#[test]
fn reads_every_way_of_writing_a_number() {
    holds("", &["1_000_000 == 1000000", "0xFF == 255", "0b1010 == 10", "0xff_ff == 65535", "1.5e3 == 1500", "1.5e-3 == 0.0015", "2e2 == 200.0", "0.1 + 0.2 == 0.3"]);
    has(&problems("test 1__0 == 10"), "3: _ in a number stands between two digits");
    has(&problems("test 0xG == 1"), "3: 0x is followed by hexadecimal digits");
    has(&problems("test 9223372036854775808 == 1"), "3: 9223372036854775808 is too big for an Int");
}

// @spec EXPR-002
#[test]
fn reads_the_rarer_escapes() {
    assert_eq!(printed("fn main(t: system.Terminal) { t.print(\"a\\tb\\rc\\u{e9}\\u{1F600}\") }"), "a\tb\rcé😀\n");
    has(&problems("test \"\\u{110000}\" == \"\""), "3: there is no Unicode character with the number 110000");
}

// @spec EXPR-003
#[test]
fn a_text_on_several_lines_drops_the_spaces_its_lines_share() {
    assert_eq!(
        printed("fn main(t: system.Terminal) {\n  const name = \"Ann\"\n  t.print(\"\"\"\n    Dear {name},\n\n      \"Hi\"\n    Bye\n    \"\"\")\n}"),
        "Dear Ann,\n\n  \"Hi\"\nBye\n"
    );
    has(&problems("test \"\"\"a\"\"\" == \"a\""), "3: a text between \"\"\" marks starts on the line after them");
}

// @spec EXPR-004, LANG-031
#[test]
fn braces_hold_only_a_simple_value() {
    has(&problems("fn a(n: Int) -> Text fails DivideByZero { \"{1 / n}\" }"), "3: 1 / n can fail with DivideByZero, and braces cannot. Work it out on a line before");
    has(&problems("fn a(b: Bool) -> Text { \"{b}\" }"), "3: only a Text or a number can go in braces, and b is a Bool");
}

// @spec EXPR-005
#[test]
fn an_empty_value_needs_a_type() {
    passes("fn a() -> List<Int> { [] }\nfn b() -> Int {\n  const none: Option<Int> = None\n  none else 4\n}\ntest a() == []\ntest b() == 4");
    has(&problems("fn a() {\n  const _ = []\n}"), "4: nothing here says what this list holds. Give the name a type, such as const names: List<Text> = []");
    has(&problems("fn a() {\n  const _ = None\n}"), "4: nothing here says what None is an Option of. Give the name a type, such as const found: Option<Text> = None");
}

// @spec EXPR-006
#[test]
fn a_range_includes_its_end_only_with_to() {
    holds(
        "fn all(from: Int, end: Int) -> List<Int> {\n  var found: List<Int> = []\n  for n in from to end { found = found.add(n) }\n  found\n}\nfn most(from: Int, end: Int) -> List<Int> {\n  var found: List<Int> = []\n  for n in from until end { found = found.add(n) }\n  found\n}",
        &["all(from: 1, end: 3) == [1, 2, 3]", "most(from: 1, end: 3) == [1, 2]", "all(from: 3, end: 1) == []", "most(from: 3, end: 3) == []", "all(from: 9223372036854775806, end: 9223372036854775807).count == 2"],
    );
}

// Operators

// @spec EXPR-010, EXPR-011
#[test]
fn groups_operators_in_the_usual_order() {
    holds(
        "fn yes() -> Bool { true }\nconst list = [5, 6]",
        &["2 + 3 * 4 == 14", "10 - 4 - 3 == 3", "16 / 4 / 2 == 2", "-2 * 3 == -6", "not 1 == 2", "not yes() == false", "1 + 1 < 3 and 2 < 3", "(list[9] else 1 + 1) == 2", "(list[9] else 1) + 1 == 2"],
    );
}

// @spec EXPR-012
#[test]
fn comparisons_do_not_chain() {
    has(&problems("fn a(n: Int) -> Bool { 0 < n < 10 }"), "3: comparisons do not chain");
    has(&problems("fn a(n: Int) -> Bool { 0 < n < 10 }"), "  try: 0 < n and n < 10");
    has(&problems("fn a() { for _ in 1 to 2 to 3 { } }"), "3: a range has one start and one end");
}

// @spec EXPR-013
#[test]
fn and_does_not_mix_with_or() {
    has(&problems("fn a(b: Bool) -> Bool { b and b or b }"), "3: and and or do not mix. Put parentheses around one of them");
    holds("", &["(true and false) or true", "true or true or false"]);
}

// @spec EXPR-014
#[test]
fn and_and_or_stop_when_the_answer_is_known() {
    let say = "fn say(t: system.Terminal, what: Text, give: Bool) -> Bool {\n  t.print(what)\n  give\n}\n";
    let ask = "fn main(t: system.Terminal) {\n  const a = say(t, what: \"a\", give: false) and say(t, what: \"b\", give: true)\n  const b = say(t, what: \"c\", give: true) or say(t, what: \"d\", give: true)\n  if a or b { t.print(\"end\") }\n}";
    assert_eq!(printed(&format!("{say}{ask}")), "a\nc\nend\n");
}

// @spec EXPR-015
#[test]
fn a_condition_is_a_bool() {
    has(&problems("fn a(x: Text) -> Text { if x { \"\" } else { \"\" } }"), "3: if needs a Bool, but got a Text");
    has(&problems("fn a(n: Int) { while n { } }"), "3: while needs a Bool, but got an Int");
    has(&problems("fn a(n: Int) -> Bool { not n }"), "3: not needs a Bool, but got an Int");
    has(&problems("fn a(n: Int) -> Bool { true and n }"), "3: and needs a Bool, but got an Int");
}

// @spec EXPR-016
#[test]
fn sums_take_numbers() {
    has(&problems("fn a(x: Text) -> Text { x + \"b\" }"), "3: + adds numbers, but got a Text. To join texts, put them in braces");
    has(&problems("fn a(x: Text) -> Text { x + \"b\" }"), "  try: \"{x}b\"");
    has(&problems("fn a(x: Bool) -> Int { x * 2 }"), "3: * needs numbers, but got a Bool");
}

// @spec EXPR-017
#[test]
fn names_lidras_form_of_other_languages_signs() {
    for (code, message) in [
        ("b && b", "Lidra writes && as and"),
        ("b || b", "Lidra writes || as or"),
        ("!b", "Lidra writes ! as not"),
        ("n % 2", "Lidra writes a % b as a.remainder(b)"),
        ("n ** 2", "Lidra writes a ** b as a.power(b)"),
        ("n++", "Lidra writes n++ as n += 1"),
        ("n--", "Lidra writes n-- as n -= 1"),
        ("b ? n : n", "Lidra writes a ? b : c as if a { b } else { c }"),
        ("n ?? 1", "Lidra writes a ?? b as a else b"),
        ("n & 1", "Lidra writes a & b as a.bit_and(b)"),
        ("n ^ 1", "Lidra writes a ^ b as a.bit_xor(b)"),
        ("~n", "Lidra writes ~a as a.bit_not()"),
        ("n << 1", "Lidra writes a << b as a.shift_left(b)"),
        ("n >> 1", "Lidra writes a >> b as a.shift_right(b)"),
    ] {
        has(&problems(&format!("fn a(n: Int, b: Bool) {{\n  const _ = {code}\n}}")), &format!("4: {message}"));
    }
}

// @spec EXPR-018, ERR-020
#[test]
fn whole_number_words_cut_toward_zero() {
    holds("", &["7.quotient(2) == 3", "(-7).quotient(2) == -3", "7.remainder(2) == 1", "(-7).remainder(3) == -1", "7.remainder(-3) == 1", "2.power(10) == 1024", "6.bit_and(3) == 2", "6.bit_or(3) == 7", "6.bit_xor(3) == 5", "0.bit_not() == -1", "1.shift_left(4) == 16", "16.shift_right(2) == 4", "7.5.quotient(2) == 3", "7.5.remainder(2) == 1.5"]);
    for (old, new) in [("div", "quotient"), ("rem", "remainder"), ("mod", "remainder")] {
        has(&problems(&format!("fn a() -> Int {{ 7.{old}(2) }}")), &format!("  try: {new}"));
    }
    has(&problems("fn a(n: Int) -> Int { 7.quotient(n) }"), "3: 7.quotient(n) can fail with DivideByZero, and a does not list it");
}

// Words that take a whole expression

// @spec EXPR-020
#[test]
fn words_that_take_an_expression_stand_at_its_start() {
    for word in ["try b()", "if true { 1 } else { 2 }", "match 1 { _ => 1 }", "bug \"x\"", "fail Bad"] {
        let first = word.split(' ').next().unwrap();
        has(&problems(&format!("fn a() -> Int {{ 1 + {word} }}")), &format!("3: {first} goes at the start of a value, or in parentheses"));
    }
    holds("", &["1 + (if true { 1 } else { 2 }) == 2"]);
}

// @spec EXPR-021
#[test]
fn a_try_covers_something_that_can_fail() {
    has(&problems("fn a() -> Int { try 1 + 1 }"), "3: nothing after this try can fail");
    has(&problems("fn b(x: Text) -> Int fails NotANumber { try Int(x) + (try Int(x)) }"), "3: the try before this one already covers it");
    passes("fn b(x: Text) -> Int fails NotANumber {\n  try Int(if x == \"\" { try c(x) } else { x })\n}\nfn c(x: Text) -> Text fails NotANumber { fail NotANumber(x) }\ntest b(\"4\") == 4\ntest b(\"\") fails NotANumber");
}

// When there is nothing

// @spec EXPR-030, EXPR-031, EXPR-033
#[test]
fn else_gives_what_to_use_for_none() {
    let code = "fn first(a: Option<Int>, b: Option<Int>) -> Int { a else b else 0 }\nfn say(t: system.Terminal) -> Int {\n  t.print(\"asked\")\n  7\n}\n";
    holds(code, &["first(a: Some(1), b: Some(2)) == 1", "first(a: None, b: Some(2)) == 2", "first(a: None, b: None) == 0"]);
    let main = "fn main(t: system.Terminal) {\n  const one = [1][0] else say(t)\n  const two = [1][5] else say(t)\n  t.print(\"{one} {two}\")\n}";
    assert_eq!(printed(&format!("{code}{main}")), "asked\n1 7\n");
}

// @spec EXPR-031
#[test]
fn else_can_leave() {
    let code = "error Gone\n  \"It is gone.\"\nfn a(list: List<Int>) -> Int fails Gone { list[0] else fail Gone }\nfn b(list: List<Int>) -> Int {\n  const first = list[0] else return -1\n  first * 2\n}\nfn c(lists: List<List<Int>>) -> Int {\n  var sum = 0\n  for list in lists {\n    const first = list[0] else continue\n    const second = list[1] else break\n    sum += first * second\n  }\n  sum\n}";
    holds(&code.replace("\n  \"It", " \"It"), &["a([3]) == 3", "a([]) fails Gone", "b([3]) == 6", "b([]) == -1", "c([[2, 3], [], [4, 5], [1], [9, 9]]) == 26"]);
}

// @spec EXPR-032
#[test]
fn else_needs_an_option_and_a_value_that_fits() {
    has(&problems("fn a(n: Int) -> Int { n else 1 }"), "3: else gives what to use for None, but n is an Int, which is always there");
    has(&problems("fn a(n: Option<Int>) -> Int { n else \"x\" }"), "3: this else gives a Text, but the Option holds an Int");
    has(&problems("fn b() -> Option<Int> fails NotANumber { fail NotANumber(\"\") }\nfn a() -> Int { b() else 1 }"), "4: b() can fail with NotANumber, and a does not list it");
}

// @spec EXPR-034
#[test]
fn the_else_of_an_if_takes_a_block() {
    has(&problems("fn a() -> Int { if true { 1 } else 2 }"), "3: expected { or if, but found 2");
}

// Fitting a pattern

// @spec EXPR-040, EXPR-041
#[test]
fn is_asks_whether_a_value_fits() {
    let code = "type Payment = Cash | Card(last4: Text)\nfn a(payment: Payment) -> Text {\n  if payment is Card(last4) and last4 != \"0000\" { last4 } else { \"no\" }\n}\nfn left(list: List<Int>) -> Int {\n  var rest = list\n  var sum = 0\n  while rest is [first, ..others] and first > 0 {\n    sum += first\n    rest = others\n  }\n  sum\n}";
    holds(code, &["a(Card(\"1234\")) == \"1234\"", "a(Card(\"0000\")) == \"no\"", "a(Cash) == \"no\"", "Cash is Cash", "not Cash is Card(_)", "3 is 1 to 5", "\"add x\" is \"add {_}\"", "left([1, 2, 0, 5]) == 3"]);
}

// @spec EXPR-042
#[test]
fn a_name_made_by_is_needs_somewhere_to_be_used() {
    let of = |code: &str| problems(&format!("fn a(x: Option<Int>) -> Bool {{\n  {code}\n}}"));
    let expected = "4: x is Some(n) may not fit, so n could not be used here. Use it in the condition of an if or while, joined by and";
    has(&of("x is Some(n)"), expected);
    has(&of("if not x is Some(n) { true } else { false }"), expected);
    has(&of("if x is Some(n) or true { true } else { false }"), expected);
}

// Comparing

// @spec EXPR-050
#[test]
fn equality_goes_all_the_way_down() {
    let code = "type Size = Small | Large\ntype Cup { size: Size, names: List<Text> }\ntype Name: Text \"A name.\"\nfn cup(names: List<Text>) -> Cup { Cup(size: Small, names) }";
    holds(
        code,
        &[
            "cup([\"a\", \"b\"]) == cup([\"a\", \"b\"])",
            "cup([\"a\", \"b\"]) != cup([\"a\", \"c\"])",
            "cup([\"a\"]) != cup([\"a\", \"c\"])",
            "Some(Small) != Some(Large)",
            "Some(1) != None",
            "[\"a\": [1]] == [\"a\": [1]]",
            "[\"a\": 1, \"b\": 2] == [\"b\": 2, \"a\": 1]",
            "[\"a\": 1] != [\"a\": 2]",
            "Name(\"x\") == Name(\"x\")",
            "Name(\"x\") != Name(\"y\")",
            "true != false",
            "1.0 == 1.00",
        ],
    );
}

// @spec EXPR-051
#[test]
fn equality_needs_data_without_floats() {
    has(&problems("fn a(x: Float) -> Bool { x == x }"), "3: == cannot compare a Float, because two sums that should be equal rarely are. Use near");
    has(&problems("fn a(x: Float) -> Bool { x == x }"), "  try: a.near(other: b, within: 0.001)");
    has(&problems("type P { x: Float }\nfn a(p: P) -> Bool { p == p }"), "4: == cannot compare a P, because its x is a Float");
    has(&problems("fn a(t: system.Terminal) -> Bool { t == t }"), "3: == cannot compare a system.Terminal, because it is not data");
    has(&problems("fn a(x: Int) -> Bool { x == \"\" }"), "3: == compares two of the same type, but this one compares an Int with a Text");
    holds("", &["Float(0.1).near(other: 0.1, within: 0.001)", "not Float(0.1).near(other: 0.2, within: 0.001)"]);
}

// @spec EXPR-052, EXPR-053
#[test]
fn puts_numbers_and_texts_in_order() {
    holds("type Rank: Int \"A rank.\"", &["1 < 2", "2 <= 2", "3 > 2.5", "2 >= 2", "\"a\" < \"b\"", "\"a\" < \"aa\"", "\"Z\" < \"a\"", "\"é\" > \"z\"", "\"\u{ffff}\" < \"\u{10000}\"", "not \"a\" < \"a\"", "Rank(1) < Rank(2)", "Float(1) < 2"]);
    has(&problems("fn a(b: Bool) -> Bool { b < b }"), "3: < puts numbers or texts in order, but got a Bool");
    has(&problems("fn a(b: List<Int>) -> Bool { b < b }"), "3: < puts numbers or texts in order, but got a List<Int>");
}

// Changing a name's value

// @spec EXPR-060, LANG-050
#[test]
fn only_a_var_changes() {
    has(&problems("fn a() -> Int {\n  const n = 1\n  n = 2\n  n\n}"), "5: n is a const, so it never changes");
    has(&problems("fn a(n: Int) -> Int {\n  n += 2\n  n\n}"), "4: n is a parameter, so it never changes");
    has(&problems("type P { x: Int }\nfn a(p: P) -> P {\n  p.x = 2\n  p\n}"), "5: p is a parameter, so it never changes");
    has(&problems("fn a() { b() = 2 }\nfn b() -> Int { 1 }"), "3: = gives a new value to a var, a state or a part of one");
    has(&problems("const n = 1\nfn a() { n = 2 }"), "4: n is a const, so it never changes");
}

// @spec EXPR-061
#[test]
fn a_change_is_a_line_of_its_own() {
    has(&problems("fn a() -> Int {\n  var n = 1\n  const b = (n = 2)\n  b\n}"), "5: = changes a value on a line of its own. To compare, use ==");
    has(&problems("fn a() -> Int {\n  var n = 1\n  if n = 2 { 1 } else { n }\n}"), "5: = changes a value on a line of its own. To compare, use ==");
}

// @spec EXPR-062
#[test]
fn dividing_in_place_needs_a_divisor_that_is_not_zero() {
    holds("fn half(n: Decimal) -> Decimal {\n  var x = n\n  x /= 2\n  x\n}", &["half(3) == 1.5"]);
    has(&problems("fn a(n: Decimal) -> Decimal {\n  var x = 1.0\n  x /= n\n  x\n}"), "5: n may be 0 here, and /= cannot fail");
    has(&problems("fn a(n: Decimal) -> Decimal {\n  var x = 1.0\n  x /= n\n  x\n}"), "  try: x = try x / n");
}

// @spec EXPR-060
#[test]
fn every_way_of_changing_a_var_works() {
    holds("fn a() -> Decimal {\n  var x = 10.0\n  x += 2\n  x -= 4\n  x *= 3\n  x /= 4\n  x = x + 1\n  x\n}", &["a() == 7"]);
}

// Calls

const SIZE: &str = "fn resize(photo: Text, width: Int, height: Int = 100) -> Text { \"{photo} {width}x{height}\" }\n";

// @spec EXPR-070, EXPR-075
#[test]
fn a_call_names_its_values() {
    holds(
        &format!("{SIZE}type Line {{ item: Text, price: Decimal }}\nfn a(photo: Text) -> Text {{ resize(photo, width: 2) }}"),
        &["a(\"p\") == \"p 2x100\"", "resize(photo: \"q\", width: 1, height: 3) == \"q 1x3\"", "Line(item: \"Tea\", price: 4).price == 4"],
    );
}

// @spec EXPR-071
#[test]
fn a_value_without_its_name_is_shown_with_it() {
    let found = problems(&format!("{SIZE}test resize(\"p\", 800) == \"\""));
    has(&found, "4: resize takes 2 values, so each needs its name");
    has(&found, "  try: resize(photo: \"p\", width: 800)");
    has(&problems("type Line { item: Text, price: Decimal }\ntest Line(\"Tea\", 4).price == 4"), "  try: Line(item: \"Tea\", price: 4)");
}

// @spec EXPR-072
#[test]
fn a_value_that_could_be_left_out_is_named() {
    has(&problems("fn a(x: Int, y: Int = 1) -> Int { x + y }\ntest a(1, 2) == 3"), "4: y can be left out, so it needs its name");
}

// @spec EXPR-073
#[test]
fn names_stand_in_the_order_declared() {
    let of = |call: &str| problems(&format!("{SIZE}test {call} == \"\""));
    has(&of("resize(width: 1, photo: \"p\")"), "4: photo comes before width in resize");
    has(&of("resize(photo: \"p\", widht: 1)"), "4: resize has no value called widht");
    has(&of("resize(photo: \"p\", widht: 1)"), "  try: width");
    has(&of("resize(photo: \"p\", width: 1, width: 2)"), "4: width already has a value");
    has(&of("resize(photo: \"p\")"), "4: resize needs a value for width");
}

// @spec EXPR-074
#[test]
fn a_lone_value_needs_no_name() {
    holds("fn a(x: Int, y: Int = 1) -> Int { x + y }", &["a(1) == 2", "a(x: 1) == 2", "a(1, y: 5) == 6"]);
}

// @spec EXPR-076
#[test]
fn a_value_to_use_when_none_is_given_comes_last_and_is_known() {
    has(&problems("fn a(x: Int = 1, y: Int) -> Int { x + y }"), "3: x has a value to use when none is given, so it comes after y");
    has(&problems("fn a(x: Int, y: Int = x) -> Int { x + y }"), "3: the value of y is worked out while building, so it cannot use x");
}

// @spec EXPR-078
#[test]
fn a_programs_function_is_called_by_its_name() {
    has(&problems("fn total(list: List<Int>) -> Int { list.count }\nfn a(list: List<Int>) -> Int { list.total() }"), "4: total is a function of this program, so it is called by its name");
    has(&problems("fn total(list: List<Int>) -> Int { list.count }\nfn a(list: List<Int>) -> Int { list.total() }"), "  try: total(list)");
}

// Functions as values

// @spec EXPR-080, EXPR-084
#[test]
fn a_function_is_a_value() {
    holds(
        "fn twice(n: Int) -> Int { n * 2 }\nfn apply(n: Int, do: fn(Int) -> Int) -> Int { do(n) }\nfn adder(by: Int) -> fn(Int) -> Int { fn(n) { n + by } }\nfn all(list: List<Int>, by: Int) -> List<Int> { list.map(fn(n) { n * by }).map(twice) }\nfn call(n: Int) -> Int {\n  const add = adder(n)\n  add(10)\n}",
        &["apply(n: 4, do: twice) == 8", "apply(n: 4, do: fn(n) { n - 1 }) == 3", "call(5) == 15", "all(list: [1, 2], by: 3) == [6, 12]", "apply(n: 1, do: adder(1)) == 2"],
    );
}

// @spec EXPR-081
#[test]
fn a_function_value_needs_types_for_its_parameters() {
    has(&problems("fn a() {\n  const _ = fn(n) { n }\n}"), "4: nothing here says what n is. Give it a type, such as fn(n: Int)");
    passes("fn a() -> Int {\n  const add = fn(n: Int) { n + 1 }\n  add(2)\n}\ntest a() == 3");
}

// @spec EXPR-082, DATA-040, DATA-044
#[test]
fn a_function_values_errors_come_from_its_body() {
    let with = "fn apply(text: Text, do: fn(Text) -> Int fails NotANumber) -> Int {\n  match do(text) {\n    n => n\n    NotANumber => -1\n  }\n}\n";
    holds(&format!("{with}fn read(text: Text) -> Int {{ apply(text, do: fn(x) {{ try Int(x) }}) }}"), &["read(\"3\") == 3", "read(\"x\") == -1"]);
    has(&problems("fn apply(do: fn(Text) -> Int) -> Int { do(\"\") }\ntest apply(fn(x) { try Int(x) }) == 1"), "4: apply takes a function that cannot fail, but this one can fail with NotANumber");
}

// @spec EXPR-081
#[test]
fn a_choice_inside_some_does_not_end_the_line_early() {
    let code = "fn said(word: Text) -> Text { word }\nfn a(on: Bool) -> Option<Text> { Some(said(if on { \"on\" } else { \"off\" })) }";
    holds(code, &["a(true) == Some(\"on\")", "a(false) == Some(\"off\")"]);
}

// @spec EXPR-083
#[test]
fn a_function_value_keeps_only_fixed_values() {
    let code = "fn a(by: Int) -> fn(Int) -> Int {\n  fn(n) {\n    const twice = n * 2\n    var sum = 0\n    if n > 1 { sum += by }\n    twice + sum\n  }\n}\nfn b(n: Int) -> Int {\n  const f = a(10)\n  f(n)\n}";
    holds(code, &["b(1) == 2", "b(2) == 14"]);
    has(&problems("fn a() -> fn() -> Int {\n  var n = 1\n  n += 1\n  fn() { n }\n}"), "6: n is a var, so a function value cannot use it. Give its value to a const first");
    has(&problems("fn a() -> Int {\n  const f: fn() -> Int = fn() { f() }\n  f()\n}"), "4: f cannot use itself. Make it a recursive fn with a name");
}

// @spec EXPR-085
#[test]
fn a_function_types_values_have_names() {
    has(&problems("fn a(do: fn(Int, Int) -> Int) -> Int { do(1, 2) }"), "3: a function type with 2 values names each one, such as fn(count: Int, size: Int)");
    let code = "fn a(do: fn(left: Int, right: Int) -> Int) -> Int { do(left: 5, right: 2) }";
    holds(code, &["a(fn(left, right) { left - right }) == 3", "a(fn(x, y) { x * y }) == 10"]);
    has(&problems(&code.replace("left: 5, right: 2", "5, 2")), "3: do takes 2 values, so each needs its name");
}

// Lines

// @spec EXPR-090
#[test]
fn a_statement_goes_on_inside_brackets_and_before_a_dot() {
    passes("fn a() -> Int {\n  [\n    1,\n    2,\n  ]\n    .map(fn(n) { n + 1 })\n    .count\n}\ntest a() == 2\ntype Size =\n  | Small\n  | Large\ntest Small != Large");
    has(&problems("fn a() -> Int {\n  1\n  + 2\n}"), "5: a line does not start with +. Put it at the end of the line before, inside parentheses");
}

// @spec EXPR-092
#[test]
fn a_block_opens_on_the_line_it_belongs_to() {
    has(&problems("fn a() -> Int\n{ 1 }"), "3: { goes at the end of this line");
    has(&problems("fn a() -> Int {\n  if true\n  { 1 } else { 2 }\n}"), "4: { goes at the end of this line");
    passes("error Bad \"Bad.\"\nfn a() -> Int\n  fails Bad\n{\n  fail Bad\n}\ntest a() fails Bad");
}

// @spec EXPR-094
#[test]
fn const_underscore_drops_a_value() {
    assert_eq!(printed("fn a(t: system.Terminal) -> Int {\n  t.print(\"ran\")\n  1\n}\nfn main(t: system.Terminal) {\n  const _ = a(t)\n}"), "ran\n");
}

// @spec EXPR-042
#[test]
fn a_name_from_is_comes_through_try() {
    holds("error Odd \"Odd.\"\nfn half(n: Int) -> Option<Int> fails Odd {\n  if n.bit_and(1) == 1 { fail Odd }\n  if n == 0 { None } else { Some((n * 5).bit_and(255)) }\n}\nfn a(n: Int) -> Int fails Odd {\n  if try half(n) is Some(it) { it } else { 0 }\n}", &["a(2) == 10", "a(0) == 0", "a(1) fails Odd"]);
    holds("fn word(n: Text) -> Option<List<Text>> fails NotANumber { if (try Int(n)) > 1 { Some([n, n]) } else { None } }\nfn b(from: List<Text>) -> List<Text> fails NotANumber {\n  var all: List<Text> = []\n  for n in from {\n    if try word(n) is Some(it) { all = all.add(it.join(\"-\")) }\n  }\n  all\n}", &["b([\"1\", \"2\", \"1\", \"3\"]) == [\"2-2\", \"3-3\"]", "b([\"2\", \"x\"]) fails NotANumber(\"x\")"]);
}
