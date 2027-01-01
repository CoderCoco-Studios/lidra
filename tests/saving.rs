//! An app's state as a value, and keeping it somewhere: docs/intent/structure.

mod common;
use common::*;

const LIST: &str = "\
app Try \"Try something.\"
  state items: List<Text> = []
  state edits: Int = 0

error Full(most: Int) \"There is room for {most}.\"
error Empty \"Say something.\"
error NoRoom \"The disk is full.\"

action add(item: Text) fails Full {
  if items.count >= 3 { fail Full(3) }
  items = items.add(item)
  edits += 1
}
action clear() { items = [] }

fn read(line: Text) -> Action fails Empty {
  match line {
    \"clear\" => clear()
    \"\" => fail Empty
    _ => add(line)
  }
}
fn show(all: Try) -> Text {
  const joined = all.items.join(\", \")
  \"{joined} ({all.edits})\"
}
";

fn with(rest: &str) -> String {
    format!("{LIST}{rest}")
}

fn run(rest: &str, typed: &str) -> Ran {
    Folder::with("try.lid", with(rest)).typed(typed)
}

// @spec STR-040
#[test]
fn a_program_has_one_app() {
    let folder = Folder::with("shop.lid", "app Shop \"Sell.\"\n  state n: Int = 0\nimport two from Other\naction up() { n += two }\n");
    folder.write("other.lid", "app Other \"Other.\"\n  state m: Int = 0\nexport const two = 2\naction down() { m -= 1 }\n");
    let ran = folder.lidra(&["intent", "shop.lid"]);
    assert!(ran.err.contains("Other is an app, and nothing is imported from an app"), "{}", ran.err);
    folder.write("other.lid", "module Other \"Other.\"\nimport three from Third\nexport const two = three - 1\n");
    folder.write("third.lid", "app Third \"Other.\"\n  state m: Int = 0\nexport const three = 3\naction down() { m -= 1 }\n");
    let ran = folder.lidra(&["intent", "shop.lid"]);
    assert!(ran.err.contains("a program has one app, and shop.lid already holds it"), "{}", ran.err);
}

// @spec STR-041
#[test]
fn the_apps_name_makes_a_state() {
    whole_file_passes(&with(
        "test show(Try()) == \" (0)\"
test show(Try(items: [\"a\"])) == \"a (0)\"
test show(Try(items: [\"a\"], edits: 4)) == \"a (4)\"
test {
  const items = [\"a\", \"b\"]
  Try(items).items.count == 2
}
test Try() == Try(items: [], edits: 0)
",
    ));
    let wrong = |test: &str| whole_file_problems(&with(&format!("test show(Try({test})) == \"\"\n")));
    has(&wrong("item: []"), "27: Try has no value called item");
    has(&wrong("edits: \"a\""), "27: Try needs an Int for edits, but got a Text");
}

// @spec STR-042
#[test]
fn after_gives_the_state_an_action_leaves() {
    whole_file_passes(&with(
        "test Try().after(add(\"a\")).items == [\"a\"]
test Try(items: [\"a\", \"b\", \"c\"]).after(add(\"d\")) fails Full(3)
test {
  const before = Try(items: [\"a\"])
  const now = before.after(add(\"b\")).after(add(\"c\"))
  before.items == [\"a\"] and now.items == [\"a\", \"b\", \"c\"] and now.edits == 2
}
fn once(all: Try, line: Text) -> Try fails Full, Empty { try all.after(read(line)) }
test once(all: Try(items: [\"a\"]), line: \"clear\").items.is_empty()
test once(all: Try(), line: \"\") fails Empty
",
    ));
    assert_eq!(run("fn run(t: system.Terminal) fails Full { t.print(show(try Try().after(add(\"x\")))) }

fn main(t: system.Terminal) exits 1 {
  match run(t) {
    Full as problem => system.exit(1, saying: problem.message)
  }
}\n", "").out, "x (1)\n");
}

// @spec STR-043
#[test]
fn after_can_fail_as_any_action_can() {
    let found = whole_file_problems(&with("fn cleared(all: Try) -> Try { all.after(clear()) }\n"));
    has(&found, "27: all.after(clear()) can fail with Full, and cleared does not list it");
    has(&whole_file_problems(&with("test Try().after(3).edits == 0\n")), "27: after needs an Action, but got an Int");
}

const SAVING: &str = "\
fn main(terminal: system.Terminal) {
  terminal.run(
    read,
    show,
    start: Try(items: [\"old\"], edits: 7),
    save: fn(all) {
      terminal.print(\"saving {all.items.count}\")
      if all.items.count == 3 { fail NoRoom }
    },
  )
}
";

// @spec STR-044
#[test]
fn run_begins_with_the_state_it_is_given() {
    let ran = run("fn main(terminal: system.Terminal) { terminal.run(read, show, start: Try(items: [\"old\"], edits: 7)) }\n", "new\n");
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("old, new (8)\n", ""));
}

// @spec STR-045, STR-046
#[test]
fn a_change_that_cannot_be_saved_is_not_made() {
    let ran = run(SAVING, "new\nmore\nclear\n");
    assert_eq!(ran.out, "saving 2\nold, new (8)\nsaving 3\nThe disk is full.\nsaving 0\n (8)\n");
    assert_eq!(ran.err, "");
}

// @spec STR-045
#[test]
fn nothing_is_saved_when_an_action_fails() {
    let ran = run(
        "fn main(terminal: system.Terminal) {
  terminal.run(
    read,
    show,
    start: Try(items: [\"a\", \"b\", \"c\"]),
    save: fn(_) { terminal.print(\"saving\") },
  )
}
",
        "new\n\n",
    );
    assert_eq!(ran.out, "There is room for 3.\n");
}

// @spec STR-046, ERR-022
#[test]
fn a_bug_while_saving_undoes_the_action() {
    let ran = run(
        "fn main(terminal: system.Terminal) {
  terminal.run(
    read,
    show,
    save: fn(all) { if all.edits == 1 { bug \"no\" } },
  )
}
",
        "a\nclear\n",
    );
    assert_eq!(ran.out, " (0)\n");
    assert!(ran.err.starts_with("try.lid:31:"), "{}", ran.err);
}

// @spec STR-044, STR-045
#[test]
fn start_and_save_have_to_fit() {
    let wrong = |given: &str| whole_file_problems(&with(&format!("fn main(t: system.Terminal) {{ t.run(read, show, {given}) }}\n")));
    has(&wrong("start: 3"), "27: run needs the app for start, but got an Int");
    has(&wrong("save: 3"), "27: run needs a function that takes the app and gives nothing for save, and 3 is not one");
}
