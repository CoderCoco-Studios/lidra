//! `with`, and files that are read and written piece by piece: docs/intent/flow, "Cleaning up".

mod common;
use common::*;

/// Runs a `main` with a terminal and files, in a folder that holds `notes.txt`.
fn run(code: &str) -> (Folder, Ran) {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    folder.write("notes.txt", "milk\ntea\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    (folder, ran)
}

const COPY: &str = "fn copy(files: system.Files, name: Text) -> Int fails NoSuchFile, FileError {
  var written = 0
  try with source = files.open(name), target = files.create(\"{name}.numbered\") {
    for position, line in try source.lines() {
      try target.write_line(\"{position + 1} {line}\")
      written += 1
    }
  }
  written
}
";

// @spec FLOW-034, FLOW-050
#[test]
fn copies_a_file_line_by_line() {
    let (folder, ran) = run(&format!("{COPY}fn run(t: system.Terminal, files: system.Files) fails NoSuchFile, FileError {{\n  t.print(\"{{try copy(files, name: \"notes.txt\")}}\")\n}}\n\nfn main(t: system.Terminal, files: system.Files) exits 1 {{\n  match run(t, files) {{\n    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n").replace("\"{try copy(files, name: \"notes.txt\")}\"", "\"{count}\"").replace("  t.print", "  const count = try copy(files, name: \"notes.txt\")\n  t.print"));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "2\n", ""));
    assert_eq!(std::fs::read_to_string(folder.0.join("notes.txt.numbered")).unwrap(), "1 milk\n2 tea\n");
    passes(&format!("{COPY}test {{\n  const files = system.Files.mock([\"a\": \"milk\\ntea\"])\n  const lines = copy(files, name: \"a\")\n  lines == 2 and files.read_text(\"a.numbered\") == \"1 milk\\n2 tea\\n\"\n}}\ntest copy(files: system.Files.mock([:]), name: \"a\") fails NoSuchFile(\"a\")\n"));
}

// @spec FLOW-050
#[test]
fn closes_the_last_one_opened_first() {
    // A mock file gets its text when it is closed, so the last one closed stays.
    passes("fn a(files: system.Files) -> Text fails NoSuchFile, FileError {\n  try with first = files.create(\"a\"), second = files.create(\"a\") {\n    try second.write(\"second\")\n    try first.write(\"first\")\n  }\n  try files.read_text(\"a\")\n}\ntest a(system.Files.mock([:])) == \"first\"\n");
}

// @spec FLOW-051
#[test]
fn closes_however_the_block_is_left() {
    let of = |leave: &str| {
        format!("error Stop \"Stopped.\"\nfn a(files: system.Files) -> Int fails FileError, Stop {{\n  for n in 1 to 3 {{\n    try with file = files.create(\"a\") {{\n      try file.write(\"{{n}}\")\n      if n == 2 {{ {leave} }}\n    }}\n  }}\n  0\n}}\nfn left(files: system.Files) -> Text {{\n  match a(files) {{\n    _ => {{}}\n    Stop => {{}}\n    FileError => {{}}\n  }}\n  match files.read_text(\"a\") {{\n    text => text\n    NoSuchFile | FileError => \"none\"\n  }}\n}}\n")
    };
    for (leave, left) in [("return n", "2"), ("break", "2"), ("fail Stop", "2"), ("continue", "3")] {
        let code = of(leave).replace("NoSuchFile | FileError", "NoSuchFile => \"none\"\n    FileError");
        let code = if leave == "fail Stop" { code } else { code.replace("fails FileError, Stop", "fails FileError").replace("    Stop => {}\n", "").replace("error Stop \"Stopped.\"\n", "") };
        passes(&format!("{code}test left(system.Files.mock([:])) == \"{left}\"\n"));
    }
}

// @spec FLOW-051
#[test]
fn closes_when_a_bug_ends_the_program() {
    let (folder, ran) = run("fn run(files: system.Files) fails FileError {\n  try with file = files.create(\"out.txt\") {\n    try file.write(\"kept\")\n    if 1 + 1 == 2 { bug \"This is on purpose.\" }\n  }\n}\n\nfn main(files: system.Files) exits 1 {\n  match run(files) {\n    FileError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    assert_eq!(ran.code, 101);
    assert!(ran.err.contains("This is on purpose."), "{}", ran.err);
    assert_eq!(std::fs::read_to_string(folder.0.join("out.txt")).unwrap(), "kept");
}

// @spec FLOW-051
#[test]
fn closes_when_saving_meets_a_bug() {
    let code = "app Try \"Try something.\"\n  state n: Int = 0\n\naction step() { n += 1 }\nfn save(files: system.Files, now: Try) fails FileError {\n  try with file = files.create(\"out{now.n}.txt\") {\n    try file.write(\"{now.n}\")\n    if now.n == 1 { bug \"Not one.\" }\n  }\n}\nfn main(t: system.Terminal, files: system.Files) {\n  t.run(read: fn(_) { step() }, show: fn(it) { \"{it.n}\" }, save: fn(it) { try save(files, now: it) })\n}\n";
    let folder = Folder::with("try.lid", code);
    let ran = folder.typed("a\nb\n");
    assert!(ran.err.contains("Not one."), "{}{}", ran.out, ran.err);
    assert_eq!(std::fs::read_to_string(folder.0.join("out1.txt")).unwrap(), "1");
}

// @spec FLOW-052
#[test]
fn only_with_names_what_must_be_closed() {
    has(&problems("fn a(files: system.Files) fails NoSuchFile, FileError {\n  const file = try files.open(\"a\")\n  for line in try file.lines() { bug \"{line}\" }\n}"), "4: file holds a Reader, which must be closed, so only a with can name it");
    has(&problems("fn a(files: system.Files) fails NoSuchFile, FileError {\n  try with file = files.open(\"a\") {\n    const all = [file]\n    if all.count > 1 { bug \"More.\" }\n  }\n}"), "5: a List<Reader> would hold a Reader, which must be closed, and only a with can hold that");
    has(&problems("type Pair {\n  file: Reader\n  name: Text\n}"), "3: Pair's file must be closed, and only a with can hold that");
    has(&problems("fn a(files: system.Files, names: List<Text>) -> Int fails NoSuchFile, FileError {\n  const all = try names.map(fn(name) { try files.open(name) })\n  all.count\n}"), "4: a List<Reader> would hold a Reader, which must be closed, and only a with can hold that");
}

// @spec FLOW-053
#[test]
fn what_must_be_closed_is_opened_only_by_with() {
    has(&problems("fn a(files: system.Files) -> Int fails NoSuchFile, FileError {\n  var count = 0\n  for _ in try files.open(\"a\").lines() { count += 1 }\n  count\n}"), "5: files.open(\"a\") gives a Reader, which must be closed, so only a with can open it");
    passes("fn log(files: system.Files) -> Writer fails FileError { try files.create(\"log\") }\nfn or_log(files: system.Files, name: Text) -> Writer fails FileError {\n  if name == \"\" { return try log(files) }\n  try files.create(name)\n}\nfn a(files: system.Files) fails FileError {\n  try with file = or_log(files, name: \"\") { try file.write(\"x\") }\n}\ntest {\n  const files = system.Files.mock([:])\n  a(files)\n  files.read_text(\"log\") == \"x\"\n}");
}

// @spec FLOW-054
#[test]
fn a_with_can_fail_as_opening_and_closing_can() {
    has(&problems("fn a(files: system.Files) {\n  with file = files.open(\"a\") { file.lines() }\n}").replace("file.lines()", ""), "4: files.open(\"a\") can fail with FileError, and a does not list it");
    // A writer can fail when it is closed, even where opening it is dealt with.
    has(&problems("fn log(files: system.Files) -> Writer fails FileError { try files.create(\"log\") }\nfn a(files: system.Files) fails FileError {\n  with file = try log(files) { try file.write(\"a\") }\n}"), "5: closing file can fail with FileError, so it needs try or match");
    passes("fn a(files: system.Files) -> Text {\n  match with _ = files.open(\"a\") { \"open\" } {\n    text => text\n    NoSuchFile(name) => \"no {name}\"\n    FileError => \"other\"\n  }\n}\ntest a(system.Files.mock([:])) == \"no a\"\ntest a(system.Files.mock([\"a\": \"\"])) == \"open\"\n");
}

#[cfg(target_os = "linux")]
// @spec FLOW-054, FLOW-055
#[test]
fn an_error_from_the_block_wins_over_one_from_closing() {
    let of = |last: &str| run(&format!("error Mine \"Mine.\"\nfn run(files: system.Files) fails FileError, Mine {{\n  try with file = files.create(\"/dev/full\") {{\n    try file.write(\"x\")\n    if 1 + 1 == 2 {{ {last} }}\n  }}\n}}\n\nfn main(files: system.Files) exits 1 {{\n  match run(files) {{\n    FileError | Mine as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n").replace(", Mine {", if last.contains("Mine") { ", Mine {" } else { " {" }).replace("FileError | Mine as", if last.contains("Mine") { "FileError | Mine as" } else { "FileError as" }).replace("error Mine \"Mine.\"\n", if last.contains("Mine") { "error Mine \"Mine.\"\n" } else { "" })).1;
    let full = "/dev/full could not be used: no space left on device.\n";
    assert_eq!((of("fail Mine").err.as_str(), of("return").err.as_str(), of("try file.write(\"y\")").err.as_str()), ("Mine.\n", full, full));
}

// @spec FLOW-056
#[test]
fn a_with_gives_the_value_of_its_block() {
    passes("fn a(files: system.Files) -> Int fails NoSuchFile, FileError {\n  const count = try with file = files.open(\"a\") {\n    var count = 0\n    for _ in try file.lines() { count += 1 }\n    count\n  }\n  count + 1\n}\ntest a(system.Files.mock([\"a\": \"x\\ny\\nz\"])) == 4\n");
}

// @spec FLOW-057
#[test]
fn using_it_after_the_block_is_a_bug() {
    let (_, ran) = run("fn run(files: system.Files) fails FileError {\n  const later = try with file = files.create(\"out.txt\") {\n    fn() { try file.write(\"late\") }\n  }\n  try later()\n}\n\nfn main(files: system.Files) exits 1 {\n  match run(files) {\n    FileError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    assert_eq!(ran.code, 101);
    assert!(ran.err.starts_with("try.lid:5:16: file.write(\"late\") uses something after the with that opened it has closed it\n"), "{}", ran.err);
    let (_, ran) = run("fn run(files: system.Files) fails NoSuchFile, FileError {\n  const later = try with file = files.open(\"notes.txt\") { file.lines() }\n  for line in try later { bug \"{line}\" }\n}\n\nfn main(files: system.Files) exits 1 {\n  match run(files) {\n    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    assert!(ran.err.contains("uses something after the with that opened it has closed it"), "{}", ran.err);
}

// @spec FLOW-034
#[test]
fn steps_that_can_fail_need_a_try() {
    has(&problems("fn a(files: system.Files) -> Int fails NoSuchFile, FileError {\n  var count = 0\n  try with file = files.open(\"a\") {\n    for _ in file.lines() { count += 1 }\n  }\n  count\n}"), "6: file.lines() can fail with FileError, so it needs try or match");
    let folder = Folder::with("try.lid", format!("{TOP}{COPY}fn run(files: system.Files) fails NoSuchFile, FileError {{\n  const count = try copy(files, name: \"bad.txt\")\n  if count > 0 {{ bug \"It is not text.\" }}\n}}\n\nfn main(files: system.Files) exits 1 {{\n  match run(files) {{\n    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    folder.write("bad.txt", b"good\n\xff\xfe\nmore\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (1, "bad.txt could not be used: it is not UTF-8 text.\n"));
    assert_eq!(std::fs::read_to_string(folder.0.join("bad.txt.numbered")).unwrap(), "1 good\n");
}
