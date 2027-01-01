//! What a program does to the world: docs/intent/outside.

mod common;
use common::*;
use std::fs;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Builds a program from what follows `TOP`, and gives its folder.
fn built(code: &str) -> Folder {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let ran = folder.lidra(&["build", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{code}");
    folder
}

fn program(folder: &Folder) -> Command {
    let mut command = Command::new(folder.0.join("try"));
    command.current_dir(&folder.0).stdin(Stdio::null());
    command
}

/// What a program prints when it runs well.
fn said(folder: &Folder) -> String {
    let ran = ran(&mut program(folder));
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    ran.out
}

// ---- Files ----

/// The same work on real files and on mock ones.
const WORK: &str = r#"fn work(files: system.Files) -> Text fails NoSuchFile, FileError {
  try files.make_folder("a/b")
  try files.make_folder("a/b")
  try files.write_text(name: "a/one.txt", text: "hé")
  try files.write_bytes(name: "a/two", bytes: files.read_bytes("a/one.txt").drop(1))
  try with log = files.add_to("a/log") { try log.write("1") }
  try with log = files.add_to("a/log") { try log.write("2") }
  const log = try files.read_text("a/log")
  const first = (try files.list("a")).join(" ")
  const about = try files.about("a/one.txt")
  const kinds = [about.is_folder, (try files.about("a")).is_folder]
  try files.copy(from: "a/one.txt", to: "a/b/three.txt")
  try files.move(from: "a/one.txt", to: "four.txt")
  const there = [try files.exists("a/one.txt"), try files.exists("four.txt"), try files.exists("a")]
  const both = [try files.read_text("four.txt"), try files.read_text("a/b/three.txt")]
  try files.remove("four.txt")
  try files.remove("a/b/three.txt")
  try files.remove("a/b")
  const last = (try files.list("a")).join(" ")
  try files.write_text(name: "a/deep/er/x", text: "x")
  try files.inside("a").remove_all("deep")
  const none = (try files.list("a")).join(" ")
  Json.write([[log, first, about.size.to_text(), last, none].join(","), both.join(","), Json.write(kinds), Json.write(there)])
}
"#;
const DONE: &str = r#"["12,b log one.txt two,3,log two,log two","hé,hé","[false,true]","[false,true,true]"]"#;

// @spec OUT-020, OUT-022
#[test]
fn works_with_real_files() {
    let folder = built(&format!("{WORK}fn run(t: system.Terminal, files: system.Files) fails NoSuchFile, FileError {{ t.print(try work(files)) }}

fn main(t: system.Terminal, files: system.Files) exits 1 {{
  match run(t, files) {{
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }}
}}\n"));
    assert_eq!(said(&folder), format!("{DONE}\n"));
    assert_eq!(fs::read(folder.0.join("a/two")).unwrap(), &"hé".as_bytes()[1..]);
}

// @spec OUT-020, OUT-022
#[test]
fn works_the_same_with_mock_files() {
    passes(&format!("{WORK}test work(system.Files.mock([:])) == \"{}\"\n", DONE.replace('"', "\\\"")));
}

const EACH: &str = r#"fn main(t: system.Terminal, files: system.Files, clock: system.Clock) {
  tried(t, "read", do: fn() { try files.read_bytes("no") })
  tried(t, "list", do: fn() { try files.list("no") })
  tried(t, "about", do: fn() { try files.about("no") })
  tried(t, "copy", do: fn() { try files.copy(from: "no", to: "b") })
  tried(t, "move", do: fn() { try files.move(from: "no", to: "b") })
  tried(t, "remove", do: fn() { try files.remove("no") })
  tried(t, "remove full", do: fn() { try files.remove("full") })
  tried(t, "remove_all", do: fn() { try files.remove_all("full") })
  tried(t, "remove_all no", do: fn() { try files.inside("full").remove_all("no") })
  tried(t, "list file", do: fn() { try files.list("full/a") })
  tried(t, "read folder", do: fn() { try files.read_bytes("full") })
  tried(t, "copy folder", do: fn() { try files.copy(from: "full", to: "b") })
  tried(t, "folder", do: fn() { try files.make_folder("full/a") })
  tried(t, "text", do: fn() { try files.read_text("bad") })
}
"#;

// @spec OUT-020, OUT-022
#[test]
fn says_what_went_wrong_with_a_file() {
    let work = "fn tried<R>(t: system.Terminal, name: Text, do: fn() -> R fails NoSuchFile, FileError) {
  match do() {
    _ => t.print(\"{name}: well\")
    NoSuchFile => t.print(\"{name}: none\")
    FileError(why) => t.print(\"{name}: {why}\")
  }
}
";
    let folder = built(&format!("{work}{}", EACH.replace(", clock: system.Clock", "").replace("tried(t, \"", "tried(t, name: \"")));
    fs::create_dir(folder.0.join("full")).unwrap();
    folder.write("full/a", "a");
    folder.write("bad", [0xff]);
    let whole = "read: none
list: none
about: none
copy: none
move: none
remove: none
remove full: directory not empty
remove_all: only a Files made by inside or of_app can remove all of a folder
remove_all no: none
list file: not a directory
read folder: is a directory
copy folder: is a directory
folder: not a directory
text: it is not UTF-8 text
";
    let said = said(&folder);
    assert_eq!(said.replace("folder: file exists", "folder: not a directory"), whole);
}

// @spec OUT-021
#[test]
#[cfg(unix)]
fn leaves_the_old_file_or_the_whole_new_one() {
    let folder = built("fn run(files: system.Files) fails FileError { try files.write_text(name: \"a.txt\", text: \"\".padded(to: 3000000, with: \"x\")) }

fn main(files: system.Files) exits 1 {
  match run(files) {
    FileError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    folder.write("a.txt", "old");
    // The system ends the program when it has written this much.
    let ended = Command::new("sh").args(["-c", "ulimit -c 0; ulimit -f 1000; ./try"]).current_dir(&folder.0).output().unwrap();
    assert!(!ended.status.success());
    assert_eq!(fs::read_to_string(folder.0.join("a.txt")).unwrap(), "old");
    #[cfg(unix)]
    {
        use std::os::unix::fs::{symlink, PermissionsExt};
        fs::write(folder.0.join("real.txt"), "old").unwrap();
        fs::set_permissions(folder.0.join("real.txt"), fs::Permissions::from_mode(0o640)).unwrap();
        fs::remove_file(folder.0.join("a.txt")).unwrap();
        symlink("real.txt", folder.0.join("a.txt")).unwrap();
        said(&folder);
        assert!(fs::symlink_metadata(folder.0.join("a.txt")).unwrap().is_symlink());
        let made = fs::metadata(folder.0.join("real.txt")).unwrap();
        assert_eq!((made.len(), made.permissions().mode() & 0o777), (3000000, 0o640));
    }
}

// @spec OUT-023
#[cfg(unix)]
#[test]
fn follows_no_link_out_of_its_folder() {
    let folder = built(
        r#"fn tried<R>(t: system.Terminal, do: fn() -> R fails NoSuchFile, FileError) {
  match do() {
    _ => t.print("well")
    NoSuchFile => t.print("none")
    FileError(why) => t.print(why)
  }
}
fn main(t: system.Terminal, files: system.Files) {
  const only = files.inside("in")
  tried(t, do: fn() { try only.read_bytes("out/secret") })
  tried(t, do: fn() { try only.write_text(name: "out/a/b/new", text: "x") })
  tried(t, do: fn() { try only.make_folder("out/c") })
  tried(t, do: fn() { try only.list("out") })
  tried(t, do: fn() { try only.copy(from: "a", to: "out/a") })
  tried(t, do: fn() { try only.move(from: "out/secret", to: "b") })
  tried(t, do: fn() { try only.remove("../other/secret") })
  tried(t, do: fn() { try only.exists("out/secret") })
  tried(t, do: fn() { try only.remove_all("folder") })
}
"#,
    );
    for name in ["in", "other", "in/folder"] {
        fs::create_dir(folder.0.join(name)).unwrap();
    }
    folder.write("other/secret", "s");
    folder.write("in/a", "a");
    std::os::unix::fs::symlink("../other", folder.0.join("in/out")).unwrap();
    std::os::unix::fs::symlink("../../other", folder.0.join("in/folder/out")).unwrap();
    assert_eq!(said(&folder), format!("{}well\n", "it is outside the folder in\n".repeat(8)));
    assert_eq!(names(&folder.0.join("other")), ["secret"]);
    assert_eq!(names(&folder.0.join("in")), ["a", "out"]);
}

// @spec OUT-024
#[test]
fn keeps_what_an_app_saves_where_the_system_does() {
    let folder = built("fn run(files: system.Files) fails FileError { try files.of_app(\"Try It\").write_text(name: \"a.txt\", text: \"x\") }

fn main(files: system.Files) exits 1 {
  match run(files) {
    FileError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    let ran = ran(program(&folder).env("HOME", &folder.0).env("XDG_DATA_HOME", folder.0.join("data")).env("APPDATA", folder.0.join("data")));
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    let place = if cfg!(target_os = "macos") { "Library/Application Support/Try It/a.txt" } else { "data/Try It/a.txt" };
    assert_eq!(fs::read_to_string(folder.0.join(place)).unwrap(), "x");
    let ran = common::ran(program(&folder).env_remove("HOME").env_remove("XDG_DATA_HOME").env_remove("APPDATA"));
    assert!(ran.code == 1 && ran.err.contains("a.txt could not be used: the system names no folder for what apps save"), "{}", ran.err);
    passes(
        "fn a(files: system.Files) -> Bool fails FileError, NoSuchFile {
  try files.of_app(\"A\").write_text(name: \"a\", text: \"x\")
  (try files.of_app(\"A\").read_text(\"a\")) == \"x\" and not (try files.of_app(\"B\").exists(\"a\")) and not (try files.exists(\"a\"))
}
test a(system.Files.mock([:]))
test system.Files.mock([:]).of_app(\"../x\").exists(\"a\") fails FileError
test system.Files.mock([:]).inside(\"a\").of_app(\"x\").exists(\"a\") fails FileError
",
    );
}

// @spec OUT-061
#[test]
fn mocks_a_full_disk() {
    passes(
        "const why = \"no space left on device\"
fn logged(files: system.Files) fails FileError { try with log = files.add_to(\"a\") { try log.write(\"1\") } }
test system.Files.mock([\"a\": \"x\"], full: true).write_text(name: \"a\", text: \"b\") fails FileError(name: \"a\", why)
test system.Files.mock([\"a\": \"x\"], full: true).write_bytes(name: \"a\", bytes: \"b\".bytes) fails FileError(name: \"a\", why)
test system.Files.mock([\"a\": \"x\"], full: true).copy(from: \"a\", to: \"b\") fails FileError(name: \"b\", why)
test logged(system.Files.mock([\"a\": \"x\"], full: true)) fails FileError(name: \"a\", why)
test system.Files.mock([\"a\": \"x\"], full: true).read_text(\"a\") == \"x\"
",
    );
}

// ---- Settings ----

// @spec OUT-030, OUT-062
#[test]
fn reads_settings() {
    let folder = built(
        r#"fn main(t: system.Terminal, settings: system.Settings) {
  t.print([settings.variable("TRY_IT") else "none", settings.variable("TRY_NOT") else "none", Json.write(settings.system)].join(" "))
}
"#,
    );
    let system = if cfg!(target_os = "macos") { "Mac" } else if cfg!(windows) { "Windows" } else { "Linux" };
    assert_eq!(ran(program(&folder).env("TRY_IT", "yes")).out, format!("yes none \"{system}\"\n"));
    holds(
        "fn made() -> Text { \"\" }",
        &[
            "system.Settings.mock(words: [\"a\"], variables: [\"HOME\": \"/me\"]).variable(\"HOME\") == Some(\"/me\")",
            "system.Settings.mock(words: [\"a\"], variables: [\"HOME\": \"/me\"]).words == [\"a\"]",
            "system.Settings.mock().variable(\"HOME\") == None",
            "system.Settings.mock(system: Windows).system == Windows and system.Settings.mock().system == Linux",
        ],
    );
}

// ---- Chance ----

// @spec OUT-031, OUT-062
#[test]
fn draws_by_chance() {
    let code = r#"fn drawn(random: system.Random) -> Text {
  var counts: Map<Int, Int> = [:]
  for _ in 1 to 60000 {
    const n = random.whole(1 to 6)
    counts[n] = (counts[n] else 0) + 1
  }
  const fair = counts.count == 6 and counts.values().all(fn(count) { count > 9500 and count < 10500 })
  var firsts: Map<Text, Int> = [:]
  for _ in 1 to 6000 {
    const order = random.shuffled(["a", "b", "c"]).join("")
    firsts[order] = (firsts[order] else 0) + 1
  }
  const mixed = firsts.count == 6 and firsts.values().all(fn(count) { count > 800 and count < 1200 })
  const picked = Set(["a", "b"]).contains(random.pick(from: ["a", "b"]) else "")
  const wide = random.whole(-9223372036854775807 to 9223372036854775807)
  const ids = Set([random.id(), random.id(), random.id()])
  const long = long_ones(ids)
  Json.write([fair, mixed, picked, random.bytes(16).count == 16, wide != random.whole(0 until 9223372036854775807), ids.count == 3, long])
}
fn long_ones(ids: Set<Text>) -> Bool {
  for id in ids {
    if id.characters.count != 36 { return false }
  }
  true
}
"#;
    let folder = built(&format!("{code}fn main(t: system.Terminal, random: system.Random) {{ t.print(drawn(random)) }}\n"));
    assert_eq!(said(&folder), "[true,true,true,true,true,true,true]\n");
    passes(&format!(
        "{code}test drawn(system.Random.mock(seed: 1)) == \"[true,true,true,true,true,true,true]\"
fn few(random: system.Random) -> List<Int> {{ [random.whole(1 to 100), random.whole(1 to 100), random.whole(1 to 100)] }}
test few(system.Random.mock(seed: 1)) == few(system.Random.mock(seed: 1)) and few(system.Random.mock(seed: 1)) != few(system.Random.mock(seed: 2))
fn empty() -> List<Int> {{ [] }}
test system.Random.mock(seed: 1).pick(from: empty()) == None
"
    ));
    let ran = Folder::with("try.lid", format!("{TOP}fn main(t: system.Terminal, random: system.Random) {{ t.print(\"{{random.whole(2 to 1)}}\") }}\n")).lidra(&["run", "try.lid"]);
    assert!(ran.err.contains("random.whole(2 to 1) chooses from a range that holds nothing"), "{}", ran.err);
}

// @spec OUT-032
#[test]
fn rolls_dice_that_are_data() {
    holds(
        r#"fn rolls(dice: Dice, count: Int) -> List<Int> {
  var made: List<Int> = []
  var now = dice
  for _ in 1 to count {
    const roll = now.rolled(1 to 6)
    made = made.add(roll.number)
    now = roll.dice
  }
  made
}"#,
        &[
            "rolls(dice: Dice(1), count: 10) == [6, 2, 1, 6, 4, 3, 4, 4, 1, 5]",
            "Set(rolls(dice: Dice(7), count: 100)).count == 6",
            "rolls(dice: Dice(1), count: 10) != rolls(dice: Dice(2), count: 10)",
            "Json.write(Dice(5)) == \"\\{\\\"seed\\\":5\\}\"",
        ],
    );
}

// ---- Other programs ----

const PROGRAMS: &str = r#"fn work(programs: system.Programs) -> Text fails ProgramError {
  const plain = try programs.run("printf", words: ["%s|", "a b", "; rm", "$HOME"])
  const typed = try programs.run("cat", typed: "hello")
  const bad = try programs.run("sh", words: ["-c", "echo no >&2; exit 3"])
  Json.write([plain, typed, bad])
}
"#;
const RAN: &str = r#"[{"code":0,"printed":"a b|; rm|$HOME|","complained":""},{"code":0,"printed":"hello","complained":""},{"code":3,"printed":"","complained":"no\n"}]"#;

// @spec OUT-040
#[cfg(unix)]
#[test]
fn runs_other_programs() {
    let folder = built(&format!("{PROGRAMS}fn run(t: system.Terminal, programs: system.Programs) fails ProgramError {{ t.print(try work(programs)) }}

fn main(t: system.Terminal, programs: system.Programs) exits 1 {{
  match run(t, programs) {{
    ProgramError as problem => system.exit(1, saying: problem.message)
  }}
}}\n"));
    assert_eq!(said(&folder), format!("{RAN}\n"));
    let of = |line: &str| {
        let ran = Folder::with("try.lid", format!("{TOP}fn run(t: system.Terminal, programs: system.Programs) fails ProgramError {{ {line} }}

fn main(t: system.Terminal, programs: system.Programs) exits 1 {{
  match run(t, programs) {{
    ProgramError as problem => system.exit(1, saying: problem.message)
  }}
}}\n")).lidra(&["run", "try.lid"]);
        ran.out + &ran.err
    };
    assert_eq!(of("t.print((try programs.run(\"no-such-one\")).printed)"), "no-such-one could not be run: there is no such program.\n");
    assert_eq!(of("t.print((try programs.run(\"printf\", words: [\"\\\\377\"])).printed)"), "printf could not be run: what it printed is not UTF-8 text.\n");
    // More than a pipe holds, both ways at once.
    assert_eq!(of("t.print((try programs.run(\"cat\", typed: \"\".padded(to: 1000000, with: \"x\"))).printed.bytes.count.to_text())"), "1000000\n");
    // It may end before it has read everything.
    assert_eq!(of("t.print((try programs.run(\"true\", typed: \"\".padded(to: 1000000, with: \"x\"))).code.to_text())"), "0\n");
}

// @spec OUT-040, OUT-062
#[test]
fn mocks_the_programs_it_runs() {
    passes(&format!(
        "{}test work(system.Programs.mock([\"cat\": Ran(code: 0, printed: \"x\", complained: \"\")])) == \"x0\"
test work(system.Programs.mock([:])) fails ProgramError
",
        "fn work(programs: system.Programs) -> Text fails ProgramError {\n  const ran = try programs.run(\"cat\", typed: \"hello\")\n  \"{ran.printed}{ran.code}\"\n}\n"
    ));
}

// @spec OUT-041, OUT-008
#[cfg(unix)]
#[test]
fn reads_what_a_program_prints_as_it_comes() {
    let folder = built(
        r#"fn run(t: system.Terminal, programs: system.Programs) fails ProgramError {
  try with running = programs.start("sh", words: ["-c", "echo $$; echo two; exec sleep 100"]) {
    for at, line in try running.lines() {
      t.print(line)
      if at == 1 { break }
    }
  }
}

fn main(t: system.Terminal, programs: system.Programs) exits 1 {
  match run(t, programs) {
    ProgramError as problem => system.exit(1, saying: problem.message)
  }
}
"#,
    );
    let start = Instant::now();
    let out = said(&folder);
    assert!(out.ends_with("\ntwo\n") && start.elapsed() < Duration::from_secs(20), "{out}");
    let id = out.lines().next().unwrap();
    assert!(!Command::new("kill").args(["-0", id]).stderr(Stdio::null()).status().unwrap().success(), "it still runs");
    let folder = built(
        r#"fn run(t: system.Terminal, programs: system.Programs, clock: system.Clock) fails ProgramError {
  match clock.within(limit: 200.milliseconds, do: fn() { try programs.run("sleep", words: ["100"]) }) {
    _ => t.print("done")
    TooSlow => t.print("too slow")
    ProgramError as problem => fail problem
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
    assert_eq!(said(&folder), "too slow\n");
    assert!(start.elapsed() < Duration::from_secs(20));
}

// @spec OUT-042, OUT-041
#[test]
fn narrows_programs() {
    passes(
        "fn lines(programs: system.Programs) -> List<Text> fails ProgramError {
  var made: List<Text> = []
  try with running = programs.start(\"git\", words: [\"log\"]) {
    for line in try running.lines() { made = made.add(line) }
  }
  made
}
fn one() -> Ran { Ran(code: 0, printed: \"a\\nb\\n\", complained: \"\") }
test lines(system.Programs.mock([\"git log\": one()])) == [\"a\", \"b\"]
test lines(system.Programs.mock([\"git log\": one()]).only(\"git\")) == [\"a\", \"b\"]
test lines(system.Programs.mock([\"git log\": one()]).only(\"ls\")) fails ProgramError(name: \"git\", why: \"only ls may be run here\")
test system.Programs.mock([\"git\": one()]).only(\"ls\").only(\"git\").run(\"git\") fails ProgramError
",
    );
}

// ---- Terminal ----

// @spec OUT-050
#[test]
fn talks_through_the_terminal() {
    let code = r#"fn talk(t: system.Terminal) {
  const name = t.ask("Name? ") else "nobody"
  t.complain("odd")
  var all: List<Text> = [name]
  for line in t.lines() { all = all.add(line) }
  t.print(all.join("|"))
  t.print(t.ask("More? ") else "none")
}
"#;
    let folder = built(&format!("{code}fn main(t: system.Terminal) {{ talk(t) }}\n"));
    folder.write("typed.txt", " Ann \r\ntwo\n\nlast");
    let ran = ran(program(&folder).stdin(fs::File::open(folder.0.join("typed.txt")).unwrap()));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "Name?  Ann |two||last\nMore? none\n", "odd\n"));
    passes(&format!(
        "{code}test {{
  const t = system.Terminal.mock(typed: [\"Ann\", \"two\"])
  talk(t)
  t.printed() == [\"Name? \", \"Ann|two\", \"More? \", \"none\"] and t.complained() == [\"odd\"]
}}
"
    ));
}

// ---- Mock forms ----

// @spec OUT-063
#[test]
fn gives_main_mock_access_in_a_typing_test() {
    let code = r#"app Try "Try something."
  state total: Int = 0

action add(n: Int) { total += n }

fn main(t: system.Terminal, random: system.Random, programs: system.Programs, settings: system.Settings, files: system.Files) {
  t.run(
    read: fn(_) { add(random.whole(5 to 5)) },
    show: fn(it) { "{it.total} {seen(programs)} {settings.words.count} {left(files)}" },
  )
}
fn seen(programs: system.Programs) -> Text {
  match programs.run("true") {
    _ => "ran"
    ProgramError => "none"
  }
}
fn left(files: system.Files) -> Int {
  match files.list("/") {
    names => names.count
    NoSuchFile => 0
    FileError => 0
  }
}
test typing ["a"] shows ["5 none 0 0"]
"#;
    whole_file_passes(code);
}

/// Work on the parts of files, on real files and on mock ones.
const PARTS: &str = r#"fn hex(bytes: Bytes) -> Text { bytes.to_hex() }
fn parts(files: system.Files) -> List<Text> fails NoSuchFile, FileError, AlreadyThere {
  var said: List<Text> = []
  try with file = files.create_new("a/data") {
    try file.write_bytes(Bytes.from_list([80, 75, 3, 4, 255, 0]))
    try file.write("one\r\ntwo\nthree")
    try file.keep()
  }
  try with file = files.open("a/data") {
    said = said.add("{file.place} {file.size}")
    const first = try file.read(4)
    said = said.add("{hex(first)} {file.place}")
    try file.go_to(6)
    for line in try file.lines() {
      said = said.add(line)
      if line == "one" { break }
    }
    said = said.add("{file.place}")
    const some = try file.read(3)
    const rest = try file.read(100)
    const none = try file.read(5)
    said = said.add("{hex(some)} {hex(rest)} {none.count} {file.place}")
    try file.go_to(1000)
    const past = try file.read(1)
    said = said.add("{past.count} {file.place}")
    try file.go_to(0)
    const again = try file.read(1)
    said = said.add(hex(again))
  }
  try with file = files.edit("a/data") {
    const two = try file.read(2)
    try file.write_bytes(Bytes.from_list([9]))
    const next = try file.read(1)
    said = said.add("{hex(two)} {hex(next)} {file.place} {file.size}")
    try file.go_to(6)
    try file.write("ONE")
    for line in try file.lines() { said = said.add("[{line}]") }
    try file.cut(at: 9)
    said = said.add("{file.place} {file.size}")
    try file.go_to(11)
    try file.write_line("!")
    try file.keep()
    said = said.add("{file.place} {file.size}")
    try file.cut(at: 50)
    said = said.add("{file.size}")
  }
  said.add(hex(try files.read_bytes("a/data")))
}
fn told(files: system.Files) -> Text {
  match parts(files) {
    said => said.join("|")
    NoSuchFile(name) => "no {name}"
    FileError(name, why) => "{name}: {why}"
    AlreadyThere(name) => "{name} is there"
  }
}
fn edited(files: system.Files) -> Text {
  match with file = files.edit("none") { "{file.size}" } {
    said => said
    NoSuchFile(name) => "no {name}"
    FileError(why) => why
  }
}
"#;
const PARTS_SAID: &str = "0 20|504b0304 4|one|11|74776f 0a7468726565 0 20|0 1000|50|504b 04 4 20|[]|[two]|[three]|9 9|13 13|13|504b0904ff004f4e450000210a";

// @spec OUT-025, OUT-026, OUT-027, OUT-028, OUT-029
#[test]
fn reads_and_changes_parts_of_a_file() {
    let folder = built(&format!(
        "{PARTS}fn main(terminal: system.Terminal, files: system.Files) {{\n  terminal.print(told(files))\n  terminal.print(told(files))\n  terminal.print(edited(files))\n}}\n"
    ));
    assert_eq!(said(&folder), format!("{PARTS_SAID}\na/data is there\nno none\n"));
    let mocked = format!("{PARTS}test {{\n  const files = system.Files.mock([:])\n  [told(files), told(files), edited(files)] == [\"{PARTS_SAID}\", \"a/data is there\", \"no none\"]\n}}\n");
    let ran = Folder::with("try.lid", format!("{TOP}{mocked}")).lidra(&["test", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
}

// @spec OUT-029
#[test]
fn a_full_disk_stops_a_change() {
    holds(
        "fn change(files: system.Files) -> Int fails NoSuchFile, FileError {\n  try with file = files.edit(\"a\") {\n    try file.write(\"b\")\n    file.place\n  }\n}",
        &["change(system.Files.mock([\"a\": \"xy\"])) == 1", "change(system.Files.mock([\"a\": \"xy\"], full: true)) fails FileError"],
    );
    has(&problems("fn a(files: system.Files) fails NoSuchFile, FileError {\n  try with file = files.open(\"a\") { try file.write(\"b\") }\n}"), "4: a Reader cannot write");
}
