//! Views and text in a real console on Windows: docs/intent/systems.
#![cfg(windows)]

mod common;
use common::*;
use std::fs;
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The small program that sees and uses a console from outside.
fn helper(words: &[&str]) -> String {
    static MADE: OnceLock<Folder> = OnceLock::new();
    let folder = MADE.get_or_init(|| {
        let folder = Folder::with("console.c", include_str!("console/console.c"));
        let done = Command::new("clang").current_dir(&folder.0).args(["-municode", "-w", "-static", "console.c", "-o", "console.exe", "-luser32"]).output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        folder
    });
    let done = Command::new(folder.0.join("console.exe")).args(words).output().unwrap();
    assert!(done.status.success(), "console {words:?}: {}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8(done.stdout).unwrap().replace('\r', "")
}

/// A console of its own, with a shell in it whose prompt is `$ `.
struct Console(String);
impl Console {
    fn new(folder: &Folder, columns: u32, rows: u32) -> Console {
        let line = format!("cmd.exe /d /q /k \"cd /d {} & set LIDRA_ON=& set NO_COLOR=& prompt $$$S& cls\"", folder.0.display());
        let it = Console(helper(&["start", "120", "300", &line]).trim().to_string());
        it.shows("$");
        helper(&["size", &it.0, &columns.to_string(), &rows.to_string()]);
        it.runs("cls");
        it
    }
    fn keys(&self, keys: &[&str]) {
        for key in keys {
            helper(&["key", &self.0, key]);
        }
    }
    fn types(&self, letters: &str) {
        helper(&["type", &self.0, letters]);
    }
    fn runs(&self, line: &str) {
        self.types(line);
        self.keys(&["Enter"]);
    }
    fn all(&self) -> String {
        helper(&["see", &self.0]).lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim_end().to_string()
    }
    /// How the console is set, once the shell waits for a line.
    fn modes(&self) -> String {
        helper(&["modes", &self.0])
    }
    fn until(&self, what: &str, fits: impl Fn(&str) -> bool) -> String {
        let start = Instant::now();
        loop {
            let all = self.all();
            if fits(&all) {
                return all;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "no {what} in:\n{all}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fn shows(&self, words: &str) -> String {
        self.until(words, |all| all.contains(words))
    }
}
impl Drop for Console {
    fn drop(&mut self) {
        let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &self.0]).output();
    }
}

fn built(program: &str) -> Folder {
    let folder = Folder::with("try.lid", program);
    let done = folder.lidra(&["build", "try.lid"]);
    assert_eq!(done.code, 0, "{}{}", done.out, done.err);
    folder
}

const APP: &str = "app Try on terminal, page \"Try something.\"
  state many: Int = 0
  state sent: List<Text> = []

action more() { many += 1 }

action send(words: Text) { sent = sent.add(words) }

action fail_it() { many = -1 }

fn shown(n: Int) -> Int {
  if n < 0 { bug \"no such number\" }
  n
}

view Front(it: Try) {
  state draft: Text = \"\"
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const words = draft
    draft = \"\"
    send(words)
  }
  Column {
    Words(\"Pressed {shown(it.many)} times\")
    for at, words in it.sent keyed at { Words(\"> {words}\") }
    Field(label: \"Say\", text: draft, change: Some(typed), enter: Some(submit()))
    Button(label: \"More\", press: more())
    Shortcut(label: \"More\", keys: [ControlKey, Character(\"o\")], press: more())
    Shortcut(label: \"Fail\", keys: [ControlKey, Character(\"b\")], press: fail_it())
  }
}

fn main(screen: system.Screen, terminal: system.Terminal) {
  terminal.print(\"before\")
  screen.run(Front)
  terminal.print(\"after ✓\")
}
";

// @spec SYS-015
#[test]
fn an_app_is_drawn_and_used_in_a_console() {
    let folder = built(APP);
    let console = Console::new(&folder, 60, 20);
    let before = console.modes();
    console.runs("try.exe");
    console.shows("Pressed 0 times");
    console.keys(&["C-o"]);
    console.shows("Pressed 1 times");
    console.types("héllo ✓ 😀");
    console.shows("héllo");
    console.keys(&["Enter"]);
    console.shows("> héllo ✓");
    // Another size draws everything again.
    helper(&["size", &console.0, "40", "16"]);
    console.keys(&["C-o"]);
    console.shows("Pressed 2 times");
    // Ctrl-Z does nothing, as no program can be paused here.
    console.keys(&["C-z", "C-o"]);
    console.shows("Pressed 3 times");
    console.keys(&["C-c"]);
    console.shows("after ✓");
    console.until("the prompt", |all| all.ends_with('$'));
    assert_eq!(console.modes(), before);
    console.runs("echo well");
    console.until("the shell's answer", |all| all.lines().any(|row| row == "well"));
}

// @spec SYS-014, SYS-015
#[test]
fn a_console_is_left_as_it_was_after_a_bug() {
    let folder = built(&APP);
    let console = Console::new(&folder, 60, 20);
    let before = console.modes();
    console.runs("try.exe");
    console.shows("Pressed 0 times");
    console.keys(&["C-b"]);
    // An app goes on after one, and can still be ended.
    console.shows("because of a mistake in the program");
    console.keys(&["C-c"]);
    console.shows("after ✓");
    console.until("the prompt", |all| all.ends_with('$'));
    assert_eq!(console.modes(), before);
}

// @spec SYS-015
#[test]
fn a_console_shows_every_letter_and_gives_them_back() {
    let folder = built("module Try \"Try something.\"\n\nfn main(terminal: system.Terminal) {\n  terminal.print(\"héllo ✓ 世界\")\n  match terminal.ask(\"Say it. \") {\n    Some(line) => terminal.print(\"<{line}> {line.characters.count}\")\n    None => terminal.print(\"none\")\n  }\n}\n");
    let console = Console::new(&folder, 60, 20);
    console.runs("chcp 437 > nul");
    console.runs("try.exe");
    console.shows("Say it.");
    console.runs("naïve ✓");
    console.shows("<naïve ✓> 7");
    console.runs("chcp");
    console.shows("437");
}

// @spec SYS-012, SYS-014
#[test]
fn closing_the_window_ends_the_program_and_what_it_started() {
    let folder = built("module Try \"Try something.\"\n\nfn run(programs: system.Programs, files: system.Files) fails ProgramError, FileError {\n  try files.write_text(name: \"began\", text: \"\")\n  const _ = try programs.run(\"ping\", words: [\"-n\", \"60\", \"127.0.0.1\"])\n}\n\nfn main(programs: system.Programs, files: system.Files) exits 1 {\n  match run(programs, files) {\n    ProgramError | FileError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    fs::rename(folder.0.join("try.exe"), folder.0.join("lidra-close.exe")).unwrap();
    let console = Console::new(&folder, 60, 20);
    console.runs("lidra-close.exe");
    let start = Instant::now();
    while !folder.0.join("began").exists() {
        assert!(start.elapsed() < Duration::from_secs(10), "{}", console.all());
    }
    let there = |name: &str| String::from_utf8_lossy(&Command::new("tasklist").args(["/nh", "/fi", &format!("imagename eq {name}")]).output().unwrap().stdout).contains(name);
    let begins = Instant::now();
    while !there("PING.EXE") {
        assert!(begins.elapsed() < Duration::from_secs(10));
    }
    helper(&["end", &console.0]);
    let ends = Instant::now();
    while there("lidra-close.exe") || there("PING.EXE") {
        assert!(ends.elapsed() < Duration::from_secs(10), "it still runs");
    }
}
