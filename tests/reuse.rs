//! Types built out of parts, and functions that work on a part: docs/intent/reuse.

mod common;
use common::*;

const PARTS: &str = "\
type Dated {
  made: Int
  changed: Option<Int>
  rule in_order \"Nothing changes before it is made.\" { (changed else made) >= made }
}
type Addressed {
  street: Text
  city: Text
}
type Invoice {
  include Dated
  include Addressed
  total: Decimal
}
type Note {
  words: Text
  include Addressed
}
fn invoice() -> Invoice {
  Invoice(made: 1, changed: None, street: \"High St\", city: \"York\", total: 12.50)
}
";

fn parts(code: &str, conditions: &[&str]) {
    holds(&format!("{PARTS}{code}"), conditions);
}

fn wrong(code: &str) -> String {
    let start = 2 + PARTS.lines().count();
    let found = problems(&format!("{PARTS}{code}"));
    let lines = found.lines().map(|line| match line.split_once(": ") {
        Some((number, rest)) if number.parse::<usize>().is_ok_and(|number| number > start) => format!("{}: {rest}", number.parse::<usize>().unwrap() - start),
        _ => line.to_string(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

// Parts

// @spec REUSE-001, REUSE-002
#[test]
fn a_record_has_the_fields_of_its_parts() {
    parts(
        "type Paid {\n  include Invoice\n  on: Int\n}\nfn a() -> Text {\n  const it = invoice()\n  const note = Note(words: \"Hi\", street: \"a\", city: \"b\")\n  \"{it.city} {it.total} {note.city} {note.words}\"\n}\nfn b() -> Paid fails Paid.in_order {\n  const it = Paid(made: 1, changed: Some(2), street: \"a\", city: \"b\", total: 3, on: 4)\n  try it.copy(on: 5)\n}\nfn c() -> Text {\n  var note = Note(words: \"Hi\", street: \"a\", city: \"b\")\n  note.city = \"c\"\n  note.city\n}",
        &["a() == \"York 12.5 b Hi\"", "b() == Paid(made: 1, changed: Some(2), street: \"a\", city: \"b\", total: 3, on: 5)", "c() == \"c\""],
    );
}

// @spec REUSE-002
#[test]
fn a_part_can_come_from_another_file() {
    let folder = Folder::with("parts.lid", "goal Parts \"Parts of others.\"\nmodule Parts for Parts\n\nconst least = 3\nexport type Sized {\n  size: Int\n  rule big_enough \"It can be seen.\" { size >= least }\n}\ntest Sized(size: 3).size == least\n");
    folder.write("try.lid", format!("{TOP}import Sized from Parts\n\ntype Box {{\n  include Sized\n  name: Text\n}}\n\nfn a(size: Int) -> Box fails Box.big_enough {{ try Box(size, name: \"b\") }}\ntest a(2) fails Box.big_enough\ntest a(4).size == 4\n"));
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
}

// @spec REUSE-003, REUSE-006
#[test]
fn two_fields_or_rules_of_one_name_are_reported() {
    let found = wrong("type A {\n  include Addressed\n  include Note\n}\ntype B {\n  include Addressed\n  city: Text\n}\ntype C {\n  x: Int\n  rule in_order \"x.\" { x > 0 }\n}\ntype D {\n  include Dated\n  include C\n}\ntype E {\n  include Dated\n  x: Int\n  rule in_order \"x.\" { x > 0 }\n}\nfn f(a: A, b: B, d: D, e: E) -> Int { a.words.characters.count + b.city.characters.count + d.x + e.x }");
    for line in [
        "3: A has two fields called street, from Addressed and from Note",
        "3: A has two fields called city, from Addressed and from Note",
        "7: B has two fields called city, from Addressed and its own",
        "15: D has two rules called in_order, from Dated and from C",
        "20: E has two rules called in_order, from Dated and its own",
    ] {
        has(&found, line);
    }
}

// @spec REUSE-004
#[test]
fn only_another_record_can_be_a_part() {
    let found = wrong("type A {\n  include A\n}\ntype B {\n  include C\n}\ntype C {\n  include B\n}\ntype Size = Small | Big\ntype D {\n  include Size\n  include Text\n  include Nobody\n}\ntype Page<T> { items: List<T> }\ntype E {\n  include Page\n}\nfn f(a: A, b: B, d: D, e: E) -> Bool { a == a and b == b and d == d and e == e }");
    for line in ["2: A includes itself", "12: only a record can be included, and Size is a type with cases", "13: only a record can be included, and Text is not one", "14: there is no type called Nobody", "18: Page holds a type of its own, so it cannot be included"] {
        has(&found, line);
    }
    assert!(found.contains("B includes itself, through C") || found.contains("C includes itself, through B"), "{found}");
}

// @spec REUSE-005
#[test]
fn the_rules_of_a_part_come_along() {
    parts(
        "type Bill {\n  include Dated\n  total: Int\n  rule positive \"A bill asks for something.\" { total > 0 }\n}\nfn told(made: Int, changed: Int, total: Int) -> Text {\n  match Bill(made, changed: Some(changed), total) {\n    it => \"{it.total}\"\n    Bill.in_order as wrong => \"{wrong.message}\"\n    Bill.positive => \"nothing\"\n  }\n}\nfn later(bill: Bill, on: Int) -> Bill fails Bill.in_order, Bill.positive { try bill.copy(changed: Some(on)) }\nfn one() -> Bill { Bill(made: 5, changed: None, total: 1) }",
        &["told(made: 1, changed: 2, total: 3) == \"3\"", "told(made: 2, changed: 1, total: 0) == \"Nothing changes before it is made.\"", "told(made: 1, changed: 2, total: 0) == \"nothing\"", "later(bill: one(), on: 9).changed == Some(9)", "for any it: Bill { it.total > 0 and (it.changed else it.made) >= it.made }"],
    );
    let folder = Folder::with("try.lid", format!("{TOP}{PARTS}fn later() -> Invoice fails Invoice.in_order {{ try invoice().copy(changed: Some(0)) }}\ntest later() fails Invoice.in_order\n"));
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    has(&wrong("fn a() -> Invoice { Invoice(made: 3, changed: Some(1), street: \"\", city: \"\", total: 1) }"), "1: this breaks rule in_order of Invoice: Nothing changes before it is made.");
}

// @spec REUSE-005, REUSE-013
#[test]
fn a_part_can_stand_after_other_fields() {
    let after = "type Visit {\n  who: Text\n  include Dated\n  place: Text\n  rule somewhere \"It has a place.\" { place != \"\" }\n}\ntype Tour {\n  name: Text\n  include Visit\n}\nfn tour() -> Tour { Tour(name: \"n\", who: \"w\", made: 5, changed: None, place: \"p\") }\nfn touched<T: Dated>(item: T, on: Int) -> T fails T { try item.copy(changed: Some(on)) }\n";
    parts(
        &format!("{after}fn moved(on: Int) -> Text {{\n  match touched(item: tour(), on) {{\n    it => \"{{it.name}}{{it.who}}{{it.place}}{{it.made}}\"\n    Tour.in_order => \"order\"\n    Tour.somewhere => \"place\"\n  }}\n}}\nfn all(items: List<Tour>, on: Int) -> List<Tour> fails Tour.in_order, Tour.somewhere {{ try items.map(fn(item) {{ try touched(item, on) }}) }}\nfn place_in(text: Text) -> Text {{\n  const it: Tour = match Json.read(text) {{\n    read => read\n    BadJson as wrong => {{ return wrong.message }}\n  }}\n  it.place\n}}"),
        &["moved(6) == \"nwp5\"", "moved(4) == \"order\"", "all(items: [tour()], on: 7) == [touched(item: tour(), on: 7)]", "all(items: [tour()], on: 1) fails Tour.in_order", "for any it: Tour { it.place != \"\" and (it.changed else it.made) >= it.made }", "place_in(Json.write(tour())) == \"p\"", "place_in(Json.write(tour()).replace(each: \"\\\"p\\\"\", with: \"\\\"\\\"\")).contains(\"It has a place.\")"],
    );
    let found = wrong(&format!("{after}const a = Tour(name: \"\", who: \"\", made: 3, changed: Some(1), place: \"p\")\nconst b = Visit(who: \"\", made: 3, changed: None, place: \"\")"));
    has(&found, "13: this breaks rule in_order of Tour: Nothing changes before it is made.");
    has(&found, "14: this breaks rule somewhere of Visit: It has a place.");
}

// @spec REUSE-007
#[test]
fn json_holds_the_fields_side_by_side() {
    parts(
        "fn a() -> Text { Json.write(invoice()) }\nfn b(text: Text) -> Text {\n  const it: Invoice = match Json.read(text) {\n    read => read\n    BadJson as wrong => { return wrong.message }\n  }\n  it.city\n}",
        &["a() == \"\\{\\\"made\\\":1,\\\"street\\\":\\\"High St\\\",\\\"city\\\":\\\"York\\\",\\\"total\\\":12.5\\}\"", "b(a()) == \"York\"", "b(a().replace(each: \"\\\"made\\\":1\", with: \"\\\"made\\\":1,\\\"changed\\\":0\")).contains(\"Nothing changes before it is made.\")"],
    );
}

// @spec REUSE-008
#[test]
fn include_is_still_a_name() {
    holds("type A {\n  include: Bool\n  name: Text\n}\nfn a(include: Bool) -> Bool { A(include, name: \"x\").include }", &["a(true)"]);
}

// Functions on a part

/// Functions that take whatever has a part.
const ON: &str = "\
fn age<T: Dated>(item: T, today: Int) -> Int { today - item.made }
fn touched<T: Dated>(item: T, today: Int) -> T fails T { try item.copy(changed: Some(today)) }
fn moved<T: Dated + Addressed>(item: T, city: Text) -> T fails T {
  const next = try touched(item, today: item.made)
  try next.copy(city)
}
fn place<T: Addressed>(item: T) -> Text { \"{item.street}, {item.city}\" }
";

// @spec REUSE-010, REUSE-012, REUSE-013
#[test]
fn a_function_works_on_whatever_has_the_part() {
    parts(
        &format!("{ON}fn note() -> Note {{ Note(words: \"Hi\", street: \"a\", city: \"b\") }}\nfn b() -> Invoice fails Invoice.in_order {{ try touched(item: invoice(), today: 4) }}\nfn c() -> Text fails Invoice.in_order {{\n  const it = try moved(item: invoice(), city: \"Bath\")\n  \"{{it.city}} {{it.total}} {{it.changed else 0}}\"\n}}\nfn renamed<T: Addressed>(item: T) -> T fails T {{ try item.copy(street: \"New\") }}\nfn d() -> Text {{ place(renamed(note())) }}\nfn all<T: Dated>(items: List<T>) -> Int {{\n  var sum = 0\n  for item in items {{ sum += item.made }}\n  sum\n}}\nfn plain() -> Dated {{ Dated(made: 2, changed: None) }}"),
        &["age(item: invoice(), today: 9) == 8", "age(item: plain(), today: 9) == 7", "b() == Invoice(made: 1, changed: Some(4), street: \"High St\", city: \"York\", total: 12.50)", "c() == \"Bath 12.5 1\"", "place(invoice()) == \"High St, York\"", "d() == \"New, b\"", "all([invoice(), invoice()]) == 2"],
    );
}

// @spec REUSE-011, REUSE-015
#[test]
fn a_type_without_the_part_is_rejected() {
    let found = wrong(&format!("{ON}fn a(note: Note) -> Int {{ age(item: note, today: 3) }}\nfn b(note: Note) -> Note {{ moved(item: note, city: \"\") }}\nfn c(n: Int) -> Text {{ place(n) }}\nfn old(item: Dated) -> Int {{ item.made }}\nfn d(it: Invoice) -> Int {{ old(it) }}"));
    let line = ON.lines().count();
    for (at, wrong) in [(1, "age needs a type that includes Dated, and Note does not"), (2, "moved needs a type that includes Dated, and Note does not"), (3, "place needs a type that includes Addressed, and Int does not"), (5, "old needs a Dated for item, but got an Invoice\n  try: fn old<T: Dated>(item: T), which takes whatever includes Dated")] {
        assert!(found.contains(&format!("{}: {wrong}", line + at)), "{}: {wrong}\nin {found}", line + at);
    }
}

// @spec REUSE-010, REUSE-014
#[test]
fn only_the_fields_of_the_part_can_be_used() {
    let found = wrong("fn a<T: Dated>(item: T) -> Decimal { item.total }\nfn b<T: Dated>(item: T) -> T { item.copy(changed: None) }\nfn c<T: Dated>(item: T) -> T fails T { item.copy(changed: None) }\nfn d<T: Dated>(item: T) -> T fails T { try item.copy(total: 2) }\nfn e<T: Dated>(item: T) -> T {\n  var it = item\n  it.made = 2\n  it\n}\nfn f<T: Datum>(item: T) -> T { item }\ntype G<T: Dated> { it: T }");
    for line in [
        "1: a T has no field called total",
        "2: item.copy(changed: None) can fail with T, and b does not list it",
        "3: item.copy(changed: None) can fail with T, so it needs try or match",
        "4: copy has no value called total",
        "7: a T may have rules, so a part of it cannot be changed alone",
        "10: a type can promise Data, Equal or Ordered, or have a part, and Datum is none of these",
        "11: only a function can ask for a type with a part",
    ] {
        has(&found, line);
    }
}

// @spec REUSE-010
#[test]
fn a_part_and_a_promise_can_be_asked_for() {
    parts("fn a<T: Addressed + Equal>(one: T, two: T) -> Bool { one == two and one.city == \"York\" }\nfn b<T: Addressed + Data>(it: T) -> Text { \"{it.city}{Json.write(it)}\" }", &["a(one: invoice(), two: invoice())", "b(Note(words: \"\", street: \"\", city: \"c\")).starts_with(\"c\\{\")"]);
}

// What an agent sees

// @spec REUSE-020
#[test]
fn likeness_is_a_warning() {
    let like = |first: &str, second: &str| {
        let folder = Folder::with("try.lid", format!("goal Try \"Try something.\"\n  choice apart \"A letter and a bill change for their own reasons.\"\n\nmodule Try for Try\n\ntype Bill{first} {{\n  made: Int\n  city: Text\n  changed: Option<Int>\n  total: Int\n}}\n\ntype Letter {{\n  changed: Option<Int>\n  made: Int\n  words: Text\n  city: {second}\n}}\n\nfn a(bill: Bill, letter: Letter) -> Bool {{ bill.made == letter.made }}\n\ntest apart: true\n"));
        let ran = folder.lidra(&["check", "try.lid"]);
        assert_eq!(ran.code, 0, "{}", ran.err);
        ran.err
    };
    assert!(like("", "Text").contains("warning: Bill and Letter both have made, city and changed. Put them in a type and include it"), "{}", like("", "Text"));
    assert_eq!((like("", "Int").as_str(), like(" keeps apart", "Text").as_str()), ("", ""));
    let folder = Folder::with("try.lid", format!("goal Try \"Try something.\"\n  choice apart \"For its own reasons.\"\n\nmodule Try for Try\n\ntype Letter keeps apart {{\n  made: Int\n}}\n\nfn a(it: Letter) -> Int {{ it.made }}\n\ntest apart: true\n"));
    assert!(folder.lidra(&["intent", "try.lid"]).out.contains("kept by type Letter"));
    has(&problems("type A keeps nothing { x: Int }\nfn a(it: A) -> Int { it.x }"), "3: there is no rule or choice called nothing");
}

// @spec REUSE-021
#[test]
fn the_guide_tells_what_a_part_offers() {
    let folder = Folder::with("try.lid", format!("{TOP}{PARTS}{ON}test age(item: invoice(), today: 2) == 1\n"));
    let ran = folder.lidra(&["guide", "Dated"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    for line in ["type Dated {", "  made: Int", "  changed: Option<Int>", "rule in_order \"Nothing changes before it is made.\"", "fn age<T: Dated>(item: T, today: Int) -> Int", "fn moved<T: Dated + Addressed>(item: T, city: Text) -> T fails T", "Included by Invoice"] {
        assert!(ran.out.contains(line), "{line} in {}", ran.out);
    }
    assert!(!ran.out.contains("fn place"), "{}", ran.out);
    assert_eq!(folder.lidra(&["guide", "Dates"]).code, 2);
}

// @spec REUSE-001, REUSE-010
#[test]
fn the_layout_keeps_parts_in_their_place() {
    let folder = Folder::with("try.lid", format!("{TOP}\ntype A {{ x:Int }}\ntype B {{ name : Text, include  A, y:Int }}\nfn a< T:A+Equal >(it:T)->Int {{ it.x }}\ntest a(B(name:\"\",x:1,y:2))==1\n"));
    assert_eq!(folder.lidra(&["check", "try.lid"]).err, "");
    let code = std::fs::read_to_string(folder.0.join("try.lid")).unwrap();
    assert!(code.contains("type B {\n  name: Text\n  include A\n  y: Int\n}") && code.contains("fn a<T: A + Equal>(it: T) -> Int"), "{code}");
}
