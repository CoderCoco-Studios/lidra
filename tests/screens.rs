//! Screens, with nothing drawn: docs/intent/screens.

mod common;
use common::*;

/// An app with a counter, its view and its `main`. What follows starts on line 27.
const COUNTER: &str = "app Try \"Try something.\"
  state count: Int = 0
  state notes: List<Text> = []

error Full \"There is no more room.\"

action more(by: Int) fails Full {
  if count + by > 9 { fail Full }
  count += by
}

action note(words: Text) { notes = notes.add(words) }

view Front(app_now: Try) {
  Page(title: \"Counter\") {
    Readout(label: \"Count\", words: \"{app_now.count}\")
    Button(label: \"More\", press: more(1))
    Button(label: \"Lots\", press: more(100))
    for at, words in app_now.notes keyed at { Words(words) }
    Below(app_now)
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

";

fn counter_passes(code: &str) {
    whole_file_passes(&format!("{COUNTER}{code}"));
}

fn counter_problems(code: &str) -> String {
    whole_file_problems(&format!("{COUNTER}{code}"))
}

/// Nothing under the counter.
const NOTHING: &str = "view Below(app_now: Try) { if app_now.count > 1000 { Words(\"Wow\") } }\n";

/// A box that keeps a draft.
const DRAFT: &str = "view Below(_: Try) { Drafter(send: note) }
view Drafter(send: fn(Text) -> Action) {
  state draft: Text = \"\"
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = \"\"
    sent
  }
  Row(gap: Small) {
    Field(label: \"Note\", text: draft, change: Some(typed), enter: Some(submit()))
    Button(label: \"Add\", press: submit())
  }
}
";

// Views

// @spec VIEW-001, VIEW-004, VIEW-006, VIEW-013, VIEW-070, VIEW-116, VIEW-040
#[test]
fn a_view_shows_its_lines_in_order() {
    holds(
        "view Hello(name: Text, loud: Bool = false) {
  const whole = \"Hello, {name}\"
  Words(whole)
  if loud { Words(\"!\") }
  match name {
    \"Sam\" => Words(\"It is Sam.\")
    \"Two\" => {
      Words(\"One.\")
      Words(\"Two.\")
    }
    _ => Readout(label: \"Name\", words: name)
  }
  for letter in name.characters keyed letter { Words(letter) }
}
fn tone(loud: Bool) -> Tone { if loud { Danger } else { Quiet } }
view Both() {
  Hello(\"Sam\")
  Hello(name: \"Ana\", loud: true)
  Words(if 1 > 2 { \"a\" } else { \"b\" }, tone: tone(true))
}
",
        &[
            "Hello(\"Sam\").read() == [\"Hello, Sam\", \"It is Sam.\", \"S\", \"a\", \"m\"]",
            "Hello(\"Two\").read() == [\"Hello, Two\", \"One.\", \"Two.\", \"T\", \"w\", \"o\"]",
            "Hello(name: \"Ed\", loud: true).read() == [\"Hello, Ed\", \"!\", \"Name: Ed\", \"E\", \"d\"]",
            "Both().read().count == 12",
            "Both().read().contains(\"b\")",
        ],
    );
}

// @spec VIEW-070
#[test]
fn read_says_what_each_element_says() {
    app_passes(
        "action flip() { total = 1 }
fn named(_: Text) -> Action { flip() }
view Front(_: Try) {
  Page(title: \"Top\") {
    Words(\"Some words\")
    Readout(label: \"Total\", words: \"5\")
    Readout(label: \"Empty\", words: \"\")
    Button(label: \"Press me\", press: flip())
    Toggle(label: \"Lamp\", on: true, press: flip())
    Toggle(label: \"Fan\", on: false, press: flip())
    Field(label: \"Name\", text: \"Sam\", change: Some(named))
    Field(label: \"Other\", text: \"\")
  }
}
test Front(Try()).read() == [\"Top\", \"Some words\", \"Total: 5\", \"Empty:\", \"Press me\", \"Lamp: on\", \"Fan: off\", \"Name: Sam\", \"Other:\"]
",
    );
}

// @spec VIEW-002
#[test]
fn a_view_has_a_capital_and_only_a_body() {
    has(&problems("view hello() { Words(\"a\") }"), "3: a view's name starts with a capital: hello");
    has(&problems("view Hello() -> Text { Words(\"a\") }"), "3: a view shows what its lines give, so it has no ->");
    has(&problems("error Bad \"Bad.\"\nview Hello() fails Bad { Words(\"a\") }"), "4: a view cannot fail");
    has(&problems("view Hello() {}"), "3: Hello shows nothing");
}

// @spec VIEW-003
#[test]
fn a_view_is_given_data_views_and_functions_of_data() {
    let of = |input: &str| problems(&format!("error Bad \"Bad.\"\ntype Odd {{\n  f: fn() -> Int\n}}\nview Hello(given: {input}) {{ Words(\"a\") }}"));
    has(&of("system.Terminal"), "7: given is a system.Terminal, and a view is given only data, a View, or a function from data to data or an Action");
    has(&of("Odd"), "7: given is an Odd, and a view is given only data, a View, or a function from data to data or an Action");
    has(&of("fn(system.Terminal) -> Int"), "7: given is a function, and a view is given only data, a View, or a function from data to data or an Action");
    has(&of("fn(Int) -> Int fails Bad"), "7: given is a function, and a view is given only data, a View, or a function from data to data or an Action");
    has(&of("fn(Int)"), "7: given is a function, and a view is given only data, a View, or a function from data to data or an Action");
    passes("view Hello(size: fn(Int) -> Int, inside: View) {\n  Words(\"{size(2)}\")\n  inside\n}\nview Both() {\n  Hello(fn(n) { n + 1 }) { Words(\"in\") }\n}\ntest Both().read() == [\"3\", \"in\"]");
}

// @spec VIEW-005
#[test]
fn a_view_is_not_data() {
    has(&problems("fn made() -> View { Words(\"a\") }"), "3: only a view gives a View. Write view, and a capital");
    has(&problems("fn made() -> List<View> { [] }"), "3: only a view gives a View. Write view, and a capital");
    has(&app_problems("action keep_it(shown: View) { total = 1 }"), "6: an action holds only data, and a View is not data");
}

// @spec VIEW-007
#[test]
fn every_value_in_a_view_is_a_view() {
    has(&problems("view Hello() {\n  \"a\"\n  Words(\"b\")\n}"), "4: this gives a Text that nothing uses");
    has(&problems("view Hello() {\n  Words(\"b\")\n  1 + 1\n}"), "5: this gives an Int that nothing uses");
    has(&problems("view Hello() {\n  if 1 < 2 { 5 }\n  Words(\"b\")\n}"), "4: this gives an Int that nothing uses");
}

// @spec VIEW-008
#[test]
fn a_view_only_says_what_to_show() {
    let of = |line: &str| problems(&format!("fn odd() -> Int {{ 1 }}\nview Hello() {{\n  {line}\n  Words(\"b\")\n}}"));
    has(&of("var n = 1"), "5: a view says what to show, so a var belongs in a function");
    has(&of("while true { Words(\"a\") }"), "5: a view says what to show, so a while belongs in a function");
    has(&of("return"), "5: a view says what to show, so a return belongs in a function");
    has(&of("const n = try odd()"), "5: a view says what to show, so a try belongs in a function");
    has(&of("together { odd() }"), "5: a view says what to show, so a together belongs in a function");
    has(&of("for n in 1 to 2 keyed n { break }"), "5: a view says what to show, so a break belongs in a function");
    has(&of("for n in 1 to 2 keyed n { continue }"), "5: a view says what to show, so a continue belongs in a function");
    has(&problems("error Bad \"Bad.\"\nview Hello() {\n  fail Bad\n}"), "5: a view says what to show, so a fail belongs in a function");
    passes("view Hello(names: List<Text>) {\n  Words(names.map(fn(name) {\n    var long = name\n    long = \"{long}!\"\n    long\n  }).join(\" \"))\n}\ntest true");
}

// @spec VIEW-009
#[test]
fn a_view_takes_a_block_of_children() {
    holds(
        "view Card(title: Text, loud: Bool = false, inside: View) {
  Words(title)
  inside
  if loud { Words(\"end\") }
}
view Plain(inside: View) { inside }
view Whole(n: Int) {
  Card(\"One\") {
    Words(\"{n}\")
    Plain { Words(\"deep {n}\") }
  }
  Card(title: \"Two\", loud: true) {
    if n > 5 { Words(\"big\") } else { Words(\"small\") }
  }
}
",
        &["Whole(3).read() == [\"One\", \"3\", \"deep 3\", \"Two\", \"small\", \"end\"]"],
    );
    let card = "view Card(title: Text, inside: View) {\n  Words(title)\n  inside\n}\n";
    has(&problems(&format!("{card}view Whole() {{\n  Card(title: \"a\", inside: Words(\"b\"))\n}}")), "8: what Card shows inside it goes in a block after it");
    has(&problems(&format!("{card}view Whole() {{\n  Card(\"a\")\n}}")), "8: Card needs a block that says what it shows inside");
}

// @spec VIEW-010
#[test]
fn a_block_follows_only_a_view_that_takes_one() {
    let plain = "view Plain(inside: View) { inside }\n";
    has(&problems(&format!("{plain}view Whole() {{\n  Plain() {{ Words(\"a\") }}\n}}")), "5: Plain is given nothing here, so it has no ( )");
    has(&problems("view Whole() {\n  Words(\"a\") { Words(\"b\") }\n}"), "4: Words shows nothing inside it, so no block follows it");
    has(&problems(&format!("{plain}view Whole() {{\n  const shown = Plain {{ Words(\"a\") }}\n  shown\n}}")), "5: expected a line break or }, but found {");
}

// @spec VIEW-011
#[test]
fn a_view_cannot_show_itself() {
    let found = problems("view One(n: Int) {\n  if n > 0 { Two(n - 1) }\n  Words(\"a\")\n}\nview Two(n: Int) { One(n) }");
    has(&found, "3: a view cannot show itself: One, Two, One");
    has(&problems("view One(n: Int) {\n  Row { One(n - 1) }\n}"), "3: a view cannot show itself: One, One");
}

// @spec VIEW-012
#[test]
fn a_view_is_given_the_app() {
    has(&app_problems("view Front() { Words(\"{total}\") }"), "6: total is state, so a view sees it only through an input of type Try");
}

// Actions from a view

// @spec VIEW-020, VIEW-021, VIEW-022, VIEW-071, VIEW-072, VIEW-050
#[test]
fn a_press_runs_its_action() {
    counter_passes(&format!("{NOTHING}test doing [Press(\"More\"), Press(\"More\")] shows [\"Count: 2\"]\ntest doing [] shows [\"Counter\", \"Count: 0\", \"More\"]\n"));
    let failed = counter_problems(&format!("{NOTHING}test doing [Press(\"More\")] shows [\"Count: 2\", \"More\"]\n"));
    assert_eq!(failed, "27: test failed\n  Count: 2 is not on the screen\n  it shows: \"Counter\", \"Count: 1\", \"More\", \"Lots\"\n  app Try: Try something.\n");
}

// @spec VIEW-023, VIEW-024, VIEW-021
#[test]
fn a_field_tells_what_is_typed() {
    let fields = "view Below(_: Try) {
  Field(label: \"Each\", text: \"\", change: Some(note))
  Field(label: \"End\", text: \"\", done: Some(fn(words) { note(\"<{words}>\") }))
  Field(label: \"Both\", text: \"\", done: Some(note), enter: Some(note(\"entered\")))
  Field(label: \"None\", text: \"\")
}
";
    counter_passes(&format!(
        "{fields}test doing [Type(into: \"Each\", text: \"ab\")] shows [\"ab\"]
test doing [Type(into: \"End\", text: \"ab\"), Press(\"More\")] shows [\"<ab>\", \"Count: 1\"]
test doing [Type(into: \"Both\", text: \"one\"), Enter(\"Both\")] shows [\"one\", \"entered\"]
test doing [Enter(\"Both\")] shows [\"entered\"]
test {{
  const screen = system.Screen.mock(steps: [Type(into: \"End\", text: \"ab\")])
  screen.run(Front)
  not screen.read().contains(\"<ab>\") and screen.read().contains(\"End: ab\")
}}
test {{
  const screen = system.Screen.mock(steps: [Type(into: \"None\", text: \"kept\"), Press(\"More\")])
  screen.run(Front)
  screen.read().contains(\"None: kept\")
}}
"
    ));
}

// The same element next time

// @spec VIEW-030, VIEW-031
#[test]
fn a_for_in_a_view_is_keyed() {
    let found = problems("view Hello(names: List<Text>) {\n  for name in names { Words(name) }\n}");
    has(&found, "4: a for in a view ends with keyed, so that each line keeps its own memory");
    has(&found, "  try: for name in names keyed name");
    has(&problems("view Hello(sizes: List<Float>) {\n  for size in sizes keyed size { Words(\"a\") }\n}"), "4: keyed tells one line from another, so it needs ==, and a Float has none");
    has(&problems("fn a(n: Int) {\n  for at in 1 to n keyed at { a(at) }\n}"), "4: keyed is for a view, where each line keeps its own memory");
    has(&problems("view Hello() {\n  const a = 1 keyed 2\n  Words(\"{a}\")\n}"), "4: expected a line break or }, but found keyed");
    has(&problems("view Hello() {\n  if true { Words(\"a\") } keyed 2\n}"), "4: keyed goes at the end of a line that uses a view");
}

// @spec VIEW-032
#[test]
fn equal_keys_are_a_bug() {
    let failed = problems("view Hello(names: List<Text>) {\n  for name in names keyed name { Words(name) }\n}\ntest Hello([\"a\", \"b\", \"a\"]).read().count == 3");
    assert!(failed.contains("two lines of this for have the key \"a\""), "{failed}");
    let failed = problems("view Hello(sizes: List<Decimal>) {\n  for size in sizes keyed size { Words(\"a\") }\n}\ntest Hello([1.0, 1]).read().count == 2");
    assert!(failed.contains("two lines of this for have the key 1"), "{failed}");
    passes("view Hello(names: List<Text>) {\n  for name in names keyed name { Words(name) }\n  for name in names keyed name { Words(name) }\n}\ntest Hello([\"a\", \"b\"]).read().count == 4");
}

/// Rows that can each be opened, for a list of names that the app holds.
const ROWS: &str = "view Below(app_now: Try) {
  for words in app_now.notes keyed words { Opened(words) }
  Button(label: \"Name a\", press: note(\"a\"))
  Button(label: \"Name b\", press: note(\"b\"))
}
view Opened(name: Text) {
  state open: Bool = false
  action turn() { open = not open }
  Toggle(label: \"Open {name}\", on: open, press: turn())
}
";

// @spec VIEW-033, VIEW-034, VIEW-100, VIEW-104, VIEW-109, VIEW-117
#[test]
fn each_row_keeps_its_own_memory() {
    counter_passes(&format!(
        "{ROWS}test doing [Press(\"Name a\"), Press(\"Name b\"), Press(\"Open b\")] shows [\"Open a: off\", \"Open b: on\"]
test doing [Press(\"Name b\"), Press(\"Open b\"), Press(\"Name a\")] shows [\"Open a: off\", \"Open b: on\"]
test doing [Press(\"Name a\"), Press(\"Open a\"), Press(\"Open a\")] shows [\"Open a: off\"]
"
    ));
}

// @spec VIEW-035, VIEW-034, VIEW-112
#[test]
fn a_view_under_another_key_starts_again() {
    let rows = "view Below(app_now: Try) {
  if app_now.count != 2 { Opened(\"always\") }
  Opened(\"keyed\") keyed app_now.count
  Titled(\"block\") keyed app_now.count { Words(\"inside\") }
}
view Titled(name: Text, inside: View) {
  state open: Bool = false
  action turn() { open = not open }
  Toggle(label: \"Open {name}\", on: open, press: turn())
  inside
}
view Opened(name: Text) {
  state open: Bool = false
  action turn() { open = not open }
  Toggle(label: \"Open {name}\", on: open, press: turn())
}
";
    counter_passes(&format!(
        "{rows}fn opened(times: Int) -> List<Step> {{
  var steps: List<Step> = [Press(\"Open always\"), Press(\"Open keyed\"), Press(\"Open block\")]
  for _ in 0 until times {{ steps = steps.add(Press(\"More\")) }}
  steps
}}
test doing opened(0) shows [\"Open always: on\", \"Open keyed: on\", \"Open block: on\", \"inside\"]
test doing opened(1) shows [\"Open always: on\", \"Open keyed: off\", \"Open block: off\"]
test doing opened(3) shows [\"Open always: off\"]
"
    ));
}

// Elements

// @spec VIEW-041
#[test]
fn a_label_must_be_given() {
    for (element, rest) in [("Readout", "words: \"a\""), ("Button", "press: more(1)"), ("Toggle", "on: true, press: more(1)"), ("Field", "text: \"a\"")] {
        let found = counter_problems(&format!("view Below(_: Try) {{ {element}({rest}) }}"));
        assert!(found.contains(&format!("{element} needs a value for label")), "{found}");
    }
    let found = counter_problems("view Below(_: Try) { Page { Words(\"a\") } }");
    assert!(found.contains("Page needs 1 value, but got 0"), "{found}");
}

// @spec VIEW-042, VIEW-043
#[test]
fn a_field_keeps_what_is_typed_until_the_view_says_something_else() {
    let fields = "view Below(app_now: Try) {
  Field(label: \"Name\", text: \"Sam{app_now.count}\", enter: Some(more(1)))
  Field(label: \"Still\", text: \"Sam\", enter: Some(more(1)))
}
";
    counter_passes(&format!(
        "{fields}test doing [Type(into: \"Name\", text: \"Ana\")] shows [\"Name: Ana\"]
test doing [Type(into: \"Name\", text: \"Ana\"), Press(\"Lots\")] shows [\"Name: Ana\"]
test doing [Type(into: \"Name\", text: \"Ana\"), Enter(\"Name\")] shows [\"Name: Sam1\"]
test doing [Type(into: \"Still\", text: \"Ana\"), Enter(\"Still\")] shows [\"Still: Ana\", \"Count: 1\"]
"
    ));
    counter_passes(&format!("{DRAFT}test doing [Type(into: \"Note\", text: \"milk\"), Press(\"Add\")] shows [\"milk\", \"Note:\"]\n"));
}

// @spec VIEW-044
#[test]
fn back_runs_what_the_page_says() {
    let page = "view Below(app_now: Try) { if app_now.count > 1000 { Words(\"a\") } }
view Inner(app_now: Try) {
  Page(title: \"Inner\", back: if app_now.count < 2 { Some(more(2)) } else { None }) { Words(\"{app_now.count}\") }
}
";
    let run = |steps: &str, wanted: &str| format!("test {{\n  const screen = system.Screen.mock(steps: {steps})\n  screen.run(Inner)\n  screen.read() == {wanted}\n}}\n");
    counter_passes(&format!("{page}{}", run("[Back]", "[\"Inner\", \"2\"]")));
}

// Running

// @spec VIEW-051, VIEW-057
#[test]
fn an_error_changes_nothing_and_is_shown() {
    counter_passes(&format!(
        "{NOTHING}test doing [Press(\"More\"), Press(\"Lots\")] shows [\"There is no more room.\", \"Count: 1\"]
test {{
  const screen = system.Screen.mock(steps: [Press(\"More\"), Press(\"Lots\")])
  screen.run(Front)
  screen.read().take(1) == [\"There is no more room.\"]
}}
test {{
  const screen = system.Screen.mock(steps: [Press(\"Lots\"), Press(\"More\")])
  screen.run(Front)
  not screen.read().contains(\"There is no more room.\")
}}
"
    ));
}

// @spec VIEW-051, VIEW-108, VIEW-118
#[test]
fn a_draft_stays_when_the_app_refuses_it() {
    let code = "view Below(_: Try) { Drafter(send: fn(words) { more(words.characters.count) }) }
view Drafter(send: fn(Text) -> Action) {
  state draft: Text = \"\"
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = \"\"
    sent
  }
  Field(label: \"Note\", text: draft, change: Some(typed))
  Button(label: \"Add\", press: submit())
}
test doing [Type(into: \"Note\", text: \"abc\"), Press(\"Add\")] shows [\"Count: 3\", \"Note:\"]
test doing [Type(into: \"Note\", text: \"abcdefghijkl\"), Press(\"Add\")] shows [\"Count: 0\", \"Note: abcdefghijkl\", \"There is no more room.\"]
";
    counter_passes(code);
}

// @spec VIEW-052
#[test]
fn a_bug_changes_nothing_and_says_so() {
    let code = "view Below(app_now: Try) {
  Button(label: \"Break\", press: broken(1))
  Words(\"{ten_over(app_now.count)}\")
}
fn ten_over(n: Int) -> Int {
  if n == 2 { bug \"two\" }
  n
}
action broken(by: Int) {
  count += by
  bug \"no\"
}
test doing [Press(\"More\"), Press(\"Break\")] shows [\"That did nothing, because of a mistake in the program.\", \"Count: 1\"]
test doing [Press(\"More\"), Press(\"More\")] shows [\"That did nothing, because of a mistake in the program.\", \"Count: 1\"]
";
    counter_passes(code);
}

// @spec VIEW-053
#[test]
fn a_bug_at_the_start_ends_the_program() {
    let failed = counter_problems("view Below(_: Try) { Words(\"{never()}\") }\nfn never() -> Int { bug \"never\" }\ntest doing [] shows [\"Count: 0\"]\n");
    assert!(failed.contains("this test stopped before it finished") && failed.contains("never"), "{failed}");
}

// @spec VIEW-050, VIEW-054, VIEW-057, VIEW-114
#[test]
fn a_screen_starts_from_and_saves_the_app() {
    counter_passes(&format!(
        "{DRAFT}error Lost \"It could not be saved.\"
fn kept(now: Try, files: system.Files) fails FileError, Lost {{
  if now.count == 3 {{ fail Lost }}
  try files.write_text(name: \"count\", text: \"{{now.count}} {{now.notes.count}}\")
}}
fn after(files: system.Files, screen: system.Screen) -> Text fails NoSuchFile, FileError {{
  screen.run(Front, start: Try(count: 1), save: fn(now) {{ try kept(now, files) }})
  const saved = try files.read_text(\"count\")
  const top = screen.read().take(2).join(\", \")
  \"{{saved}} {{top}}\"
}}
test after(files: system.Files.mock([:]), screen: system.Screen.mock(steps: [])) fails NoSuchFile
test after(files: system.Files.mock([:]), screen: system.Screen.mock(steps: [Press(\"More\")])) == \"2 0 Counter, Count: 2\"
test after(files: system.Files.mock([:]), screen: system.Screen.mock(steps: [Press(\"More\"), Press(\"More\")])) == \"2 0 It could not be saved., Counter\"
test after(files: system.Files.mock([:]), screen: system.Screen.mock(steps: [Type(into: \"Note\", text: \"a\")])) fails NoSuchFile
test after(files: system.Files.mock([:]), screen: system.Screen.mock(steps: [Type(into: \"Note\", text: \"a\"), Enter(\"Note\")])) == \"1 1 Counter, Count: 1\"
"
    ));
}

// @spec VIEW-055, VIEW-054
#[test]
fn run_needs_a_view_of_the_whole_app() {
    let of = |given: &str| counter_problems(&format!("{NOTHING}view Other(n: Int) {{ Words(\"{{n}}\") }}\nfn go(screen: system.Screen) {{ screen.run({given}) }}"));
    has(&of("Other"), "28: run needs a view that takes the app for show, and Other is not one");
    has(&of("Front(Try())"), "28: run needs a view that takes the app for show, and Front(Try()) is not one");
    has(&problems("view Other(n: Int) { Words(\"{n}\") }\nfn go(screen: system.Screen) { screen.run(Other) }"), "4: run needs an app, and this file has a module");
}

// Tests

// @spec VIEW-073
#[test]
fn a_step_names_one_element() {
    let of = |steps: &str| counter_problems(&format!("view Below(_: Try) {{\n  Button(label: \"Same\", press: more(1))\n  Button(label: \"Same\", press: more(2))\n  Field(label: \"Name\", text: \"\")\n}}\ntest doing [{steps}] shows [\"Counter\"]"));
    let none = of("Press(\"Less\")");
    assert!(none.contains("nothing here called Less can be pressed. The screen has: More, Lots, Same, Same, Name"), "{none}");
    let two = of("Press(\"Same\")");
    assert!(two.contains("2 things here called Same can be pressed. The screen has: More, Lots, Same, Same, Name"), "{two}");
    let other = of("Press(\"Name\")");
    assert!(other.contains("nothing here called Name can be pressed"), "{other}");
    let field = of("Type(into: \"More\", text: \"a\")");
    assert!(field.contains("no field here is called More"), "{field}");
    let back = of("Back");
    assert!(back.contains("nothing here can go back"), "{back}");
}

// @spec VIEW-076
#[test]
fn doing_needs_a_main_with_a_screen() {
    has(&problems("test doing [] shows [\"a\"]"), "3: doing needs a main to run");
    has(&problems("fn main(terminal: system.Terminal) { terminal.print(\"a\") }\ntest doing [] shows [\"a\"]"), "4: doing needs a main that asks for a Screen");
}

// Files, links, keys and addresses

/// A screen whose list says what reached the program.
const HEARD: &str = "app Try \"Try something.\"
  state said: List<Text> = []

action say(words: Text) { said = said.add(words) }

action take(files: List<Given>) {
  for file in files { said = said.add(\"{file.name} {file.kind} {file.bytes.count}\") }
}

view Said(app_now: Try) {
  for at, words in app_now.said keyed at { Words(words) }
}

const notes = Given(name: \"a.txt\", kind: \"text/plain\", bytes: \"hello\".bytes)

fn main(screen: system.Screen) { screen.run(Front, opened: fn(address) { say(\"at {address}\") }) }

";

// @spec LOOK-047, LAYER-014, LAYER-015, LAYER-017, LAYER-018
#[test]
fn steps_give_files_press_links_and_keys_and_open_addresses() {
    whole_file_passes(&format!("{HEARD}view Front(app_now: Try) {{
  Page(title: \"All\") {{
    Prose(parts: [Plain(\"Read \"), Link(words: \"the terms\", press: say(\"terms\")), Styled(words: \" now\", look: [Weight(Bold)])])
    Picker(label: \"Choose\", given: fn(files) {{ take(files) }})
    Landing(label: \"Files\", given: Some(fn(files) {{ take(files) }})) {{ Words(\"Drop here\") }}
    Button(label: \"Copy\", press: say(\"copied\"), copies: Some(\"text\"))
    Shortcut(label: \"Undo\", keys: [CommandKey, Character(\"z\")], press: say(\"undone\"))
    Said(app_now)
  }}
}}

test doing [Press(\"the terms\")] shows [\"All\", \"Read the terms now\", \"the terms\", \"Choose\", \"Files\", \"Drop here\", \"Copy\", \"terms\"]
test doing [Give(label: \"Choose\", files: [notes])] shows [\"a.txt text/plain 5\"]
test doing [Give(label: \"Files\", files: [notes, notes])] shows [\"a.txt text/plain 5\", \"a.txt text/plain 5\"]
test doing [Press(\"Copy\"), Press(\"Undo\"), Open(\"/x\")] shows [\"copied\", \"undone\", \"at /x\"]
"));
    let twice = whole_file_problems(&format!("{HEARD}view Front(app_now: Try) {{
  Page(title: \"All\") {{
    Shortcut(label: \"One\", keys: [CommandKey, Character(\"z\")], press: say(\"a\"))
    Shortcut(label: \"Two\", keys: [Character(\"z\"), CommandKey], press: say(\"b\"))
    Button(label: \"Copy\", press: say(\"copied\"))
    Said(app_now)
  }}
}}

test doing [Press(\"Copy\")] shows [\"copied\"]
"));
    assert!(twice.contains("the shortcuts One and Two have the same keys"), "{twice}");
    let nowhere = whole_file_problems(&format!("{HEARD}view Front(app_now: Try) {{ Page(title: \"All\") {{ Said(app_now) }} }}

test doing [Give(label: \"Choose\", files: [notes])] shows [\"All\"]
"));
    assert!(nowhere.contains("nothing here called Choose takes files"), "{nowhere}");
}

// @spec LAYER-016
#[test]
fn nothing_reads_the_clipboard() {
    let library = include_str!("../src/library/screens.lid").to_lowercase() + &include_str!("../src/library/core.lid").to_lowercase();
    assert!(!library.contains("clipboard") && !library.contains("pasted"));
}

// What is worked out again

/// A counter beside a view that takes long to work out, given this.
fn beside_slow(given: &str) -> String {
    format!("{COUNTER}view Below(app_now: Try) {{ Slow({given}) }}

view Slow(from: Int) {{
  Words(\"slow {{long(from)}}\")
}}

fn long(from: Int) -> Int {{
  var sum = from
  for at in 1 to 60000000 {{ sum = (sum + at).bit_and(1023) }}
  sum
}}

test doing [{}] shows [\"Count: 9\"]
", "Press(\"More\"), ".repeat(9).trim_end_matches(", "))
}

// @spec VIEW-088
#[test]
fn a_view_with_the_same_inputs_is_not_worked_out_again() {
    let took = |given: &str| {
        let from = std::time::Instant::now();
        let ran = Folder::with("try.lid", beside_slow(given)).lidra(&["test", "try.lid", "--limit", "60.seconds"]);
        assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
        from.elapsed()
    };
    // The runtime is built with the first program of a new tool, which is not timed.
    assert_eq!(Folder::with("try.lid", format!("{TOP}fn one() -> Int {{ 1 }}\ntest one() == 1\n")).lidra(&["test", "try.lid"]).code, 0);
    let nothing = took("if app_now.count > 100 { 1 } else { 0 }");
    let again = took("app_now.count");
    assert!(again > nothing + nothing / 4, "{again:?} when it changes, {nothing:?} when it does not");
}

// @spec VIEW-088, VIEW-089
#[test]
fn what_is_kept_is_what_would_be_shown() {
    counter_passes("view Below(app_now: Try) {
  const first = app_now.notes.first() else \"none\"
  Holder(send: fn(words) { note(\"{first} {words}\") })
  Holder(send: note)
  Plainly(\"same\")
  if app_now.count > 1 { Plainly(\"more\") }
  Shaky(app_now.count)
}

view Holder(send: fn(Text) -> Action) {
  state open: Bool = false
  action turn() { open = not open }
  Button(label: if open { \"Close\" } else { \"Open\" }, press: turn())
  if open { Inner(send) }
}

view Inner(send: fn(Text) -> Action) {
  state times: Int = 0
  action go() -> Action {
    times += 1
    send(\"sent {times}\")
  }
  Button(label: \"Send {times}\", press: go())
}

view Plainly(words: Text) { Words(words) }

view Shaky(count: Int) {
  if count == 3 { Words(shaken(count)) } else { Words(\"steady {count}\") }
}

fn shaken(count: Int) -> Text {
  if count == 3 { bug \"three\" }
  \"\"
}

test {
  const seen = Front(Try(count: 0, notes: [])).read()
  seen.contains(\"Open\") and seen.contains(\"same\")
}
test doing [Press(\"More\"), Press(\"More\")] shows [\"Count: 2\", \"same\", \"more\", \"steady 2\"]
test doing [Press(\"More\"), Press(\"More\"), Press(\"More\")] shows [\"Count: 2\", \"same\", \"more\", \"steady 2\"]
");
}

// What a view remembers

// @spec VIEW-101
#[test]
fn what_a_view_remembers_comes_first() {
    has(&problems("view Hello() {\n  Words(\"a\")\n  state open: Bool = false\n}"), "5: a view's state goes at the top of the view, before what it shows");
    has(&problems("view Hello() {\n  const n = 1\n  action turn() { n }\n  Words(\"{n}\")\n}"), "5: a view's action goes at the top of the view, after its states");
    has(&problems("view Hello() {\n  if true {\n    state open: Bool = false\n    Words(\"a\")\n  }\n}"), "5: a view's state goes at the top of the view, before what it shows");
    has(&problems("view Hello() {\n  action turn() { open = true }\n  state open: Bool = false\n  Words(\"a\")\n}"), "5: a view's state goes at the top of the view, before what it shows");
}

// @spec VIEW-102
#[test]
fn a_views_state_is_data_known_while_building() {
    let of = |state: &str| problems(&format!("view Hello(name: Text) {{\n  state {state}\n  action turn() {{ kept = kept }}\n  Words(name)\n}}"));
    has(&of("kept: View = Words(\"a\")"), "4: a state holds only data, and a View is not data");
    let found = of("kept: Text = name");
    has(&found, "4: a state's starting value is known while building, so it cannot use name, which the view is given");
    has(&found, "  try: state kept: Option<Text> = None, and show kept else name");
}

// @spec VIEW-103
#[test]
fn what_a_view_remembers_has_its_own_names() {
    has(&problems("view Hello(name: Text) {\n  state name: Text = \"\"\n  Words(name)\n}"), "4: there is already an input called name here");
    has(&problems("view Hello() {\n  state open: Bool = false\n  state open: Bool = true\n  Words(\"{open}\")\n}"), "5: there is already a state called open here");
    has(&problems("view Hello() {\n  state open: Bool = false\n  action open() { open = true }\n  Words(\"a\")\n}"), "5: there is already a state called open here");
    has(&problems("fn turn() -> Int { 1 }\nview Hello() {\n  state open: Bool = false\n  action turn() { open = true }\n  Words(\"a\")\n}"), "6: there is already a function called turn");
}

// @spec VIEW-104
#[test]
fn a_views_action_reads_its_inputs() {
    counter_passes(
        "type Pair {
  left: Int
  right: Int
}
view Below(app_now: Try) { Pairs(step: app_now.count + 2) }
view Pairs(step: Int) {
  state pair: Pair = Pair(left: 0, right: 0)
  state seen: List<Int> = []
  action move(times: Int) {
    for _ in 1 to times { pair.left += step }
    if pair.left > 5 { return }
    seen = seen.add(pair.left)
    pair.right = seen.count
  }
  Button(label: \"Move\", press: move(2))
  Readout(label: \"Pair\", words: \"{pair.left} {pair.right}\")
}
test doing [Press(\"Move\")] shows [\"Pair: 4 1\"]
test doing [Press(\"Move\"), Press(\"Move\")] shows [\"Pair: 8 1\"]
test doing [Press(\"More\"), Press(\"Move\")] shows [\"Pair: 6 0\"]
",
    );
}

// @spec VIEW-105, VIEW-106, VIEW-107
#[test]
fn a_views_action_changes_only_its_view() {
    let of = |action: &str| counter_problems(&format!("view Below(_: Try) {{\n  state open: Bool = false\n  action turn() {{ open = not open }}\n  {action}\n  Toggle(label: \"a\", on: open, press: other())\n}}"));
    has(&of("action other() fails Full { open = true }"), "29: a view's action cannot fail");
    has(&of("action other() { fail Full }"), "29: other gives back Full, but does not list it");
    has(&of("action other() { count = 3 }"), "29: only an action of the app can change count");
    has(&of("action other() -> Int { 3 }"), "29: a view's action gives back an Action or an Option<Action>, and nothing else");
    has(&of("action other() -> Action { turn() }"), "29: other cannot give back turn, an action of its own view. Call a function from both");
    has(&of("action other(files: system.Files) { open = true }"), "29: an action holds only data, and a system.Files is not data");
}

// @spec VIEW-106, VIEW-108
#[test]
fn a_views_action_may_give_back_an_action() {
    counter_passes(
        "view Below(_: Try) { Steps(tell: more) }
view Steps(tell: fn(Int) -> Action) {
  state taken: Int = 0
  action step() -> Option<Action> {
    taken += 1
    if taken == 2 { Some(tell(taken)) } else { None }
  }
  action jump() -> Action {
    if taken == 0 { return tell(5) }
    more(1)
  }
  Button(label: \"Step\", press: step())
  Button(label: \"Jump\", press: jump())
  Readout(label: \"Taken\", words: \"{taken}\")
}
test doing [Press(\"Step\")] shows [\"Taken: 1\", \"Count: 0\"]
test doing [Press(\"Step\"), Press(\"Step\")] shows [\"Taken: 2\", \"Count: 2\"]
test doing [Press(\"Jump\")] shows [\"Count: 5\"]
test doing [Press(\"Step\"), Press(\"Jump\")] shows [\"Count: 1\"]
",
    );
}

// @spec VIEW-108, VIEW-109
#[test]
fn an_action_can_go_up_through_several_views() {
    counter_passes(
        "view Below(_: Try) { Outer(tell: note) }
view Outer(tell: fn(Text) -> Action) {
  state last: Text = \"none\"
  action heard(words: Text) -> Action {
    last = words
    tell(\"told {words}\")
  }
  Readout(label: \"Last\", words: last)
  Row { Inner(tell: heard) }
}
view Inner(tell: fn(Text) -> Action) {
  state times: Int = 0
  action say() -> Action {
    times += 1
    tell(\"{times}\")
  }
  Button(label: \"Say\", press: say())
}
test doing [Press(\"Say\"), Press(\"Say\")] shows [\"Last: 2\", \"told 1\", \"told 2\"]
",
    );
}

// @spec VIEW-110, VIEW-111
#[test]
fn what_a_view_remembers_is_its_own() {
    let view = "view Below(_: Try) {\n  state open: Bool = false\n  action turn() { open = not open }\n  Toggle(label: \"a\", on: open, press: turn())\n}\n";
    has(&counter_problems(&format!("{view}fn a() -> Bool {{ open }}")), "31: nothing here is called open");
    has(&counter_problems(&format!("{view}view Other() {{ Button(label: \"a\", press: turn()) }}")), "31: there is no function called turn");
    has(&counter_problems("view Below(_: Try) {\n  state open: Bool = false\n  open = true\n  Words(\"{open}\")\n}"), "28: only an action of Below can change open");
    counter_passes("view Below(_: Try) {\n  state extra: Int = 4\n  action turn(by: Int) { extra += by }\n  Words([1, 2].map(fn(n) { \"{n + extra}\" }).join(\" \"))\n  Row { Button(label: \"Go\", press: turn(3)) }\n}\ntest doing [Press(\"Go\")] shows [\"8 9\"]");
}

// @spec VIEW-115
#[test]
fn intent_lists_what_each_view_remembers() {
    let folder = Folder::with("try.lid", format!("{COUNTER}{DRAFT}"));
    let ran = folder.lidra(&["intent", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    for line in ["app Try", "  state count: Int", "  action more(by: Int)", "view Drafter", "  state draft: Text", "  action typed(letters: Text)", "  action submit() gives back an action of the app"] {
        has(&ran.out, line);
    }
}

// @spec VIEW-045
#[test]
fn intent_lists_what_elements_keep_themselves() {
    let of = |code: &str| {
        let folder = Folder::with("try.lid", format!("{TOP}{code}"));
        folder.lidra(&["intent", "try.lid"]).out
    };
    let out = of("view Both() {\n  Scroll { Words(\"a\") }\n  Field(label: \"b\", text: \"\")\n  Field(label: \"c\", text: \"\")\n}\n");
    has(&out, "Field keeps its own text and cursor");
    has(&out, "Scroll keeps its own place");
    assert_eq!(out.matches("Field keeps").count(), 1, "{out}");
    assert!(!of("view One() { Words(\"a\") }\n").contains("keeps its own"));
}

// @spec DATA-004
#[test]
fn the_place_says_which_case_is_meant() {
    let code = "type Lamp = On | Dim\ntype Tap = On | Closed\nfn lit(lamp: Lamp) -> Bool { lamp == On }\n";
    holds(code, &["lit(On)", "not lit(Dim)"]);
    // A program's own names come before the library's.
    holds("type Way = Back | Quiet\nfn a(way: Way) -> Way { way }\n", &["a(Back) == Back"]);
    has(&problems(&format!("{code}test On == On")), "6: On is a case of Lamp and of Tap");
}
