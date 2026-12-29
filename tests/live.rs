//! Views in a real terminal, which tmux stands in for: docs/intent/terminal.
#![cfg(unix)]

mod common;
use common::*;
use std::process::Command;
use std::time::{Duration, Instant};

/// Sums up how the terminal is set. A Mac notes there that typed letters wait, which is no setting.
const STATE: &str = "stty -a | sed 's/-*pendin//' | md5sum";

/// A terminal of its own, with a shell in it whose prompt is `$ `.
struct Terminal(String);
impl Terminal {
    fn new(folder: &Folder, columns: u32, rows: u32) -> Terminal {
        let name = folder.0.file_name().unwrap().to_string_lossy().into_owned();
        let it = Terminal(name);
        let (columns, rows) = (columns.to_string(), rows.to_string());
        let shell = format!("cd '{}'; PS1='$ ' BASH_SILENCE_DEPRECATION_WARNING=1 exec env -u COLORTERM bash --norc", folder.0.display());
        it.tmux(&["-f", "/dev/null", "new", "-d", "-s", "t", "-x", &columns, "-y", &rows, &shell]);
        it.shows("$");
        it
    }
    fn tmux(&self, words: &[&str]) -> String {
        let done = Command::new("tmux").args(["-L", &self.0]).args(words).env("TERM", "xterm-256color").env_remove("NO_COLOR").env_remove("COLORTERM").output().expect("tmux is needed for these tests");
        assert!(done.status.success(), "tmux {words:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    }
    /// Presses keys by tmux's names for them, such as `Enter`, `C-c` or `abc`.
    fn keys(&self, keys: &[&str]) {
        self.tmux(&[&["send-keys", "-t", "t"], keys].concat());
    }
    /// Types a command and presses Enter.
    fn runs(&self, line: &str) {
        self.tmux(&["send-keys", "-t", "t", "-l", line]);
        self.keys(&["Enter"]);
    }
    /// Sends bytes as a terminal would, such as those of a mouse.
    fn sends(&self, bytes: &str) {
        let all: Vec<String> = bytes.bytes().map(|byte| format!("{byte:02x}")).collect();
        self.keys(&[&["-H"][..], &all.iter().map(String::as_str).collect::<Vec<_>>()].concat());
    }
    fn mouse(&self, what: u32, x: usize, y: usize, down: bool) {
        self.sends(&format!("\x1b[<{what};{};{}{}", x + 1, y + 1, if down { 'M' } else { 'm' }));
    }
    fn click(&self, x: usize, y: usize) {
        self.mouse(0, x, y, true);
        self.mouse(0, x, y, false);
    }
    fn rows(&self) -> Vec<String> {
        self.tmux(&["capture-pane", "-p", "-t", "t"]).lines().map(|row| row.trim_end().to_string()).collect()
    }
    fn all(&self) -> String {
        self.rows().join("\n").trim_end().to_string()
    }
    /// The screen with the codes that color it.
    fn colored(&self) -> String {
        self.tmux(&["capture-pane", "-p", "-e", "-t", "t"])
    }
    /// Waits until the screen fits, or five seconds have passed.
    fn until(&self, what: &str, fits: impl Fn(&str) -> bool) -> String {
        let start = Instant::now();
        loop {
            let all = self.all();
            if fits(&all) {
                return all;
            }
            assert!(start.elapsed() < Duration::from_secs(5), "no {what} in:\n{all}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fn shows(&self, words: &str) -> String {
        self.until(words, |all| all.contains(words))
    }
    /// Where these words are on the screen.
    fn find(&self, words: &str) -> (usize, usize) {
        let all = self.shows(words);
        let (y, row) = all.lines().enumerate().find(|(_, row)| row.contains(words)).unwrap();
        (row[..row.find(words).unwrap()].chars().count(), y)
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = Command::new("tmux").args(["-L", &self.0, "kill-server"]).output();
    }
}

fn built(program: &str) -> Folder {
    let folder = Folder::with("try.lid", program);
    let done = folder.lidra(&["build", "try.lid"]);
    assert_eq!(done.code, 0, "{}{}", done.out, done.err);
    folder
}

/// An app with a feed, two boxes to type in and a sheet.
const CHAT: &str = "goal Try \"Try something.\"

app Try for Try on terminal, page
  state rows: Int = 3
  state sent: List<Text> = []

action more() { rows += 5 }

action send(words: Text) { sent = sent.add(words) }

view Front(it: Try) {
  state draft: Text = \"\"
  state open: Bool = false
  state size: Decimal = 5
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const words = draft
    draft = \"\"
    send(words)
  }
  action show() { open = true }
  action hide() { open = false }
  action sized(value: Decimal) { size = value }
  Page(title: \"Chat\") {
    Feed(label: \"Rows\", look: [Share(1)]) {
      for at in 1 to it.rows keyed at { Words(\"Row {at}\") }
      for at, words in it.sent keyed at { Words(\"> {words}\") }
    }
    Field(
      label: \"Say\",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
      lines: 3,
      offers: if draft.starts_with(\"/\") { [\"/help\", \"/quit\"] } else { [] },
    )
    Row(gap: Medium) {
      Hint(\"Adds five rows\") { Button(label: \"More\", press: more()) }
      Button(label: \"Ask\", press: show())
      Slider(label: \"Size\", value: size, most: 10, change: sized)
    }
    if open {
      Sheet(title: \"Sure?\", close: Some(hide())) { Button(label: \"Yes\", press: send(\"yes\")) }
    }
    Shortcut(label: \"More\", keys: [ControlKey, Character(\"o\")], press: more())
    Shortcut(label: \"Letter\", keys: [Character(\"x\")], press: send(\"letter\"))
  }
}

fn main(screen: Screen, terminal: Terminal) {
  terminal.print(\"before\")
  screen.run(Front)
  terminal.print(\"after\")
}
";

// @spec TERM-010, TERM-011, TERM-040, TERM-041, TERM-046, TERM-052
#[test]
fn a_page_takes_the_window_and_gives_it_back() {
    let folder = built(CHAT);
    let t = Terminal::new(&folder, 60, 20);
    t.runs("echo here; ./try");
    let all = t.shows("Row 3");
    assert!(!all.contains("here") && all.starts_with("  Chat\n"), "{all}");
    assert!(all.ends_with(" Ctrl+O More   x Letter"), "{all}");
    t.keys(&["hix", "Enter"]);
    t.shows("  > hix");
    t.keys(&["Tab"]);
    t.shows(" Adds five rows");
    t.keys(&["x"]);
    t.shows("  > letter");
    t.keys(&["Tab", "Enter"]);
    t.shows("[▸Yes◂]");
    t.keys(&["Enter"]);
    t.shows("  > yes");
    t.keys(&["Escape"]);
    t.until("open sheet", |all| !all.contains("Sure?"));
    t.keys(&["Tab", "Left", "Left"]);
    t.until("3", |all| all.contains("━ 3") || all.contains("─ 3"));
    t.keys(&["C-c"]);
    t.until("the prompt", |all| all.ends_with('$'));
    let printed = t.all();
    assert_eq!(printed, "$ echo here; ./try\nhere\nbefore\nRow 1\nRow 2\nRow 3\n> hix\n> letter\n> yes\nafter\n$");
}

// @spec TERM-012, TERM-013, TERM-014
#[test]
fn without_a_page_only_the_rows_it_needs_are_drawn() {
    let folder = built("goal Try \"Try something.\"

app Try for Try on terminal
  state rows: Int = 1

action more() { rows += 1 }

action many() { rows += 20 }

action few() { rows = 1 }

view Front(it: Try) {
  Words(\"Rows: {it.rows}\")
  for at in 1 to it.rows keyed at { Words(\"Row {at}\") }
  Button(label: \"More\", press: more())
  Button(label: \"Many\", press: many())
  Button(label: \"Few\", press: few())
}

fn main(screen: Screen) { screen.run(Front) }
");
    let t = Terminal::new(&folder, 40, 12);
    t.runs("echo here; ./try");
    t.shows("[ Few ]");
    assert_eq!(t.all(), "$ echo here; ./try\nhere\nRows: 1\nRow 1\n[ More ]\n[ Many ]\n[ Few ]");
    t.keys(&["Tab", "Enter", "Enter"]);
    t.shows("Rows: 3");
    assert_eq!(t.all(), "$ echo here; ./try\nhere\nRows: 3\nRow 1\nRow 2\nRow 3\n[▸More◂]\n[ Many ]\n[ Few ]");
    t.keys(&["Tab", "Enter"]);
    t.until("the whole window", |all| all.starts_with("Rows: 23\nRow 1\n"));
    t.keys(&["Tab", "Enter"]);
    t.shows("Rows: 1\n");
    assert_eq!(t.all(), "$ echo here; ./try\nhere\nRows: 1\nRow 1\n[ More ]\n[ Many ]\n[▸Few◂]");
    t.keys(&["C-c"]);
    t.until("the prompt", |all| all.ends_with('$'));
    assert_eq!(t.all(), "$ echo here; ./try\nhere\nRows: 1\nRow 1\n[ More ]\n[ Many ]\n[▸Few◂]\n$");
}

// @spec TERM-014, TERM-021, TERM-040
#[test]
fn a_feed_keeps_its_place_while_a_person_reads() {
    let folder = built(CHAT);
    let t = Terminal::new(&folder, 60, 16);
    t.runs("./try");
    t.shows("Row 3");
    t.keys(&["C-o", "C-o", "C-o"]);
    t.shows("Row 18");
    t.keys(&["PageUp", "PageUp", "PageUp"]);
    t.shows("Row 1 ");
    t.keys(&["C-o"]);
    let all = t.shows("↓ 5 new");
    assert!(all.contains("Row 1 ") && !all.contains("Row 23"), "{all}");
    let (x, y) = t.find("↓ 5 new");
    t.click(x, y);
    t.shows("Row 23");
    t.tmux(&["resize-window", "-t", "t", "-x", "30", "-y", "12"]);
    let all = t.until("the new size", |all| all.lines().count() == 12 && all.contains("Row 23"));
    assert!(all.lines().all(|row| row.chars().count() <= 30), "{all}");
    t.keys(&["C-f"]);
    t.shows("Find:");
    t.keys(&["row 2", "Enter", "Enter", "Enter", "Enter"]);
    t.shows("Row 2 ");
    t.keys(&["Escape"]);
    t.until("the shortcuts", |all| all.contains("Ctrl+O"));
}

// @spec TERM-023, TERM-040, TERM-044
#[test]
fn a_field_is_edited_with_keys() {
    let folder = built(CHAT);
    let t = Terminal::new(&folder, 60, 20);
    t.runs("./try");
    t.shows("▸");
    t.keys(&["one two", "C-w", "three", "Home", "a ", "End", "BSpace", "Left", "Left", "X", "Delete"]);
    t.shows("▸ a one thXe");
    t.keys(&["C-u", "C-k", "first", "C-j", "second", "Up", "End", "!"]);
    t.shows("  ▸ first!\n    second");
    t.keys(&["Enter"]);
    t.shows("  > first!\n  second");
    t.keys(&["/"]);
    t.shows("    /help\n    /quit");
    t.keys(&["Down", "Down"]);
    t.shows("  ▸ /quit");
    t.keys(&["Enter"]);
    t.shows("  ▸ /quit");
    t.keys(&["Enter"]);
    t.shows("  > /quit");
    t.sends("\x1b[200~pasted\r\nlines\x1b[201~");
    t.shows("  ▸ pasted\n    lines");
    t.sends("\x1b[13u");
    t.shows("  > pasted\n  lines");
    t.sends("a\x1b[13;2ub\x1b\r");
    t.shows("  ▸ a\n    b\n");
}

// @spec VIEW-042, TERM-040
#[test]
fn a_field_is_cleared_however_fast_a_person_types() {
    let folder = built(CHAT);
    let t = Terminal::new(&folder, 60, 20);
    t.runs("./try");
    t.shows("▸");
    for words in ["rain", "sun", "wind"] {
        t.keys(&[words, "Enter"]);
        let all = t.shows(&format!("  > {words}"));
        assert!(!all.contains("> rainsun"), "{all}");
    }
    t.until("an empty field", |all| all.lines().any(|row| row == "  ▸"));
}

// @spec TERM-045
#[test]
fn the_mouse_presses_scrolls_and_copies() {
    let folder = built(CHAT);
    let t = Terminal::new(&folder, 60, 16);
    t.tmux(&["set", "-s", "set-clipboard", "on"]);
    t.runs("./try");
    t.shows("Row 3");
    let (x, y) = t.find("[ More ]");
    t.click(x + 2, y);
    t.click(x + 2, y);
    t.shows("Row 13");
    for _ in 0..6 {
        t.mouse(64, 5, 4, true);
    }
    let (x, y) = t.find("Row 2 ");
    t.mouse(0, x, y, true);
    t.mouse(32, x + 3, y + 1, true);
    t.mouse(32, x + 4, y + 1, true);
    t.mouse(0, x + 4, y + 1, false);
    let start = Instant::now();
    while Command::new("tmux").args(["-L", &t.0, "show-buffer"]).output().unwrap().stdout != b"Row 2\nRow 3" {
        assert!(start.elapsed() < Duration::from_secs(5), "{:?}", Command::new("tmux").args(["-L", &t.0, "show-buffer"]).output());
        std::thread::sleep(Duration::from_millis(20));
    }
    let (x, y) = t.find("●");
    t.mouse(0, x, y, true);
    t.mouse(32, 59, y, true);
    t.mouse(0, 59, y, false);
    t.until("10", |all| all.contains("━● 10") || all.contains("●  10"));
    let (x, y) = t.find("[ Ask ]");
    t.click(x + 1, y);
    let (x, y) = t.find("Close");
    t.click(x, y);
    t.until("the sheet gone", |all| !all.contains("Sure?"));
}

// @spec TERM-051, TERM-052, TERM-054
#[test]
fn the_terminal_is_always_put_back() {
    let folder = built(&CHAT.replace("  screen.run(Front)\n", "  screen.run(Front, jobs: fn(_) { [1] }, work: fn(_, _) {
    terminal.print(\"held\")
    terminal.complain(\"also held\")
    more()
  })\n"));
    // A name of its own, so the signals below reach no other test's program.
    std::fs::rename(folder.0.join("try"), folder.0.join("mine")).unwrap();
    let t = Terminal::new(&folder, 60, 20);
    let state = format!("{STATE}; ");
    t.runs(&format!("clear; {state} ./mine; {state} echo done"));
    let all = t.shows("Row 8");
    assert!(!all.contains("held"), "{all}");
    t.keys(&["C-z"]);
    t.shows("Stopped");
    t.runs("clear; fg");
    t.shows("Row 8");
    t.keys(&["typed"]);
    t.shows("▸ typed");
    let ends = |all: &str| {
        let sums: Vec<&str> = all.lines().filter(|line| line.ends_with(" -")).collect();
        assert!(all.contains("held\nalso held\n") && all.matches("held").count() == 2, "{all}");
        assert_eq!(sums.first(), sums.last(), "{all}");
    };
    t.keys(&["C-c"]);
    ends(&t.shows("after"));
    for signal in ["TERM", "HUP", "SEGV"] {
        t.runs(&format!("clear; {state} ./mine; {state} echo done"));
        t.shows("Row 8");
        assert!(Command::new("pkill").args([&format!("-{signal}"), "-f", "^./mine$"]).status().unwrap().success());
        let all = t.shows("\ndone");
        assert_eq!(all.lines().filter(|line| line.ends_with(" -")).collect::<std::collections::BTreeSet<_>>().len(), 1, "{all}");
        ends(&all);
    }
}

/// An app with things to choose, carry and hand over.
const DESK: &str = "goal Try \"Try something.\"

app Try for Try on terminal
  state said: List<Text> = [\"start\"]

action say(words: Text) { said = said.add(words) }

action put(drop: Drop) {
  const onto = drop.onto else \"nothing\"
  said = said.add(\"onto {onto}\")
}

view Front(it: Try) {
  Page(title: \"Desk\") {
    Words(it.said.join(\", \"))
    Row(gap: Medium) {
      Menu(label: \"Pick\") {
        Button(label: \"First\", press: say(\"first\"))
        Button(label: \"Second\", press: say(\"second\"))
      }
      Picker(label: \"Open\", given: fn(files) { say(files.map(fn(file) { \"{file.name} {file.kind} {file.bytes.count}\" }).join(\" \")) })
      Drag(label: \"Card\", along: Both, drop: put) { Words(\"(card)\") }
      Landing(label: \"Bin\") { Words(\"  bin  \") }
    }
    Grid(columns: [Fit, Fit], gap: Small) {
      for name in [\"a\", \"b\", \"c\", \"d\"] keyed name { Button(label: name, press: say(name)) }
    }
    Words(\"Accent\", look: [Inked(Accent)])
    Button(label: \"Copy\", press: say(\"copied\"), copies: Some(\"the words\"))
  }
}

fn main(screen: Screen) { screen.run(Front) }
";

// @spec TERM-030, TERM-032
#[test]
fn a_field_is_a_filled_box_once_the_background_is_known() {
    let folder = built(CHAT);
    let t = Terminal::new(&folder, 60, 20);
    t.runs("./try");
    t.shows("Say");
    let filled = |t: &Terminal| t.colored().lines().any(|row| row.contains("▸") && row.contains("[48;5;"));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!filled(&t), "{:?}", t.colored());
    t.sends("\x1b]11;rgb:0000/0000/0000\x07");
    let start = Instant::now();
    while !filled(&t) {
        assert!(start.elapsed() < Duration::from_secs(5), "{:?}", t.colored());
        std::thread::sleep(Duration::from_millis(20));
    }
}

// @spec TERM-030, TERM-040, LAYER-014, LAYER-015, MOVE-029
#[test]
fn everything_is_reached_with_keys() {
    let folder = built(DESK);
    folder.write("notes.txt", "hello");
    let t = Terminal::new(&folder, 70, 24);
    t.tmux(&["set", "-s", "set-clipboard", "on"]);
    t.runs("./try");
    t.shows("start");
    t.keys(&["Tab", "Enter"]);
    t.shows("[▸First◂]");
    t.keys(&["Down", "Enter"]);
    t.shows("start, second");
    t.until("closed menu", |all| !all.contains("First"));
    t.keys(&["Tab", "Enter"]);
    t.shows("▸ notes.txt");
    t.keys(&["try.l"]);
    t.shows("Find: try.l");
    t.until("one file", |all| all.contains("▸ try.lid") && !all.contains("notes"));
    t.keys(&["C-h", "BSpace", "BSpace", "BSpace", "BSpace", "note", "Enter"]);
    t.shows("second, notes.txt text/plain 5");
    t.keys(&["Tab", "Enter", "Right", "Right", "Right", "Right", "Right", "Right", "Right", "Right", "Enter"]);
    t.shows("onto Bin");
    t.shows("(card)    bin");
    t.keys(&["Enter", "Right", "Escape"]);
    t.keys(&["Tab", "Right", "Down", "Enter"]);
    t.shows("onto Bin, d");
    t.keys(&["Left", "Enter", "Tab", "Tab", "Enter"]);
    t.shows("d, c, copied");
    assert_eq!(t.tmux(&["show-buffer"]), "the words");
}

// @spec TERM-032, TERM-033, TERM-034
#[test]
fn colors_go_by_the_terminal() {
    let folder = built(DESK);
    let t = Terminal::new(&folder, 70, 24);
    let ink = |t: &Terminal| {
        t.shows("Accent");
        std::thread::sleep(Duration::from_millis(300));
        let all = t.colored();
        let row = all.lines().find(|row| row.contains("Accent")).unwrap();
        row.split("Accent").next().unwrap().trim().to_string()
    };
    t.runs("./try");
    let unknown = ink(&t);
    t.sends("\x1b]11;rgb:ffff/ffff/ffff\x1b\\");
    let light = ink(&t);
    t.sends("\x1b]11;rgb:0000/0000/0000\x07");
    let dark = ink(&t);
    assert!(!unknown.contains("[38") && light.contains("[38;5;") && dark.contains("[38;5;") && light != dark, "{unknown:?} {light:?} {dark:?}");
    t.keys(&["C-c"]);
    t.shows("$ ");
    t.runs("clear; COLORTERM=truecolor ./try");
    ink(&t);
    t.sends("\x1b]11;rgb:0000/0000/0000\x07");
    let full = ink(&t);
    assert!(full.contains("38;2;"), "{full:?} {}", t.all());
    t.keys(&["C-c"]);
    t.until("the prompt", |all| all.ends_with('$'));
    t.runs("clear; NO_COLOR=1 ./try");
    t.until("the app", |all| all.starts_with("  Desk"));
    t.keys(&["Tab"]);
    t.shows("[▸Pick ▾◂]");
    let all = t.colored();
    assert!(!all.contains("[38") && !all.contains("[48") && !all.contains("[3"), "{all:?}");
}

// @spec TERM-037
#[test]
fn only_what_changed_is_sent_and_at_once() {
    let folder = built(CHAT);
    let t = Terminal::new(&folder, 60, 20);
    t.runs("./try");
    t.shows("Row 3");
    t.tmux(&["pipe-pane", "-O", "-t", "t", &format!("cat > '{}'", folder.0.join("sent").display())]);
    t.keys(&["z"]);
    t.shows("▸ z");
    std::thread::sleep(Duration::from_millis(200));
    let sent = std::fs::read_to_string(folder.0.join("sent")).unwrap();
    assert!(sent.starts_with("\x1b[?2026h") && sent.ends_with("\x1b[?2026l") && sent.contains('z') && !sent.contains("Row"), "{sent:?}");
    assert!(sent.len() < 300, "{sent:?}");
}

// @spec TERM-051, TERM-053
#[test]
fn a_bug_leaves_the_terminal_as_it_was() {
    let folder = built("goal Try \"Try something.\"

app Try for Try on terminal
  state count: Int = 0

action more() { count += 1 }

view Front(it: Try) {
  Page(title: \"Bugs\") {
    Words(\"Count {it.count}\")
    Button(label: \"More\", press: more())
  }
}

fn main(screen: Screen, terminal: Terminal) {
  screen.run(
    Front,
    jobs: fn(now) { [1, 2].filter(fn(job) { now.count == 1 and job == 1 }) },
    work: fn(_, _) {
      const typed = terminal.ask(\"Name\")
      terminal.print(typed else \"nobody\")
      more()
    },
  )
}
");
    let t = Terminal::new(&folder, 70, 14);
    t.runs(&format!("{STATE}; ./try; {STATE}; echo done"));
    t.shows("Count 0");
    t.keys(&["Tab", "Enter"]);
    t.shows("Count 1");
    t.keys(&["C-c"]);
    let all = t.shows("\ndone");
    assert!(all.contains("reads a line, but a screen is shown in this terminal"), "{all}");
    assert_eq!(all.lines().filter(|line| line.ends_with(" -")).collect::<std::collections::BTreeSet<_>>().len(), 1, "{all}");
}

// @spec PLACE-022, PLACE-023, PLACE-025, PLACE-026
#[test]
fn a_popup_opens_and_closes_by_keys_and_mouse() {
    let folder = built(
        "goal Try \"Try something.\"

app Try for Try on terminal
  state open: Bool = false
  state said: Text = \"nothing\"

action flip() { open = not open }
action hide() { open = false }
action say(words: Text) { said = words }

view Days() {
  Column {
    Button(label: \"Mon\", press: say(\"mon\"))
    Button(label: \"Tue\", press: say(\"tue\"))
  }
}
view Front(it: Try) {
  Page(title: \"Trip\") {
    Words(\"said {it.said}\")
    Popup(shows: Days(), open: it.open, close: hide()) { Button(label: \"Pick\", press: flip()) }
    Words(\"a line\")
    Words(\"a line\")
    Button(label: \"Other\", press: say(\"other\"))
    for at in 1 to 30 keyed at { Words(\"row {at}\") }
  }
}
fn main(screen: Screen) { screen.run(Front) }
",
    );
    let t = Terminal::new(&folder, 50, 16);
    t.runs("./try");
    t.shows("said nothing");
    t.keys(&["Tab", "Enter"]);
    t.shows("Mon");
    t.shows("[▸Pick◂]");
    t.keys(&["Tab", "Tab", "Enter"]);
    t.shows("said tue");
    t.shows("[▸Tue◂]");
    t.keys(&["Escape"]);
    t.until("closed popup", |all| !all.contains("Tue"));
    t.shows("[▸Pick◂]");
    // The mouse: the block's own button, a press inside, and one outside.
    let press = |words: &str| {
        let (x, y) = t.find(words);
        t.click(x, y);
    };
    press("Pick");
    t.shows("Mon");
    press("Mon");
    t.shows("said mon");
    press("Pick");
    t.until("closed popup", |all| !all.contains("Tue"));
    press("Pick");
    t.shows("Mon");
    press("said mon");
    t.until("closed popup", |all| !all.contains("Tue"));
    // It goes along when the page scrolls, and out of sight with its block.
    press("Pick");
    t.shows("Mon");
    let (x, y) = t.find("row 1");
    for _ in 0..4 {
        t.mouse(65, x, y, true);
    }
    t.until("the popup to go", |all| !all.contains("Mon") && !all.contains("Pick"));
    for _ in 0..4 {
        t.mouse(64, x, y, true);
    }
    t.shows("Mon");
}

// @spec PICK-002, PICK-006
#[test]
fn tabs_choices_days_and_secrets_work_in_a_terminal() {
    let folder = Folder::with("task.lid", include_str!("pickers/task.lid").replace(" on page, terminal, window", " on terminal").replace("fn main(screen: Screen) { screen.run(Front) }", "view Whole(app_now: Task) {
  Page(title: \"Task\") { Front(app_now) }
}

fn main(screen: Screen) { screen.run(Whole) }"));
    folder.write("red.png", include_bytes!("page/red.png"));
    let done = folder.lidra(&["build", "task.lid"]);
    assert_eq!(done.code, 0, "{}{}", done.out, done.err);
    let it = Terminal::new(&folder, 60, 16);
    it.runs("./task");
    it.shows("Repeat: Never");
    // A choice opens as a menu.
    let (x, y) = it.find("Repeat: Never");
    it.click(x, y);
    let (x, y) = it.find("Daily");
    it.click(x, y);
    it.until("a closed menu", |all| all.contains("Repeat: Daily") && !all.contains("Never"));
    // A day is typed, and one that is none is said to be so.
    let (x, y) = it.find("Due");
    it.click(x, y);
    it.keys(&["-l", "2026-13-01"]);
    it.keys(&["Enter"]);
    it.shows("\"2026-13-01\" is not a day such as 2026-12-26.");
    it.keys(&["C-u"]);
    it.keys(&["-l", "2026-12-26"]);
    it.keys(&["Enter"]);
    it.until("no complaint", |all| all.contains("2026-12-26") && !all.contains("is not a day"));
    // Each letter of a secret is a dot, and the program has the letters.
    let (x, y) = it.find("Account");
    it.click(x, y);
    let (x, y) = it.find("Password");
    it.click(x, y);
    it.keys(&["-l", "tülip"]);
    it.shows("•••••");
    it.keys(&["Enter"]);
    it.shows("tülip");
    // The day that was given is there again.
    let (x, y) = it.find("Tasks");
    it.click(x, y);
    it.shows("2026-12-26");
}
