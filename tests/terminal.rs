//! Views drawn in rows of characters: docs/intent/terminal.

mod common;
use common::*;

/// An app with a list of notes, where `ON` stands for what follows its name.
const NOTES: &str = "app TryON \"Try something.\"
  state notes: List<Text> = []

action note(words: Text) { notes = notes.add(words) }

";
const MAIN: &str = "fn main(screen: system.Screen) { screen.run(Front) }\n";

fn notes(on: &str, below: &str) -> String {
    format!("{}{below}{MAIN}", NOTES.replace("ON", on))
}
const PLAIN: &str = "view Front(_: Try) { Words(\"Hi\") }\n";

// Choosing where it runs

// @spec TERM-001
#[test]
fn an_app_lists_the_layers_it_works_on() {
    for on in ["", " on page", " on terminal", " on terminal, page", " on page, terminal"] {
        whole_file_passes(&notes(on, PLAIN));
    }
    let wrong = |on: &str| whole_file_problems(&notes(on, PLAIN));
    has(&wrong(" on paper"), "1: there is no layer called paper. An app runs on page, terminal, window, phone or native window");
    has(&wrong(" on lines"), "1: there is no layer called lines. An app runs on page, terminal, window, phone or native window");
    has(&wrong(" on page, page"), "1: page is already in this list");
    has(&wrong(" on"), "1: expected the name of a layer, but found \"Try something.\"");
    has(&whole_file_problems("module Try on page \"Try.\"\n\nconst a = 1\n"), "1: a module has no screen, so only an app says on and its layers");
}

// @spec TERM-001
#[test]
fn the_layers_stand_in_the_layout() {
    let folder = Folder::with("try.lid", notes(" on   terminal ,page", PLAIN));
    assert_eq!(folder.lidra(&["check", "try.lid"]).code, 0);
    let laid = std::fs::read_to_string(folder.0.join("try.lid")).unwrap();
    assert!(laid.contains("app Try on terminal, page \"Try something.\"\n"), "{laid}");
}

// @spec TERM-002
#[test]
fn a_listed_layer_can_show_all_that_the_app_uses() {
    let film = "view Front(_: Try) {
  Video(label: \"Film\", from: At(\"https://example.com/a.mp4\"), playing: false, at: 0.seconds, volume: 1, captions: None, tell: heard)
}
action heard(event: Played) { if event is Ended { notes = notes.add(\"over\") } }
";
    has(&whole_file_problems(&notes(" on page, terminal", film)), "7: Video cannot be shown on terminal, which this app says it runs on");
    whole_file_passes(&notes("", film));
    let blurred = "view Front(_: Try) { Words(\"Hi\", look: [Blur(2), Fill(Panel)]) }\n";
    whole_file_passes(&notes(" on terminal", blurred));
}

/// The app, built, in a folder of its own.
fn app_on(on: &str) -> Folder {
    let main = "(screen: system.Screen, terminal: system.Terminal, settings: system.Settings) {\n  if settings.words.is_empty() { terminal.print(\"ran\") } else { screen.run(Front) }\n}";
    let folder = Folder::with("try.lid", notes(on, PLAIN).replace("(screen: system.Screen) { screen.run(Front) }", main));
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    folder
}
/// Runs the built app with no terminal to draw in.
fn run_on(folder: &Folder, layer: Option<&str>) -> Ran {
    let mut command = std::process::Command::new(folder.0.join("try"));
    command.env_remove("LIDRA_ON").stdin(std::process::Stdio::null());
    if let Some(layer) = layer {
        command.env("LIDRA_ON", layer);
    }
    ran(&mut command)
}

// @spec TERM-003, TERM-004, TERM-005
#[test]
fn the_person_picks_among_the_layers_that_the_app_lists() {
    let is = |ran: Ran, code: i32, err: &str| assert_eq!((ran.code, ran.err.as_str()), (code, err));
    let page = app_on(" on page");
    is(run_on(&page, None), 0, "");
    is(run_on(&page, Some("terminal")), 2, "This program does not run on terminal. It runs on page.\n  try: in the app line of the program, write on page, terminal\n");
    is(run_on(&page, Some("lines")), 2, "This program does not run on lines. It runs on page.\n  try: in the app line of the program, write on page, terminal\n");
    let both = app_on(" on page, terminal");
    is(run_on(&both, None), 0, "");
    is(run_on(&both, Some("paper")), 2, "This program does not run on paper. It runs on page, terminal or lines.\n");
}

// @spec TERM-003, TERM-004, TERM-005
#[test]
fn the_first_layer_is_the_one_an_app_opens_on() {
    let none = "This program draws in a terminal, and there is none here.\n";
    let is = |ran: Ran, code: i32, err: &str| assert_eq!((ran.code, ran.err.as_str()), (code, err));
    let folder = app_on(" on terminal, page");
    is(run_on(&folder, None), 2, none);
    is(run_on(&folder, Some("")), 2, none);
    is(run_on(&folder, Some("page")), 0, "");
    is(run_on(&folder, Some("lines")), 0, "");
    is(folder.lidra(&["run", "try.lid", "--on", "page"]), 0, "");
}

// @spec TERM-001, WINDOW-033
#[test]
fn an_app_that_lists_no_layer_is_built_for_a_window_and_a_page() {
    let is = |ran: Ran, code: i32, err: &str| assert_eq!((ran.code, ran.err.as_str()), (code, err));
    let folder = app_on("");
    for layer in [None, Some(""), Some("page"), Some("window")] {
        is(run_on(&folder, layer), 0, "");
    }
    is(run_on(&folder, Some("terminal")), 2, "This program does not run on terminal. It runs on window or page.\n  try: in the app line of the program, write on window, page, terminal\n");
    is(run_on(&folder, Some("paper")), 2, "This program does not run on paper. It runs on window or page.\n");
}

// @spec WINDOW-032
#[test]
fn an_app_that_lists_no_layer_is_run_on_any_that_shows_it() {
    let folder = app_on("");
    let on = |layer: &[&str]| folder.lidra(&[&["run", "try.lid", "--on"], layer].concat());
    let is = |ran: Ran, code: i32, err: &str| assert_eq!((ran.code, ran.err.as_str()), (code, err));
    for layer in ["page", "window", "lines"] {
        is(on(&[layer]), 0, "");
    }
    is(on(&["terminal"]), 2, "This program draws in a terminal, and there is none here.\n");
    is(on(&["paper"]), 2, "This program does not run on paper. It runs on window or page.\n");
    let picks = "action given(files: List<Given>) { notes = notes.add(\"{files.count}\") }\nview Front(_: Try) { Picker(label: \"Hand over\", given: fn(files) { given(files) }) }\n";
    folder.write("try.lid", notes("", picks));
    let refused = on(&["native", "window"]);
    assert!(refused.code == 1 && refused.err.contains("Picker cannot be shown on native window, which --on asks for"), "{}", refused.err);
    let kept = std::fs::read_to_string(folder.0.join("try.lid")).unwrap();
    assert!(kept.contains("app Try \"Try something.\"\n"), "{kept}");
}

// @spec TOOL-007
#[test]
fn the_layer_after_the_file_wins_over_the_one_set() {
    let folder = app_on(" on page, terminal");
    let ran = ran(folder.command().args(["run", "try.lid", "--on", "terminal"]).env("LIDRA_ON", "page"));
    assert_eq!((ran.code, ran.err.as_str()), (2, "This program draws in a terminal, and there is none here.\n"));
}

// @spec TOOL-007
#[test]
fn a_program_with_no_screen_gets_every_word() {
    let folder = Folder::with("try.lid", format!("{TOP}fn main(terminal: system.Terminal, settings: system.Settings) {{ terminal.print(settings.words.join(\" \")) }}\n"));
    assert_eq!(folder.lidra(&["run", "try.lid", "--on", "page"]).out, "--on page\n");
}

// @spec TERM-036, TERM-072
#[test]
fn a_look_can_differ_by_layer() {
    let front = "view Front(_: Try) {
  Words(\"window\", look: [InTerminal([Hidden])])
  Words(\"terminal\", look: [InWindow([Hidden])])
}
";
    whole_file_passes(&notes(" on terminal, page", &format!("{front}test doing [] shows [\"terminal\"]\ntest Front(Try()).read() == [\"terminal\"]\n")));
    whole_file_passes(&notes(" on page, terminal", &format!("{front}test doing [] shows [\"window\"]\ntest Front(Try()).read() == [\"window\"]\n")));
    let shown = "test {
  const screen = system.Screen.mock(MOCK)
  screen.run(Front)
  screen.read() == [\"WORDS\"]
}
";
    let with = |mock: &str, words: &str| shown.replace("MOCK", mock).replace("WORDS", words);
    whole_file_passes(&notes(" on terminal, page", &format!("{front}{}{}", with("", "window"), with("terminal: true", "terminal"))));
}

// @spec TERM-036, LOOK-021
#[test]
fn colors_are_tried_as_on_one_layer_at_a_time() {
    let look = "const tag = [InTerminal([Fill(Tint(light: 0, dark: 0))]), InWindow([Fill(Tint(light: 0xFFFFFF, dark: 0xFFFFFF))]), INK]
view Front(_: Try) { Words(\"Hi\", look: tag) }
";
    whole_file_passes(&notes("", &look.replace("INK", "InTerminal([Inked(Tint(light: 0xFFFFFF, dark: 0xFFFFFF))]), InWindow([Inked(Tint(light: 0, dark: 0))])")));
    has(&whole_file_problems(&notes("", &look.replace("INK", "Inked(Tint(light: 0, dark: 0))"))), "6: words in this look cannot be read well while InTerminal, in light: 0x000000 on 0x000000 is 1 to 1, and they need 4.5");
}

// New elements

// @spec TERM-020, TERM-022
#[test]
fn a_feed_and_a_progress_are_read() {
    let front = "view Front(_: Try) {
  Feed(label: \"Log\") {
    Words(\"one\")
    Words(\"two\")
  }
  Progress(label: \"Copying\", part: Some(0.404))
  Progress(label: \"Waiting\")
  Field(label: \"Say\", text: \"\", lines: 6, offers: [\"/help\", \"/quit\"])
}
";
    whole_file_passes(&notes("", &format!("{front}test Front(Try()).read() == [\"Log\", \"one\", \"two\", \"Copying: 40%\", \"Waiting\", \"Say:\"]\n")));
}

// @spec TERM-042, TERM-043
#[test]
fn keys_that_a_terminal_cannot_send_are_named() {
    let front = |keys: &str| format!("view Front(_: Try) {{\n  Shortcut(label: \"Go\", keys: [{keys}], press: note(\"a\"))\n}}\n");
    let closes = "7: Control and c always close an app in a terminal, so no Shortcut can have them there";
    has(&whole_file_problems(&notes(" on terminal", &front("ControlKey, Character(\"c\")"))), closes);
    whole_file_passes(&notes("", &front("ControlKey, Character(\"c\")")));
    let said = |on: &str, keys: &str| {
        let folder = Folder::with("try.lid", notes(on, &front(keys)));
        folder.lidra(&["check", "try.lid"]).out
    };
    let out = said(" on terminal", "ControlKey, Character(\"i\")");
    assert!(out.contains("Some terminals cannot tell these keys from others: Go (try.lid:"), "{out}");
    for (on, keys) in [("", "ControlKey, Character(\"i\")"), (" on terminal", "ControlKey, Character(\"k\")"), (" on terminal", "Escape"), (" on terminal", "Character(\"i\")")] {
        assert!(!said(on, keys).contains("Some terminals"), "{on} {keys}");
    }
    for keys in ["ShiftKey, EnterKey", "ControlKey, Numbered(1)", "CommandKey, Character(\"k\")", "ControlKey, ShiftKey, Character(\"k\")", "ControlKey, Character(\"1\")"] {
        assert!(said(" on terminal", keys).contains("Some terminals"), "{keys}");
    }
}

// Drawn

/// What `lidra draw` prints for a program, with no spaces at the ends of its lines.
fn drawn(program: &str, columns: u32, rows: u32) -> String {
    let folder = Folder::with("try.lid", program.to_string());
    let done = folder.lidra(&["draw", "try.lid", "--columns", &columns.to_string(), "--rows", &rows.to_string()]);
    assert_eq!((done.code, done.err.as_str()), (0, ""), "{}", done.out);
    done.out.lines().map(|line| line.trim_end().to_string() + "\n").collect::<String>().trim_end().to_string()
}
fn picture(rows: &[&str]) -> String {
    rows.join("\n")
}

// @spec TERM-030, TERM-031, TERM-034, TERM-050, TERM-071
#[test]
fn elements_are_drawn_in_rows_of_characters() {
    let view = "view Front(_: Try) {
  Page(title: \"Gallery 日本語\", back: Some(note(\"back\"))) {
    Row(gap: Large) {
      Column(look: [Edge(paint: Accent, wide: 1), Corner(8), Pad(Small)]) {
        Words(\"Boxed\")
        Words(\"Oh no\", tone: Danger)
      }
      Tile(label: \"Tile\", press: note(\"tile\"), selected: Some(true)) { Words(\"In a tile\") }
      Menu(label: \"More\") { Button(label: \"Copy\", press: note(\"copy\")) }
    }
    Grid(columns: [Fit, Share(1), Exactly(80)], gap: Medium) {
      Words(\"a\")
      Words(\"b\")
      Words(\"c\")
      Words(\"long one\")
      Words(\"e\")
    }
    Prose([Plain(\"Read \"), Link(words: \"the guide\", press: note(\"guide\")), Plain(\" now.\\u{1b}[31m\")])
    Picture(label: \"A cat\", from: At(\"https://example.com/a.png\"))
    Row(gap: Medium) {
      Toggle(label: \"Milk\", on: true, press: note(\"milk\"))
      Toggle(label: \"Tea\", on: false, press: note(\"tea\"))
      Picker(label: \"Open\", given: fn(_) { note(\"open\") })
    }
    Slider(label: \"Volume\", value: 60, most: 100, change: fn(_) { note(\"slid\") })
    Progress(label: \"Copying\", part: Some(0.4))
    Shortcut(label: \"Save\", keys: [ControlKey, Character(\"s\")], press: note(\"saved\"))
  }
}
";
    assert_eq!(drawn(&notes(" on terminal", view), 60, 30), picture(&[
        "  ← Back",
        "  Gallery 日本語",
        "",
        "  ╭─────────╮   ● In a tile     [ More ▾ ]",
        "  │ Boxed   │",
        "  │ ! Oh no │",
        "  ╰─────────╯",
        "",
        "  a         b                                   c",
        "",
        "  long one  e",
        "",
        "  Read the guide now.␛[31m",
        "",
        "  ▧ A cat",
        "",
        "  [x] Milk  [ ] Tea  [ Open … ]",
        "",
        "  Volume ━━━━━━━━━━━━━━━━━━━━━━━━━━●───────────────── 60",
        "",
        "  Copying ━━━━━━━━━━━━━━━━──────────────────────── 40%",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        " Ctrl+S Save",
    ]));
    let narrow = drawn(&notes(" on terminal", view), 24, 60);
    for each in ["Boxed", "! Oh", "In a", "[ More ▾ ]", "b  c", "e", "guide", "Milk", "Tea", "[ Open … ]", "Volume", "Copying"] {
        assert!(narrow.contains(each), "no {each} in:\n{narrow}");
    }
}

/// Runs a test of a program that is expected to give rows, and gives those it gave.
fn mocked(view: &str, steps: &str, columns: u32, rows: u32) -> Vec<String> {
    let program = notes(" on terminal", view)
        + &format!("test {{\n  const screen = system.Screen.mock(steps: {steps}, terminal: true)\n  screen.run(Front)\n  screen.drawn(columns: {columns}, rows: {rows}) == [\"\"]\n}}\n");
    let done = Folder::with("try.lid", program).lidra(&["test", "try.lid"]);
    let said = done.out + &done.err;
    let gave = said.split_once(" gave [\"").unwrap_or_else(|| panic!("no rows in {said}")).1;
    gave.split_once("\"]\n").unwrap().0.split("\", \"").map(|row| row.trim_end().to_string()).collect()
}

// @spec TERM-020, TERM-034, TERM-036, TERM-046, TERM-070, TERM-072
#[test]
fn a_mock_screen_is_drawn_as_it_stands() {
    let view = "view Front(it: Try) {
  state open: Bool = false
  state said: Text = \"\"
  action show() { open = true }
  action hide() { open = false }
  action typed(words: Text) { said = words }
  Page(title: \"Notes\") {
    Feed(label: \"All\", look: [Share(1)]) {
      Words(\"one\")
      for one in it.notes keyed one { Words(one) }
    }
    Progress(label: \"Working\")
    Field(label: \"Say\", text: said, change: Some(typed), lines: 4, offers: [\"/help\", \"/quit\"])
    Row(gap: Small) {
      Button(label: \"Open\", press: show(), tone: Strong)
      Button(label: \"Gone\", press: note(\"gone\"), look: [InTerminal([Hidden])])
      Words(\"Only here\", look: [InWindow([Hidden])])
    }
    if open {
      Sheet(title: \"Sure?\", close: Some(hide())) {
        Words(\"This cannot be undone.\")
        Button(label: \"Yes\", press: hide())
      }
    }
    Shortcut(label: \"Save\", keys: [ControlKey, Character(\"s\")], press: note(\"saved\"))
  }
}
";
    let steps = "[Type(into: \"Say\", text: \"/h\"), Press(\"Open\")]";
    assert_eq!(mocked(view, steps, 50, 18), &[
        "  Notes",
        "",
        "  one",
        "",
        "",
        "",
        "  ╭─ Sure? ────────────────────────────────────╮",
        "  │ This cannot be undone.                     │",
        "  │ [▸Yes◂]                                    │",
        "  ╰──────────────────────────────────[ Close ]─╯",
        "",
        "  ⠋ Working",
        "",
        "  Say",
        "  › /h",
        "",
        "  [ Open ] Only here",
        " Ctrl+S Save",
    ]);
}

// @spec TERM-021, TERM-035, TERM-050
#[test]
fn a_feed_keeps_its_newest_row_in_sight() {
    let view = "view Front(_: Try) {
  Feed(label: \"All\", look: [Height(64)]) {
    for one in 1 to 30 keyed one { Words(\"Row {one}\") }
    Words(\"family 👨‍👩‍👧 e\\u{301} 한국 \\u{202e}back\\u{7}\")
  }
}
";
    assert_eq!(drawn(&notes(" on terminal", view), 30, 8), picture(&[
        "Row 28                       │",
        "Row 29                       │",
        "Row 30                       │",
        "family 👨\u{200d}👩\u{200d}👧 e\u{301} 한국 \u{fffd}back␇      ┃",
    ]));
}

// @spec TERM-070
#[test]
fn a_running_program_is_drawn_between_its_steps() {
    let folder = Folder::with("try.lid", notes(" on terminal", "view Front(it: Try) {
  Words(\"Notes: {it.notes.count}\")
  Button(label: \"More\", press: note(\"x\"))
}
"));
    folder.write("try.tests.lid", "tests for Try

test {
  const screen = system.Screen.mock(terminal: true)
  const run = main.start(screen)
  screen.drawn(columns: 20, rows: 2) == [\"Notes: 0\", \"[ More ]\"]
  run.do(Press(\"More\"))
  screen.drawn(columns: 20, rows: 2) == [\"Notes: 1\", \"[ More ]\"]
}
".to_string());
    let done = folder.lidra(&["test", "try.lid"]);
    assert_eq!(done.code, 0, "{}{}", done.out, done.err);
}

/// Runs a built program in `lines`, typing these.
fn read_as_lines(folder: &Folder, typed: &str) -> String {
    use std::io::Write;
    let mut runs = std::process::Command::new(folder.0.join("try")).current_dir(&folder.0).env("LIDRA_ON", "lines").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    runs.stdin.take().unwrap().write_all(typed.as_bytes()).unwrap();
    let done = runs.wait_with_output().unwrap();
    String::from_utf8(done.stdout).unwrap() + &String::from_utf8(done.stderr).unwrap()
}

// @spec TERM-060, TERM-061, TERM-036, TERM-050
#[test]
fn an_app_can_be_used_in_lines() {
    let folder = Folder::with("try.lid", "app Try on terminal, page \"Try something.\"
  state said: List<Text> = [\"start\"]

action say(words: Text) { said = said.add(words) }

action put(drop: Drop) {
  const onto = drop.onto else \"nothing\"
  said = said.add(\"onto {onto}\")
}

action break_it() { said = [said[9] else bug \"no tenth\"] }

view Front(it: Try) {
  state draft: Text = \"\"
  state open: Bool = false
  state size: Decimal = 5
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const words = draft
    draft = \"\"
    say(words)
  }
  action turn() { open = not open }
  action sized(value: Decimal) { size = value }
  Page(title: \"Desk\") {
    Feed(label: \"Said\") {
      for at, words in it.said keyed at { Words(words) }
    }
    Words(\"Only on a page\", look: [InWindow([]), InTerminal([Hidden])])
    Field(label: \"Say\", text: draft, change: Some(typed), enter: Some(submit()), offers: [\"/help\"])
    Prose([Plain(\"Read \"), Link(words: \"this\", press: say(\"link\"))])
    Slider(label: \"Size\", value: size, most: 10, change: sized)
    Picker(label: \"Hand over\", given: fn(files) { say(files.map(fn(file) { \"{file.name} {file.kind} {file.bytes.count}\" }).join(\" \")) })
    Drag(label: \"Card\", along: Both, drop: put) { Words(\"(card)\") }
    Landing(label: \"Bin\") { Words(\"bin\") }
    Button(label: \"Ask\", press: turn())
    if open {
      Sheet(title: \"Sure?\", close: Some(turn())) { Button(label: \"Yes\", press: say(\"yes\")) }
    }
    Shortcut(label: \"Ask\", keys: [ControlKey, Character(\"a\")], press: turn())
    Shortcut(label: \"Break\", keys: [ControlKey, Character(\"b\")], press: break_it())
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
");
    folder.write("notes.txt", "hello");
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    let first = "Desk\nSaid\nstart\n[1] Say:\nRead this\n[2] this\n[3] Size: 5\n[4] Hand over\n[5] Card\n(card)\nBin\nbin\n[6] Ask\n[7] Break\n";
    assert_eq!(read_as_lines(&folder, ""), first);
    let does = |typed: &str| read_as_lines(&folder, typed).strip_prefix(first).unwrap().to_string();
    assert_eq!(does("1\nhi \u{1b}[2J\n"), "Type the words, or nothing to empty it. It offers /help.\nhi \u{241b}[2J\n");
    assert_eq!(does("2\n3\n11\n3\n7.5\n"), "link\nType a number from 0 to 10.\nThat is not a number from 0 to 10.\nType a number from 0 to 10.\n[3] Size: 7.5\n");
    assert_eq!(does("4\nnotes.txt\n4\nnone.txt\n"), "Type where the file is.\nnotes.txt text/plain 5\nType where the file is.\nThis file could not be read.\n");
    assert_eq!(does("5\nBin\n5\n\n"), "Type the name of what to let it go on.\nonto Bin\nType the name of what to let it go on.\nonto nothing\n");
    assert_eq!(does("6\n8\n9\n"), "Sure?\n[8] Close\n[9] Yes\nGone: Sure?\nGone: [8] Close\nGone: [9] Yes\nType one of the numbers, or nothing to read everything again.\n");
    assert_eq!(does("6\n9\nwhat\n"), "Sure?\n[8] Close\n[9] Yes\nyes\nType one of the numbers, or nothing to read everything again.\n");
    let broke = does("7\n");
    assert!(broke.contains("no tenth"), "{broke}");
    assert_eq!(does("\n"), first);
}

// @spec TERM-053
#[test]
fn a_program_shown_in_lines_cannot_read_them_too() {
    let folder = Folder::with("try.lid", "app Try on terminal \"Try something.\"
  state name: Text = \"\"

action called(words: Text) { name = words }

view Front(it: Try) { Words(\"Name {it.name}\") }

fn main(screen: system.Screen, terminal: system.Terminal) {
  screen.run(Front, jobs: fn(_) { [1] }, work: fn(_, _) { called(terminal.ask(\"Name\") else \"nobody\") })
}
");
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    let mut runs = std::process::Command::new(folder.0.join("try")).env("LIDRA_ON", "lines").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(500));
    drop(runs.stdin.take());
    let done = runs.wait_with_output().unwrap();
    let err = String::from_utf8(done.stderr).unwrap();
    assert!(err.contains("reads a line, but a screen is shown"), "{err}");
}

// @spec TERM-030
#[test]
fn a_packed_picture_is_drawn_in_blocks() {
    let folder = Folder::with("try.lid", "app Try on terminal \"Try something.\"
  state count: Int = 0

import waves from file \"waves.jpg\"

action more() { count += 1 }

view Front(it: Try) {
  Button(label: \"{it.count}\", press: more())
  Picture(label: \"Waves\", from: Packed(waves))
  Picture(label: \"Far\", from: At(\"https://example.com/a.png\"))
}

fn main(screen: system.Screen) { screen.run(Front) }
");
    std::fs::write(folder.0.join("waves.jpg"), include_bytes!("page/waves.jpg")).unwrap();
    let done = folder.lidra(&["draw", "try.lid", "--columns", "20", "--rows", "8"]);
    assert_eq!(done.out.trim_end(), "[ 0 ]\n▀▀▀▀▀▀▀▀\n▀▀▀▀▀▀▀▀\n▀▀▀▀▀▀▀▀\nWaves\n▧ Far", "{}", done.err);
}
