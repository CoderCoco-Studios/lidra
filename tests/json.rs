//! Values as JSON and back: docs/intent/json.

mod common;
use common::*;

const TYPES: &str = "type Task {
  title: Text
  progress: Progress
  posted_on: Option<Date>
}
type Progress = Waiting | Done(on: Date) | Stuck(why: Text, tries: Int)
type Email: Text \"Where to write to.\"
  rule has_at \"An address has an @.\" { value.contains(\"@\") }
type Span {
  low: Int
  high: Int
  rule in_order \"The low end is not above the high one.\" { low <= high }
}
const day = Date(year: 2027, month: 1, day: 5)
";

fn with(code: &str, conditions: &[&str]) {
    holds(&format!("{TYPES}{code}"), conditions);
}

// @spec JSON-001
#[test]
fn writes_each_kind_of_value() {
    with(
        "const small: UInt8 = 200
const big: UInt64 = 18446744073709551615
const float: Float = 0.1
fn kept<T: Data>(value: T) -> Text { Json.write(value) }
const nobody: Option<Text> = None
const bits: Option<Int> = Some(5)
const names: Map<Text, Int> = [\"b\": 1, \"a\": 2]
const numbers: Map<Int, Bool> = [2: true]
const gaps: List<Option<Int>> = [None, Some(1)]
const mail: Map<Email, Int> = [Email(\"a@b\"): 1]
fn mixed() -> List<Text> { [Json.write(Time(1.5)), Json.write(90.seconds), Json.write(\"hé\".bytes)] }",
        &[
            "Json.write(true) == \"true\"",
            "Json.write(12) == \"12\"",
            "Json.write(-1.50) == \"-1.5\"",
            "Json.write(12345678901234567890.12345) == \"12345678901234567890.12345\"",
            "Json.write(small) == \"200\"",
            "Json.write(big) == \"18446744073709551615\"",
            "Json.write(float) == \"0.1\"",
            "Json.write(\"a\\n\\\"\\\\\\u{1}é\\u{1f600}\") == \"\\\"a\\\\n\\\\\\\"\\\\\\\\\\\\u0001é\\u{1f600}\\\"\"",
            "Json.write(nobody) == \"null\"",
            "Json.write(bits) == \"5\"",
            "kept(Time(0)) == \"\\\"1970-01-01T00:00:00Z\\\"\" and kept(Decimal(0)) == \"0\"",
            "Json.write([1, 2]) == \"[1,2]\"",
            "Json.write(Set([2, 1])) == \"[2,1]\"",
            "Json.write(names) == \"\\{\\\"b\\\":1,\\\"a\\\":2\\}\"",
            "Json.write(numbers) == \"[\\{\\\"key\\\":2,\\\"value\\\":true\\}]\"",
            "Json.write(mail) == \"\\{\\\"a@b\\\":1\\}\"",
            "Json.write(gaps) == \"[null,1]\"",
            "Json.write(Email(\"a@b\")) == \"\\\"a@b\\\"\"",
            "Json.write(Task(title: \"Milk\", progress: Waiting, posted_on: None)) == \"\\{\\\"title\\\":\\\"Milk\\\",\\\"progress\\\":\\\"Waiting\\\"\\}\"",
            "Json.write(Task(title: \"\", progress: Done(day), posted_on: Some(day))) == \"\\{\\\"title\\\":\\\"\\\",\\\"progress\\\":\\{\\\"Done\\\":\\{\\\"on\\\":\\\"2027-01-05\\\"\\}\\},\\\"posted_on\\\":\\\"2027-01-05\\\"\\}\"",
            "Json.write(TimeOfDay(hour: 9, minute: 5)) == \"\\\"09:05:00\\\"\"",
            "mixed() == [\"\\\"1970-01-01T00:00:01.5Z\\\"\", \"90\", \"\\\"aMOp\\\"\"]",
        ],
    );
}

// @spec JSON-002, JSON-005
#[test]
fn refuses_what_json_cannot_hold() {
    let has_at_3 = |code: &str, line: &str| has(&problems(code), line);
    has_at_3("fn a(files: system.Files) -> Text { Json.write(files) }", "3: JSON holds only data, and a system.Files is not data");
    has_at_3("type Odd {\n  run: fn() -> Int\n}\nfn a(odd: Odd) -> Text { Json.write(odd) }", "6: JSON holds only data, and an Odd's run is a function");
    has_at_3("fn a(text: Text) -> List<Queue<Int>> fails BadJson { try Json.read(text) }", "3: JSON holds only data, and a Queue<Int> is not data");
    has_at_3("fn a(n: Option<Option<Int>>) -> Text { Json.write(n) }", "3: JSON writes None as null, so an Option<Option<Int>> would not read back as it was");
    has_at_3("type Odd {\n  part: Option<Json>\n}\nfn a(n: Odd) -> Text { Json.write(n) }", "6: JSON writes None as null, so an Option<Json> would not read back as it was");
    has_at_3("fn a<T: Data>(n: Option<T>) -> Text { Json.write(n) }", "3: JSON writes None as null, so an Option<T> might not read back as it was");
    has_at_3("fn a<T>(n: T) -> Text { Json.write(n) }", "3: JSON holds only data, and T may be anything");
    has_at_3("error Odd \"Odd.\"\ntype Two {\n  why: Odd\n}\nfn a(n: Two) -> Text { Json.write(n) }", "7: JSON holds only data, and a Two's why is an error");
}

// @spec JSON-003
#[test]
fn reads_back_what_it_wrote() {
    with(
        "type Tree {
  name: Text
  under: List<Tree>
  sizes: Map<Text, Decimal>
  span: Option<Span>
  marks: Set<Text>
  at: Map<Int, LocalTime>
  data: Bytes
  zero: Float
  far: Duration
}
fn again(it: Tree) -> Tree fails BadJson { try Json.read(Json.write(it)) }
fn neatly(it: Tree) -> Tree fails BadJson { try Json.read(Json.write(it, tidy: true)) }
const leaf = Tree(name: \"leaf \\\\ \\t\", under: [], sizes: [:], span: None, marks: Set([]), at: [:], data: \"\".bytes, zero: Float(0.1), far: 1.seconds)
const tree = Tree(name: \"top\", under: [leaf, leaf], sizes: [\"a b\": 0.5], span: Some(Span(low: 1, high: 2)), marks: Set([\"x\", \"y\"]), at: [5: LocalTime(date: day, time: TimeOfDay(hour: 1, minute: 2, second: 3.5))], data: \"hé\".bytes, zero: Float(1) / 3, far: 1.5.hours)
fn same(a: Tree, b: Tree) -> Bool { a.name == b.name and a.under.count == b.under.count and a.sizes == b.sizes and a.span == b.span and a.marks == b.marks and a.at == b.at and a.data == b.data and a.zero.near(other: b.zero, within: 0) and a.far == b.far }
fn whole(it: Tree) -> Bool fails BadJson { same(a: try again(it), b: it) and same(a: try neatly(it), b: it) }
fn deep(n: Tree) -> Text fails BadJson { ((try again(n)).under[1] else leaf).name }
test for any tasks: List<Task> { (try back(tasks)) == tasks }
fn back(tasks: List<Task>) -> List<Task> fails BadJson { try Json.read(Json.write(tasks)) }",
        &["whole(tree)", "whole(leaf)", "deep(tree) == leaf.name"],
    );
    let ran = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal) {{\n  const n = Float(1) / 0\n  t.print(Json.write([n]))\n}}\n")).lidra(&["run", "try.lid"]);
    assert!(ran.code == 101 && ran.err.contains("JSON has no way to write a Float that is not a number or is infinite"), "{}", ran.err);
}

// @spec JSON-004
#[test]
fn writes_tidily() {
    let code = format!("{TYPES}fn main(t: system.Terminal) {{\n  const none: List<Int> = []\n  t.print(Json.write([Task(title: \"Milk\", progress: Done(day), posted_on: None)], tidy: true))\n  t.print(Json.write(none, tidy: true))\n}}\n");
    assert_eq!(printed(&code), "[\n  {\n    \"title\": \"Milk\",\n    \"progress\": {\n      \"Done\": {\n        \"on\": \"2027-01-05\"\n      }\n    }\n  }\n]\n[]\n");
}

const READERS: &str = "fn tasks(text: Text) -> List<Task> fails BadJson { try Json.read(text) }
fn task(text: Text) -> Task fails BadJson { try Json.read(text) }
fn number(text: Text) -> Int fails BadJson { try Json.read(text) }
fn small(text: Text) -> UInt8 fails BadJson { try Json.read(text) }
fn decimal(text: Text) -> Decimal fails BadJson { try Json.read(text) }
fn words(text: Text) -> Text fails BadJson { try Json.read(text) }
fn sizes(text: Text) -> Map<Text, Int> fails BadJson { try Json.read(text) }
fn pairs(text: Text) -> Map<Int, Int> fails BadJson { try Json.read(text) }
fn email(text: Text) -> Email fails BadJson { try Json.read(text) }
fn span(text: Text) -> Span fails BadJson { try Json.read(text) }
fn any(text: Text) -> Json fails BadJson { try Json.read(text) }
fn float(text: Text) -> Text fails BadJson {\n  const n: Float = try Json.read(text)\n  \"{n}\"\n}
fn flags(text: Text) -> List<Bool> fails BadJson { try Json.read(text) }
fn maybe(text: Text) -> List<Option<Int>> fails BadJson { try Json.read(text) }
";

// @spec JSON-010
#[test]
fn needs_to_know_what_to_read() {
    has(&problems("fn a() fails BadJson { const n = try Json.read(\"1\") }"), "3: nothing here says what to read. Give the name a type, such as const tasks: List<Task> = try Json.read(text)");
}

// @spec JSON-011, JSON-012, JSON-014
#[test]
fn says_where_the_text_went_wrong() {
    with(
        READERS,
        &[
            "tasks(\"[]\").is_empty()",
            "tasks(\" [ \\{ \\\"title\\\" : \\\"a\\\" , \\\"progress\\\":\\\"Waiting\\\",\\\"more\\\":[1,\\{\\\"x\\\":null\\}] \\} ] \\n\").count == 1",
            "tasks(\"[\\{\\\"title\\\":\\\"a\\\"\\}]\") fails BadJson(at: \"[0].progress\", why: \"it is missing\")",
            "tasks(\"[\\{\\\"title\\\":null,\\\"progress\\\":\\\"Waiting\\\"\\}]\") fails BadJson(at: \"[0].title\", why: \"it is missing\")",
            "tasks(\"[\\{\\\"title\\\":5\\}]\") fails BadJson(at: \"[0].title\", why: \"5 is not a text\")",
            "tasks(\"5\") fails BadJson(at: \"the top\", why: \"5 is not a list\")",
            "tasks(\"\") fails BadJson(at: \"the top\", why: \"the text ends too soon\")",
            "tasks(\"[\") fails BadJson(at: \"[0]\", why: \"the text ends too soon\")",
            "tasks(\"[] x\") fails BadJson(at: \"the top\", why: \"more follows the end: x\")",
            "tasks(\"[,]\") fails BadJson(at: \"[0]\", why: \", is not an object\")",
            "task(\"\\{\\\"title\\\":\\\"a\\\",\\\"title\\\":\\\"b\\\"\\}\") fails BadJson(at: \"title\", why: \"it is there twice\")",
            "task(\"\\{\\\"title\\\":\\\"a\\\",\\\"progress\\\":\\{\\\"Done\\\":\\{\\\"on\\\":\\\"soon\\\"\\}\\}\\}\") fails BadJson(at: \"progress.Done.on\", why: \"\\\"soon\\\" is not a date such as 2027-01-05\")",
            "task(\"\\{\\\"title\\\":\\\"a\\\",\\\"progress\\\":\\\"Lost\\\"\\}\") fails BadJson(at: \"progress\", why: \"\\\"Lost\\\" is not one of Waiting, Done and Stuck\")",
            "task(\"\\{\\\"title\\\":\\\"a\\\",\\\"progress\\\":\\\"Done\\\"\\}\") fails BadJson(at: \"progress\", why: \"Done needs its fields\")",
            "task(\"\\{\\\"title\\\":\\\"a\\\",\\\"progress\\\":\\{\\\"Stuck\\\":\\{\\\"why\\\":\\\"b\\\"\\}\\}\\}\") fails BadJson(at: \"progress.Stuck.tries\", why: \"it is missing\")",
            "flags(\"[true,false]\") == [true, false]",
            "flags(\"[truely]\") fails BadJson(at: \"[0]\", why: \"truely is not true or false\")",
            "sizes(\"\\{\\\"a\\\":1,\\\"a\\\":2\\}\") fails BadJson(at: \"a\", why: \"it is there twice\")",
            "pairs(\"[\\{\\\"key\\\":1,\\\"value\\\":2\\}]\")[1] == Some(2)",
            "pairs(\"[\\{\\\"key\\\":1\\}]\") fails BadJson(at: \"[0].value\", why: \"it is missing\")",
            "maybe(\"[null,2]\") == [None, Some(2)]",
            "words(\"\\\"a\\\\n\\\\u00e9\\\\ud83d\\\\ude00\\\\/\\\"\") == \"a\\né\\u{1f600}/\"",
            "words(\"\\\"\\\\ud83d\\\"\") fails BadJson(at: \"the top\", why: \"\\\\ud83d is half a letter\")",
            "words(\"\\\"\\\\x\\\"\") fails BadJson(at: \"the top\", why: \"\\\\x means nothing\")",
            "words(\"\\\"a\") fails BadJson(at: \"the top\", why: \"the text ends too soon\")",
            "words(\"\\\"a\\nb\\\"\") fails BadJson(at: \"the top\", why: \"a line ends inside quotes\")",
        ],
    );
}

// @spec JSON-014
#[test]
fn stops_at_500_deep() {
    with(
        &format!("{READERS}fn deep(n: Int) -> Json fails BadJson {{ try any(\"{{\"\".padded(to: n, with: \"[\")}}{{\"\".padded(to: n, with: \"]\")}}\") }}").replace("\"{\"\".padded(to: n, with: \"[\")}{\"\".padded(to: n, with: \"]\")}\"", "[\"\".padded(to: n, with: \"[\"), \"\".padded(to: n, with: \"]\")].join(\"\")"),
        &["deep(500) is Items", "deep(501) fails BadJson"],
    );
}

// @spec JSON-013
#[test]
fn keeps_every_digit() {
    with(
        READERS,
        &[
            "number(\"9007199254740993\") == 9007199254740993",
            "number(\"3.0\") == 3",
            "number(\"3e2\") == 300",
            "number(\"3.5\") fails BadJson(at: \"the top\", why: \"3.5 is not a whole number\")",
            "number(\"9223372036854775808\") fails BadJson(at: \"the top\", why: \"9223372036854775808 is too big or too small\")",
            "small(\"256\") fails BadJson(at: \"the top\", why: \"256 is too big or too small\")",
            "small(\"-1\") fails BadJson(at: \"the top\", why: \"-1 is too big or too small\")",
            "small(\"255\") == 255",
            "decimal(\"0.1000\") == 0.1",
            "decimal(\"1234567890123456789012345678901234\") == 1234567890123456789012345678901234",
            "decimal(\"12345678901234567890123456789012345\") fails BadJson(at: \"the top\", why: \"12345678901234567890123456789012345 has over 34 digits\")",
            "decimal(\"01\") fails BadJson(at: \"the top\", why: \"01 is not a number\")",
            "decimal(\"1.\") fails BadJson(at: \"the top\", why: \"1. is not a number\")",
            "decimal(\"+1\") fails BadJson(at: \"the top\", why: \"+1 is not a number\")",
            "decimal(\"1e9999\") fails BadJson(at: \"the top\", why: \"1e9999 is too big or too small\")",
            "decimal(\"-0\") == 0",
            "float(\"1e-3\") == \"0.001\"",
            "float(\"1e999\") fails BadJson(at: \"the top\", why: \"1e999 is too big or too small\")",
        ],
    );
}

// @spec JSON-015
#[test]
fn keeps_the_rules_of_types() {
    with(
        READERS,
        &[
            "email(\"\\\"a@b\\\"\") == Email(\"a@b\")",
            "email(\"\\\"ab\\\"\") fails BadJson(at: \"the top\", why: \"An address has an @.\")",
            "span(\"\\{\\\"low\\\":1,\\\"high\\\":2\\}\").high == 2",
            "span(\"\\{\\\"low\\\":3,\\\"high\\\":2\\}\") fails BadJson(at: \"the top\", why: \"The low end is not above the high one.\")",
        ],
    );
}

// @spec JSON-016
#[test]
fn starts_a_state_that_is_missing() {
    app_passes(
        "fn read(text: Text) -> Try fails BadJson { try Json.read(text) }
test read(\"\\{\\}\") == Try()
test read(\"\\{\\\"total\\\":5\\}\") == Try(total: 5, note: \"none\")
test read(\"\\{\\\"note\\\":null,\\\"total\\\":1\\}\").note == \"none\"
test read(Json.write(Try(total: 2, note: \"b\"))).note == \"b\"
",
    );
}

// @spec JSON-020
#[test]
fn matches_the_names_a_service_uses() {
    with(
        "type Story {\n  posted_on: Int\n  by_name: Map<Text, Int>\n  state_of_it: Progress\n}
const story = Story(posted_on: 1, by_name: [\"a_b\": 2], state_of_it: Stuck(why: \"x\", tries: 1))
fn camel(text: Text) -> Story fails BadJson { try Json.read(text, names: Camel) }
fn dashed(text: Text) -> Story fails BadJson { try Json.read(text, names: Dashed) }",
        &[
            "Json.write(story, names: Camel) == \"\\{\\\"postedOn\\\":1,\\\"byName\\\":\\{\\\"a_b\\\":2\\},\\\"stateOfIt\\\":\\{\\\"Stuck\\\":\\{\\\"why\\\":\\\"x\\\",\\\"tries\\\":1\\}\\}\\}\"",
            "camel(Json.write(story, names: Camel)) == story",
            "dashed(Json.write(story, names: Dashed)) == story",
            "Json.write(story, names: Dashed).contains(\"\\\"posted-on\\\":1\")",
            "camel(Json.write(story)) fails BadJson(at: \"postedOn\", why: \"it is missing\")",
        ],
    );
}

// @spec JSON-030, JSON-031, JSON-032
#[test]
fn reads_text_of_any_shape() {
    with(
        &format!("{READERS}fn user(text: Text) -> Json fails BadJson {{ (try any(text)).at(\"user\") }}
fn tasks_in(text: Text) -> List<Task> fails BadJson {{ try Json.read(from: any(text).at(\"tasks\")) }}
fn round(text: Text) -> Text fails BadJson {{ Json.write(try any(text)) }}
"),
        &[
            "any(\"null\") == Null",
            "any(\"[1,true,\\\"a\\\"]\") == Items([Number(1), Flag(true), Json.Words(\"a\")])",
            "any(\"\\{\\\"a\\\":1.50\\}\") == Fields([\"a\": Number(1.5)])",
            "round(\" \\{\\\"b\\\": [ \\{\\}, [] , 1e2, null], \\\"a\\\": \\\"x\\\"\\}\") == \"\\{\\\"b\\\":[\\{\\},[],100,null],\\\"a\\\":\\\"x\\\"\\}\"",
            "user(\"\\{\\\"user\\\":\\{\\\"name\\\":\\\"Ann\\\"\\}\\}\").at(\"name\") == Json.Words(\"Ann\")",
            "user(\"\\{\\}\").at(\"name\").at(\"first\") == Null",
            "any(\"[5,6]\").at_place(1) == Number(6)",
            "any(\"[5,6]\").at_place(2) == Null",
            "any(\"5\").at_place(0) == Null",
            "tasks_in(\"\\{\\\"tasks\\\":[\\{\\\"title\\\":\\\"a\\\",\\\"progress\\\":\\\"Waiting\\\"\\}]\\}\").count == 1",
            "tasks_in(\"\\{\\\"tasks\\\":[\\{\\\"title\\\":\\\"a\\\"\\}]\\}\") fails BadJson(at: \"[0].progress\", why: \"it is missing\")",
        ],
    );
}

// @spec JSON-030
#[test]
fn a_view_and_a_case_may_both_be_words() {
    holds("fn note() -> Json { Words(\"hi\") }\nview Page() { Words(\"hi\") }\nfn kind(it: Json) -> Text { match it { Words(text) => text\n_ => \"other\" } }", &["Page().read() == [\"hi\"]", "kind(Json.Words(\"a\")) == \"a\"", "note() == Json.Words(\"hi\")"]);
}

/// How many of a good text's versions with a part cut off or a letter changed still read.
// @spec JSON-011, JSON-014
#[test]
fn never_reads_a_broken_text() {
    let code = "const good = \"[\\{\\\"title\\\":\\\"a\\\\u00e9\\\\n\\\",\\\"progress\\\":\\{\\\"Stuck\\\":\\{\\\"why\\\":\\\"b\\\",\\\"tries\\\":-1.5e1\\}\\},\\\"posted_on\\\":\\\"2027-01-05\\\",\\\"x\\\":[1,\\{\\\"y\\\":null\\}]\\}]\"
fn reads(text: Text) -> Bool {
  match tasks(text) {
    made => made.count == 1
    BadJson => false
  }
}
fn cut_ones(text: Text) -> Int {
  const letters = text.characters
  var fine = 0
  for n in 0 to letters.count - 1 {
    if reads(letters.take(n).join(\"\")) { fine += 1 }
    match any(letters.take(n).join(\"\")) {
      _ => fine += 1
      BadJson => fine += 0
    }
  }
  fine
}
fn changed_ones(text: Text) -> Int {
  const letters = text.characters
  var fine = 0
  for n in 0 to letters.count - 1 {
    for other in [\"\\\"\", \"]\", \"\\}\", \"[\", \"\\{\", \",\", \":\", \"\\\\\", \"0\", \"-\", \"n\"] {
      var changed = letters
      changed[n] = other
      if reads(changed.join(\"\")) { fine += 1 }
    }
  }
  fine
}
";
    with(&format!("{READERS}{code}"), &["reads(good)", "cut_ones(good) == 0", "changed_ones(good) > 0 and changed_ones(good) < 300"]);
}
