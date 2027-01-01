//! What only Windows does, or does in its own way: docs/intent/systems.
#![cfg(windows)]

mod common;
use common::*;
use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

fn built(program: &str) -> Folder {
    let folder = Folder::with("try.lid", format!("{TOP}{program}"));
    let done = folder.lidra(&["build", "try.lid"]);
    assert_eq!(done.code, 0, "{}{}", done.out, done.err);
    folder
}

/// What a program prints when it runs well.
fn said(folder: &Folder) -> String {
    let ran = ran(Command::new(folder.0.join("try.exe")).current_dir(&folder.0));
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    ran.out
}

const TRIED: &str = "fn tried<R>(t: system.Terminal, do: fn() -> R fails NoSuchFile, FileError) {
  match do() {
    _ => t.print(\"well\")
    NoSuchFile => t.print(\"none\")
    FileError(why) => t.print(why)
  }
}
";

/// A program that prints its words, and then what it is given, as JSON.
fn echo(folder: &Folder) {
    let own = built("fn main(t: system.Terminal, settings: system.Settings){\n  var lines: List<Text> = []\n  for line in t.lines() { lines = lines.add(line) }\n  t.print(Json.write([Json.write(settings.words), lines.join(\"\").bytes.count.to_text()]))\n}\n");
    fs::copy(own.0.join("try.exe"), folder.0.join("echo it.exe")).unwrap();
}

// @spec SYS-013
#[test]
fn each_word_reaches_a_program_as_given() {
    let words = r#"["", "a b", "\"", "a\\", "a b\\", "\\\"", "a\\\\\"b c", "%PATH%", "^&|<>", "héllo ✓", "*", "a\tb", "--x=\"y z\"", "'"]"#;
    let folder = built(&format!(
        "fn run(t: system.Terminal, programs: system.Programs) fails ProgramError {{\n  const words = {words}\n  const ran = try programs.run(\".\\\\echo it.exe\", words, typed: \"\".padded(to: 1000000, with: \"x\"))\n  const same = if ran.printed.trimmed() == Json.write([Json.write(words), \"1000000\"]) {{ \"true\" }} else {{ ran.printed }}\n  t.print(\"{{same}} {{ran.code}} {{ran.complained}}\")\n}}\n\nfn main(t: system.Terminal, programs: system.Programs) exits 1 {{\n  match run(t, programs) {{\n    ProgramError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"
    ));
    echo(&folder);
    assert_eq!(said(&folder), "true 0 \n");
}

// @spec SYS-013
#[test]
fn a_batch_file_gets_only_words_that_are_safe_there() {
    let folder = built(
        r#"fn tried(t: system.Terminal, programs: system.Programs, word: Text) {
  match programs.run(".\\say.bat", words: [word]) {
    ran => t.print("{ran.printed.trimmed()}{ran.complained.trimmed()}")
    ProgramError(why) => t.print(why)
  }
}
fn main(t: system.Terminal, programs: system.Programs) {
  for word in ["plain", "two words", "a&b|c", "%PATH%", "a\"&calc"] { tried(t, programs, word) }
}
"#,
    );
    folder.write("say.bat", "@echo off\r\necho [%1]\r\n");
    let out = said(&folder);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[..3], ["[\"plain\"]", "[\"two words\"]", "[\"a&b|c\"]"]);
    for line in &lines[3..] {
        assert!(line.starts_with("it is a file of commands"), "{out}");
    }
}

// @spec SYS-010, SYS-012
#[test]
fn a_time_limit_ends_the_program_that_was_started() {
    let folder = built(
        r#"fn run(t: system.Terminal, programs: system.Programs, clock: system.Clock) fails ProgramError {
  match clock.within(limit: 500.milliseconds, do: fn() { try programs.run("ping", words: ["-n", "61", "127.0.0.1"]) }) {
    _ => t.print("done")
    TooSlow => t.print("too slow")
    ProgramError as problem => fail problem
  }
  match programs.run("no-such-one") {
    _ => t.print("ran")
    ProgramError(why) => t.print(why)
  }
}

fn main(t: system.Terminal, programs: system.Programs, clock: system.Clock) exits 1 {
  match run(t, programs, clock) {
    ProgramError as problem => system.exit(1, saying: problem.message)
  }
}
"#,
    );
    let start = Instant::now();
    assert_eq!(said(&folder), "too slow\nthere is no such program\n");
    assert!(start.elapsed() < Duration::from_secs(20));
}

// @spec SYS-016
#[test]
fn a_name_that_cannot_exist_gives_an_error() {
    let folder = built(&format!(
        "{TRIED}fn main(t: system.Terminal, files: system.Files) {{\n  for name in [\"a:b\", \"con\", \"nul.txt\", \"a?\", \"b \", \"c.\", \"in/lpt1\", \"con.d/x\"] {{ tried(t, do: fn() {{ try files.write_text(name, text: \"x\") }}) }}\n  tried(t, do: fn() {{ try files.write_text(name: \"console\", text: \"x\") }})\n}}\n"
    ));
    let out = said(&folder);
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines.len() == 9 && lines[8] == "well" && lines[..8].iter().all(|line| line.contains("Windows")), "{out}");
    assert_eq!(names(&folder.0), ["console", "try.exe", "try.lid"]);
}

// @spec SYS-017
#[test]
fn follows_no_link_out_of_its_folder() {
    let folder = built(&format!(
        r#"{TRIED}fn main(t: system.Terminal, files: system.Files) {{
  const only = files.inside("in")
  for out in ["link", "joined"] {{
    tried(t, do: fn() {{ try only.read_bytes("{{out}}/secret") }})
    tried(t, do: fn() {{ try only.write_text(name: "{{out}}/a/b/new", text: "x") }})
    tried(t, do: fn() {{ try only.make_folder("{{out}}/c") }})
    tried(t, do: fn() {{ try only.list(out) }})
    tried(t, do: fn() {{ try only.copy(from: "a", to: "{{out}}/a") }})
    tried(t, do: fn() {{ try only.exists("{{out}}/secret") }})
  }}
  tried(t, do: fn() {{ try only.read_bytes("one") }})
  tried(t, do: fn() {{ try only.read_bytes("..\\other\\secret") }})
  tried(t, do: fn() {{ try only.remove_all("folder") }})
}}
"#
    ));
    for name in ["in", "other", "in/folder"] {
        fs::create_dir(folder.0.join(name)).unwrap();
    }
    folder.write("other/secret", "s");
    folder.write("in/a", "a");
    link("..\\other", folder.0.join("in/link"));
    link("..\\other\\secret", folder.0.join("in/one"));
    for name in ["in\\joined", "in\\folder\\joined"] {
        assert!(Command::new("cmd").current_dir(&folder.0).args(["/d", "/c", "mklink", "/J", name, "other"]).output().unwrap().status.success());
    }
    assert_eq!(said(&folder), format!("{}well\n", "it is outside the folder in\n".repeat(14)));
    assert_eq!(names(&folder.0.join("other")), ["secret"]);
    assert_eq!(names(&folder.0.join("in")), ["a", "joined", "link", "one"]);
}

// @spec SYS-018
#[test]
fn a_path_may_be_long() {
    let folder = built(
        r#"fn run(t: system.Terminal, files: system.Files) fails FileError, NoSuchFile {
  const part = "".padded(to: 100, with: "x")
  const deep = [part, part, part, part].join("/")
  try files.write_text(name: "{deep}/a.txt", text: "far")
  try files.copy(from: "{deep}/a.txt", to: "{deep}/b.txt")
  t.print([try files.read_text("{deep}/b.txt"), (try files.list(deep)).join(" "), if try files.exists("{deep}/c") { "true" } else { "false" }].join(" "))
  try files.inside(".").remove_all(part)
  t.print(if try files.exists(part) { "true" } else { "false" })
}

fn main(t: system.Terminal, files: system.Files) exits 1 {
  match run(t, files) {
    FileError | NoSuchFile as problem => system.exit(1, saying: problem.message)
  }
}
"#,
    );
    assert_eq!(said(&folder), "far a.txt b.txt false\nfalse\n");
}

// @spec SYS-003
#[test]
fn a_program_needs_nothing_that_windows_lacks() {
    let folder = built("fn main(t: system.Terminal, network: system.Network) {\n  match network.get(\"http://127.0.0.1:1/\") {\n    _ => t.print(\"got\")\n    NetworkError => t.print(\"nobody\")\n  }\n}\n");
    // With the system's own folder alone, no DLL of Clang's can be found.
    let system = std::env::var("SystemRoot").unwrap() + "\\System32";
    let ran = ran(Command::new(folder.0.join("try.exe")).env("PATH", system));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "nobody\n", ""));
}

// @spec CALLED-014
#[test]
fn exporting_says_that_it_does_not_work_here_yet() {
    let ran = Folder::with("try.lid", TOP).lidra(&["export", "try.lid", "c"]);
    assert_eq!((ran.code, ran.err.as_str()), (2, "lidra export does not work on Windows yet. It does on Linux.\n"));
}
