//! Tabs, choices, days and kinds of field, with nothing drawn: docs/intent/pickers.

mod common;
use common::*;

/// An app that uses each of them, and that every test here starts from.
const TASK: &str = include_str!("pickers/task.lid");

/// Checks the app with these tests after it, and gives what the tool said.
fn checked(code: &str) -> Ran {
    let folder = Folder::with("task.lid", code);
    folder.write("red.png", include_bytes!("page/red.png"));
    folder.lidra(&["test", "task.lid"])
}

fn passes_whole(code: &str) {
    let ran = checked(code);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

fn problems_of(from: &str, to: &str, test: &str) -> String {
    checked(&format!("{}\n{test}\n", TASK.replace(from, to))).err
}

// @spec PICK-001, PICK-003, PICK-005
#[test]
fn each_is_read_and_used_by_its_label() {
    passes_whole(&format!(
        "{TASK}
test Front(Task()).read() == [\"Tasks: chosen\", \"Settings\", \"Account\", \"Repeat: Never\", \"Due:\"]
test doing [Press(\"Settings\")] shows [\"Tasks\", \"Settings: chosen\", \"Account\", \"Nothing to set\"]
test doing [Pick(label: \"Repeat\", option: \"Daily\")] shows [\"Repeat: Daily\"]
test doing [Type(into: \"Due\", text: \"2028-02-29\")] shows [\"Due: 2028-02-29\"]
test doing [Press(\"Account\")] shows [\"Account: chosen\", \"Password:\", \"Mail: a@b.example\", \"Entered:\"]
test doing [Press(\"Account\"), Type(into: \"Password\", text: \"tulip\"), Enter(\"Password\")] shows [\"Password: hidden\", \"Mail: a@b.example\", \"Entered: tulip\"]
test Field(label: \"Mail\", text: \"a@b.example\", kind: Email).read() == [\"Mail: a@b.example\"]
"
    ));
}

// @spec PICK-005
#[test]
fn a_step_that_nothing_can_take_says_why() {
    let says = |test: &str, words: &str| {
        let found = problems_of("", "", test);
        assert!(found.contains(words), "{words}\nis not in\n{found}");
    };
    says("test doing [Pick(label: \"Repeat\", option: \"Weekly\")] shows [\"\"]", "Repeat has no option called Weekly. It has: Never, Daily");
    says("test doing [Pick(label: \"Due\", option: \"Daily\")] shows [\"\"]", "no choice here is called Due");
    says("test doing [Type(into: \"Due\", text: \"tomorrow\")] shows [\"\"]", "Due takes a day such as 2026-12-26, and \"tomorrow\" is not one");
    says("test doing [Type(into: \"Repeat\", text: \"Daily\")] shows [\"\"]", "no field here is called Repeat");
    says("test doing [Press(\"Home\")] shows [\"\"]", "The screen has: Tasks, Settings, Account, Repeat, Due");
}

// @spec PHONE-033
#[test]
fn an_app_that_shows_a_secret_begins_afresh() {
    passes_whole(&format!(
        "{TASK}
test doing [Press(\"Settings\"), SetAside] shows [\"Settings: chosen\"]
test doing [Press(\"Account\"), SetAside] shows [\"Tasks: chosen\", \"Repeat: Never\"]
"
    ));
}

// @spec PICK-004
#[test]
fn one_is_always_chosen() {
    let says = |from: &str, to: &str, words: &str| {
        let found = problems_of(from, to, "test doing [] shows [\"Due:\"]");
        assert!(found.contains(words), "{words}\nis not in\n{found}");
        let found = problems_of(from, to, "test Front(Task()).read() == []");
        assert!(found.contains(words), "{words}\nis not in\n{found}");
    };
    says("state repeat: Text = \"Never\"", "state repeat: Text = \"Hourly\"", "Repeat holds \"Hourly\", which is none of its options: Never, Daily");
    says("app_now.place == Settings, press", "app_now.place == Tasks, press", "these tabs are all selected, and one is at a time: Tasks, Settings");
    says("app_now.place == Tasks, press", "false, press", "none of these tabs is selected, and one always is: Tasks, Settings, Account");
}

// @spec PICK-002
#[test]
fn a_terminal_has_them_in_rows_and_in_lines() {
    let folder = Folder::with("task.lid", TASK.replace(" on page, terminal, window", " on terminal"));
    folder.write("red.png", include_bytes!("page/red.png"));
    let drawn = folder.lidra(&["draw", "task.lid", "--columns", "40", "--rows", "6"]);
    let rows: Vec<&str> = drawn.out.trim_end().lines().map(str::trim_end).collect();
    assert_eq!(rows, ["[ Tasks ] [ Settings ] [ Account ]", "", "[ Repeat: Never ▾ ]", "", "Due", "▸"], "{}", drawn.err);

    folder.write("typed.txt", "4\nHourly\n4\nDaily\n5\n2026-02-30\n5\n2026-02-28\n3\n");
    let done = folder.command().args(["run", "task.lid", "--on", "lines"]).stdin(std::fs::File::open(folder.0.join("typed.txt")).unwrap()).output().unwrap();
    let out = String::from_utf8(done.stdout).unwrap();
    for line in ["[1] Tasks: chosen", "[4] Repeat: Never", "Type one of these: Never, Daily.", "That is not one of them.", "[4] Repeat: Daily", "Type a day, such as 2026-12-26.", "That is not a day such as 2026-12-26.", "[5] Due: 2026-02-28", "[3] Account: chosen"] {
        assert!(out.lines().any(|one| one == line), "no {line} in\n{out}{}", String::from_utf8_lossy(&done.stderr));
    }
}
