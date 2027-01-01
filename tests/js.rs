//! JavaScript libraries, called through the Node of this machine.

mod common;
use common::*;
use std::fs;

const SHOUT: &str = r#"
export const loud = (text) => text.toUpperCase() + '!';
export const later = (text, ms) => new Promise((done) => setTimeout(() => done(text), ms));
export const join = (words, { between = '-', atEnd } = {}) => words.join(between) + (atEnd ?? '');
export const swap = ({ firstName, lastName }) => ({ firstName: lastName, lastName: firstName, extra: 1 });
export const count = (thing) => Object.keys(thing).length;
export const kinds = () => ['a', 2];
export const refuse = () => { throw Object.assign(new RangeError('too loud'), { code: 'E_LOUD' }); };
export const plainly = () => { throw 'just words'; };
export const chatty = (text) => { console.log('from the library'); return text; };
export const end = () => process.exit(3);
export const reversed = (bytes) => Buffer.from(bytes).reverse();
export const is_bytes = (it) => it instanceof Uint8Array;
export const half = (n) => n / 2;
export const nothing = () => {};
export const day = (date) => new Date(date.getTime() + 86400000);
export const pid = process.pid;
export const loadAPI = () => 'found';
export const sorted = (words, by, { then } = {}) => [...words].sort((a, b) => by(a) - by(b)).map(then ?? ((it) => it));
export const arity = (what) => what.length;
export const caught = (what) => { try { return what('a'); } catch (error) { return `caught ${error.message}`; } };
export const wrong = (what) => String(what(1));
export const afterwards = (what, ms) => new Promise((done, no) => setTimeout(() => { try { done(what('x')); } catch (error) { no(error); } }, ms));
let kept, said = '';
export const keep = (what) => { kept = what; };
export const useKept = (text) => kept(text);
export const late = (what, ms) => { setTimeout(() => { try { said = what('late'); } catch (error) { said = error.message; } }, ms); };
export const whatLate = () => said;
export const withBox = (what) => what(new Box('inner')).label;
export const label = (box) => box.label;
export const boxed = (text) => (text ? new Box(text) : null);
export const labelled = (box) => box?.label ?? 'no box';
export const toldBox = (text, what) => labelled(what(boxed(text)));
let calls = 0;
export const again = () => ++calls;
export class Box { constructor(label) { this.label = label; this.items = []; } put(item) { this.items.push(item); return this.items.length; } all() { return this.items; } spill() { console.error('spilled ' + this.label); } fill(other) { return other.items.length; } }
"#;

/// A program that imports these from the library `shout`, whose typings hold these lines.
fn program(names: &str, typings: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs node 22.0\n  js \"shout\" 1.0.0 from \"shout\"\n");
    fs::create_dir(folder.0.join("shout")).unwrap();
    folder.write("shout/package.json", r#"{"name":"shout","version":"1.0.0","type":"module","exports":"./index.js"}"#);
    folder.write("shout/index.js", SHOUT);
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/shout.js.types.lid", format!("typings for js \"shout\"\n\n{typings}"));
    folder.write("try.lid", format!("{TOP}\nimport {names} from js \"shout\"\n\n{code}"));
    // Fetches the package first, which the tool says.
    folder.lidra(&["check", "try.lid"]);
    folder
}

fn run(names: &str, typings: &str, code: &str) -> Ran {
    program(names, typings, code).lidra(&["run", "try.lid"])
}

fn prints(names: &str, typings: &str, code: &str) -> String {
    let ran = run(names, typings, code);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    ran.out
}

// @spec IMP-005, IMP-006, IMP-012, JS-006
#[test]
fn a_program_calls_a_function_of_a_package() {
    let said = prints("loud", "fn loud(text: Text) -> Text\n", "fn run(terminal: system.Terminal) fails JSError {\n  terminal.print(try loud(\"zoë \\\"x\\\"\"))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    assert_eq!(said, "ZOË \"X\"!\n");
}

// @spec PKG-003
#[test]
fn nodes_own_modules_need_no_package() {
    let folder = Folder::new();
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/node-path.js.types.lid", "typings for js \"node:path\"\n\nfn basename(path: Text) -> Text\n");
    folder.write("project.lid", "project Try\n  needs node 22.0\n");
    folder.write("try.lid", format!("{TOP}\nimport basename from js \"node:path\"\n\nfn run(terminal: system.Terminal) fails JSError {{\n  terminal.print(try basename(\"a/b.txt\"))\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    JSError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "b.txt\n", ""));
}

// @spec JS-010
#[test]
fn all_libraries_share_one_node() {
    let folder = program("pid as one", "fn pid() -> Int\n", "import pid as other from js \"node:process\"\n\nfn run(terminal: system.Terminal) fails JSError {\n  const same = try one() == other()\n  terminal.print(if same { \"one\" } else { \"two\" })\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    folder.write("typings/node-process.js.types.lid", "typings for js \"node:process\"\n\nfn pid() -> Int\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "one\n", ""));
}

// @spec IMP-010, IMP-021, IMP-022
#[test]
fn values_cross_both_ways() {
    let typings = "\
fn join(words: List<Text>, options { between: Text, at_end: Text }) -> Text
fn swap(person: Person) -> Person
fn count(person: Person) -> Int
fn half(n: Float) -> Float
fn load \"loadAPI\"() -> Text
fn nothing() -> Option<Text>

type Person {
  first_name: Text
  last_name: Option<Text>
}
";
    let code = "\
fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try join(words: [\"a\", \"b\"]))
  terminal.print(try join(words: [\"a\", \"b\"], at_end: \".\"))
  terminal.print(try join(words: [\"a\", \"b\"], between: \"+\", at_end: \"?\"))
  const it = try swap(Person(first_name: \"A\", last_name: Some(\"B\")))
  const last = it.last_name else \"\"
  terminal.print(\"{it.first_name} {last}\")
  const parts = try count(Person(first_name: \"A\", last_name: None))
  terminal.print(\"{parts}\")
  terminal.print(\"{try half(5)}\")
  terminal.print(try load())
  terminal.print((try nothing()) else \"none\")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    assert_eq!(prints("join, swap, count, half, load, nothing, Person", typings, code), "a-b\na-b.\na+b?\nB A\n1\n2.5\nfound\nnone\n");
}

#[test]
fn bytes_and_times_cross() {
    let typings = "fn reversed(bytes: Bytes) -> Bytes\nfn is_bytes(it: Bytes) -> Bool\nfn day(date: Time) -> Time\n";
    let code = "\
fn run(terminal: system.Terminal) fails JSError {
  const back = try reversed(\"abc\".bytes)
  terminal.print(back.to_hex())
  if try is_bytes(back) { terminal.print(\"bytes\") }
  const next = try day(Time(946728000.5))
  if next == Time(946814400.5) { terminal.print(\"next\") }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    assert_eq!(prints("reversed, is_bytes, day", typings, code), "636261\nbytes\nnext\n");
}

// @spec ERR-040, ERR-041, ERR-045
#[test]
fn a_throw_is_an_error_with_its_parts() {
    let typings = "fn refuse() -> Text\nfn plainly() -> Text\n";
    let code = "\
fn told(from: fn() -> Text fails JSError) -> Text {
  match from() {
    JSError(library, name, code, trace) as it => {
      const where = if trace.contains(\"index.js\") { \"true\" } else { \"false\" }
      \"{library} {name} {code} {it.message} {where}\"
    }
    text => text
  }
}

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(told(refuse))
  terminal.print(told(plainly))
  terminal.print(try refuse())
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    let ran = run("refuse, plainly", typings, code);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "shout RangeError E_LOUD too loud true\nshout   just words false\n", "too loud\n"));
}

// @spec ERR-040
#[test]
fn a_call_that_ignores_its_error_is_a_problem() {
    let folder = program("loud", "fn loud(text: Text) -> Text\n", "fn main(terminal: system.Terminal) {\n  terminal.print(loud(\"a\"))\n}\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("JSError"), "{}", ran.err);
}

// @spec IMP-020
#[test]
fn a_value_of_the_wrong_kind_says_where() {
    let ran = run("kinds", "fn kinds() -> List<Text>\n", "fn run(terminal: system.Terminal) fails JSError {\n  terminal.print((try kinds()).join(\" \"))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    assert_eq!((ran.code, ran.err.as_str()), (1, "kinds[1]: 2 is not a text\n"));
}

// @spec IMP-017
#[test]
fn a_call_that_does_not_fit_shows_the_shape() {
    let folder = program("loud", "fn loud(text: Text) -> Text\n", "fn run(terminal: system.Terminal) fails JSError {\n  terminal.print(try loud(3))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert!(plain(&ran.err).starts_with("7: loud needs a Text for text, but got an Int\n") || ran.err.contains("loud needs"), "{}", ran.err);
    assert!(ran.err.contains("  its shape: fn loud(text: Text) -> Text\n"), "{}", ran.err);
}

// @spec JS-011, IMP-040
#[test]
fn calls_wait_for_promises_side_by_side() {
    let code = "\
fn run(terminal: system.Terminal) fails JSError {
  const words = try [\"a\", \"b\", \"c\", \"d\", \"e\"].map_together(fn(word) { try later(text: word, ms: 1000) })
  terminal.print(words.join(\"\"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    let folder = program("later", "fn later(text: Text, ms: Int) -> Text\n", code);
    assert_eq!(folder.lidra(&["build", "try.lid"]).err, "");
    let start = std::time::Instant::now();
    let ran = ran(&mut std::process::Command::new(folder.0.join("try")));
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("abcde\n", ""));
    assert!(start.elapsed().as_millis() < 5000, "{:?}", start.elapsed());
}

// @spec IMP-030, JS-012
#[test]
fn a_library_calls_a_function_of_the_program() {
    let typings = "\
fn sorted(words: List<Text>, by: fn(Text) -> Int, options { then: fn(word: Text, at: Int) -> Text }) -> List<Text>
fn arity(what: fn(word: Text, at: Int) -> Text) -> Int
fn with_box(what: fn(Box) -> Box) -> Text
fn label(box: Box) -> Text

type Box
";
    let code = "\
fn run(terminal: system.Terminal) fails JSError {
  const words = [\"ccc\", \"a\", \"bb\"]
  terminal.print((try sorted(words, by: fn(word) { word.bytes.count })).join(\" \"))
  terminal.print((try sorted(words, by: fn(word) { 0 - word.bytes.count }, then: fn(word, at) { \"{at}{word}\" })).join(\" \"))
  terminal.print(\"{try arity(fn(word, at) { \"{word}{at}\" })}\")
  terminal.print(try with_box(fn(box) { box }))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    let code = code.replace("terminal.print(\"{try arity(fn(word, at) { \"{word}{at}\" })}\")", "const takes = try arity(fn(word, at) { \"{word}{at}\" })\n  terminal.print(\"{takes}\")");
    assert_eq!(prints("sorted, arity, with_box", typings, &code), "a bb ccc\n0ccc 1bb 2a\n2\ninner\n");
}

// @spec JS-025
#[test]
fn what_stays_in_a_library_may_be_missing() {
    let typings = "fn boxed(text: Text) -> Option<Box>\nfn labelled(box: Option<Box>) -> Text\nfn told_box(text: Text, what: fn(Option<Box>) -> Option<Box>) -> Text\n\ntype Box\n";
    let code = "\
fn run(terminal: system.Terminal) fails JSError {
  const found = try boxed(\"a\")
  terminal.print(try labelled(box: found))
  const none = try boxed(\"\")
  terminal.print(if none is None { \"none\" } else { \"some\" })
  terminal.print(try labelled(box: none))
  terminal.print(try told_box(text: \"b\", what: fn(it) { it }))
  terminal.print(try told_box(text: \"\", what: fn(it) { it }))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    assert_eq!(prints("boxed, labelled, told_box", typings, code), "a\nnone\nno box\nb\nno box\n");
}

// @spec IMP-031
#[test]
fn an_error_in_a_given_function_ends_the_call_with_it() {
    let typings = "fn sorted(words: List<Text>, by: fn(Text) -> Int) -> List<Text>\nfn caught(what: fn(Text) -> Text) -> Text\nfn wrong(what: fn(Text) -> Text) -> Text\nfn afterwards(what: fn(Text) -> Text, ms: Int) -> Text\n";
    let code = "\
error TooLong(word: Text) \"{word} is too long\"

fn size(word: Text) -> Int fails TooLong {
  if word.bytes.count > 2 { fail TooLong(word) }
  word.bytes.count
}

fn refuse(word: Text) -> Text fails TooLong { fail TooLong(word) }

fn run(terminal: system.Terminal) fails JSError {
  const _ = try sorted(words: [\"a\"], by: fn(word) { word.bytes.count })
  match sorted(words: [\"a\", \"bbb\"], by: size) {
    TooLong(word) => terminal.print(\"long: {word}\")
    JSError as it => terminal.print(it.message)
    all => terminal.print(all.join(\" \"))
  }
  match afterwards(what: refuse, ms: 5) {
    TooLong(word) => terminal.print(\"later: {word}\")
    JSError as it => terminal.print(it.message)
    text => terminal.print(text)
  }
  match caught(refuse) {
    TooLong(word) => terminal.print(\"long: {word}\")
    JSError as it => terminal.print(it.message)
    text => terminal.print(text)
  }
  match wrong(fn(word) { word }) {
    JSError as it => terminal.print(it.message)
    text => terminal.print(text)
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    assert_eq!(prints("sorted, caught, wrong, afterwards", typings, code), "long: bbb\nlater: x\ncaught a is too long\nwhat's input: 1 is not a text\n");
}

// @spec IMP-030
#[test]
fn a_given_function_may_call_libraries_too() {
    let typings = "fn caught(what: fn(Text) -> Text) -> Text\nfn loud(text: Text) -> Text\nfn later(text: Text, ms: Int) -> Text\n";
    let code = "\
fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try caught(fn(text) { try caught(fn(inner) { try loud(\"{text}{inner}\") }) }))
  terminal.print(try caught(fn(text) { (try [text, \"b\"].map_together(fn(it) { try loud(it) })).join(\"\") }))
  match caught(fn(text) { try later(text, ms: 1) }) {
    JSError as it => terminal.print(it.message)
    text => terminal.print(text)
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    assert_eq!(prints("caught, loud, later", typings, code), "AA!\nA!B!\ncaught later gives its answer later, and a function given to a library cannot wait for that\n");
}

// @spec IMP-032, IMP-033, JS-013
#[test]
fn a_kept_function_runs_only_while_a_call_does() {
    let typings = "fn keep(what: fn(Text) -> Text)\nfn use_kept(text: Text) -> Text\nfn late(what: fn(Text) -> Text, ms: Int)\nfn later(text: Text, ms: Int) -> Text\nfn what_late() -> Text\n";
    let code = "\
fn run(terminal: system.Terminal, clock: system.Clock) fails JSError {
  const start = \"<\"
  try keep(fn(text) { \"{start}{text}>\" })
  terminal.print(try use_kept(\"a\"))
  terminal.print(try use_kept(\"b\"))
  try late(what: fn(text) { \"ran {text}\" }, ms: 5)
  clock.wait(200.milliseconds)
  terminal.print(try what_late())
  try late(what: fn(text) { \"ran {text}\" }, ms: 150)
  const _ = try later(text: \"x\", ms: 600)
  terminal.print(try what_late())
}

fn main(terminal: system.Terminal, clock: system.Clock) exits 1 {
  match run(terminal, clock) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    assert_eq!(prints("keep, use_kept, late, later, what_late", typings, code), "<a>\n<b>\nno call to a library is running, so the program's function cannot run\nran late\n");
}

// @spec JS-014
#[test]
fn what_a_library_prints_goes_to_standard_error() {
    let ran = run("chatty", "fn chatty(text: Text) -> Text\n", "fn run(terminal: system.Terminal) fails JSError {\n  terminal.print(try chatty(\"own\"))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("own\n", "from the library\n"));
}

// @spec LIB-002, LIB-003, LIB-004
#[test]
fn a_crash_gives_an_error_and_the_next_call_a_fresh_library() {
    let typings = "fn end() -> Text\nfn again() -> Int\n\ntype Box\n\nfn Box(label: Text) -> Box\nfn Box.put(item: Text) -> Int\n";
    let code = "\
fn run(terminal: system.Terminal) fails JSError {
  const box = try Box(\"b\")
  terminal.print(\"{try again()} {try again()}\")
  match end() {
    JSError as it => terminal.print(it.message)
    text => terminal.print(text)
  }
  terminal.print(\"{try again()}\")
  match box.put(\"x\") {
    JSError(name) => terminal.print(name)
    size => terminal.print(\"{size}\")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    assert_eq!(prints("end, again, Box", typings, code), "1 2\nNode stopped with exit code 3 while shout ran end\n1\nLibraryRestarted\n");
}

// @spec IMP-016, IMP-023, IMP-025
#[test]
fn a_held_value_stays_in_the_library() {
    let typings = "\
type Box freed by spill

fn Box(label: Text) -> Box
fn Box.put(item: Text) -> Int
fn Box.all() -> List<Text>
fn Box.fill(other: Box) -> Int
";
    let code = "\
fn filled(label: Text) -> Box fails JSError {
  const box = try Box(label)
  const _ = try box.put(\"x\")
  box
}

fn run(terminal: system.Terminal) fails JSError {
  const box = try filled(\"one\")
  const size = try box.put(\"y\")
  const all = (try box.all()).join(\"\")
  terminal.print(\"{size} {all} {try box.fill(box)}\")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
";
    let ran = run("Box", typings, code);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "2 xy 2\n", "spilled one\n"));
}

// @spec IMP-024
#[test]
fn a_held_value_is_no_data() {
    let typings = "type Box\n\nfn Box(label: Text) -> Box\n";
    let folder = program("Box", typings, "fn run(terminal: system.Terminal) fails JSError {\n  const box = try Box(\"a\")\n  terminal.print(Json.write(box))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("JSON holds only data, and a Box stays in its library"), "err: {}", ran.err);
}

// @spec PKG-022, LIB-015
#[test]
fn a_program_that_calls_no_library_never_looks_for_node() {
    let code = "fn unused() -> Text fails JSError { try loud(\"a\") }\n\nfn main(terminal: system.Terminal) {\n  terminal.print(\"fine\")\n}\n";
    let folder = program("loud", "fn loud(text: Text) -> Text\n", code);
    assert_eq!(folder.lidra(&["build", "try.lid"]).err, "");
    let ran = ran(std::process::Command::new(folder.0.join("try")).env("PATH", "/nowhere"));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "fine\n", ""));
}

const CALLS: &str = "fn run(terminal: system.Terminal) fails JSError {\n  terminal.print(try loud(\"a\"))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";

fn with_node(says: &str, needs: &str) -> Ran {
    with_nodes(&if says.is_empty() { vec![] } else { vec![says] }, needs, "")
}

/// Runs a program where the path has these versions of Node, in this order.
fn with_nodes(versions: &[&str], needs: &str, library: &str) -> Ran {
    let folder = program("loud", "fn loud(text: Text) -> Text\n", CALLS);
    folder.write("project.lid", format!("project Try\n  needs node {needs}\n  js \"shout\" 1.0.0 from \"shout\"\n"));
    if !library.is_empty() {
        folder.write("shout/index.js", library);
    }
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!((built.code, built.err.replace("Fetching shout 1.0.0\n", "").as_str()), (0, ""));
    let mut path = vec!["/nowhere".to_string()];
    let real = String::from_utf8(std::process::Command::new("node").args(["-p", "process.execPath"]).output().unwrap().stdout).unwrap();
    for says in versions {
        fs::create_dir(folder.0.join(says)).unwrap();
        folder.write(&format!("{says}/node"), format!("#!/bin/sh\nif [ \"$1\" = --version ]; then echo {says}; else TOLD={says} exec {} \"$@\"; fi\n", real.trim()));
        std::process::Command::new("chmod").arg("+x").arg(folder.0.join(says).join("node")).status().unwrap();
        path.push(folder.0.join(says).to_string_lossy().into_owned());
    }
    ran(std::process::Command::new(folder.0.join("try")).env("PATH", path.join(":")))
}

// @spec PKG-020, PKG-023
#[test]
fn a_program_without_its_runtime_does_not_start() {
    let ran = with_node("", "22.13");
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "", "Try needs Node 22.13 or newer, and found none.\nInstall it from nodejs.org.\n"));
}

// @spec PKG-024
#[cfg(unix)]
#[test]
fn an_older_runtime_is_a_warning() {
    let ran = with_node("v22.14.1", "22.20");
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "A!\n", "warning: Try needs Node 22.20 or newer, and found 22.14.1. It starts anyway.\n"));
}

// @spec PKG-025
#[cfg(unix)]
#[test]
fn exactly_takes_no_other_version() {
    let ran = with_node("v22.14.1", "22.13 exactly");
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "", "Try needs exactly Node 22.13, and found 22.14.1.\nInstall it from nodejs.org.\n"));
    let ran = with_node("v22.14.1", "22.14 exactly");
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "A!\n", ""));
}

// @spec PKG-026
#[cfg(unix)]
#[test]
fn the_first_runtime_on_the_path_that_fits_is_used() {
    let ran = with_nodes(&["v18.1.0", "v22.14.1", "v24.0.0"], "22.13", "console.error(process.env.TOLD); export const loud = (text) => text.toUpperCase();");
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "A\n", "v22.14.1\n"));
}

// @spec JS-015
#[cfg(unix)]
#[test]
fn a_node_too_old_to_hold_libraries_back_says_so() {
    let ran = with_node("v18.1.0", "18.0");
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "A!\n", "warning: Node 18.1.0 cannot hold its libraries back, so they may reach anything.\n"));
}

// @spec JS-023
#[test]
fn the_tool_says_where_node_cannot_refuse_the_network() {
    let said = |says: &str| {
        let folder = program("loud", "fn loud(text: Text) -> Text\n", CALLS);
        let code = fs::read_to_string(folder.0.join("try.lid")).unwrap().replace("\"shout\"\n", &format!("\"shout\"\n{says}"));
        folder.write("try.lid", code);
        let ran = folder.lidra(&["check", "try.lid"]);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""));
        ran.out
    };
    let version = String::from_utf8(std::process::Command::new("node").arg("--version").output().unwrap().stdout).unwrap();
    let old = version[1..].split('.').next().unwrap().parse::<u32>().unwrap() < 25;
    let line = "\nNode here cannot refuse the network, so nothing holds shout back from it. Node 25 can";
    assert_eq!(said("").contains(line), old, "{}", said(""));
    assert!(!said("  access Network\n").contains(line));
}

// @spec IMP-011
#[test]
fn a_rule_of_an_import_wants_a_test() {
    let folder = program("loud", "fn loud(text: Text) -> Text\n", CALLS);
    let code = fs::read_to_string(folder.0.join("try.lid")).unwrap().replace("\"shout\"\n", "\"shout\"\n  rule all_loud \"What comes back is loud.\"\n");
    folder.write("try.lid", &code);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}{}", ran.out, ran.err, code);
    assert!(ran.out.contains("\nNot proved yet:\n  rule all_loud: "), "{}", ran.out);
    assert_eq!(folder.lidra(&["test", "try.lid"]).code, 1);
    folder.write("try.lid", code + "\ntest all_loud: loud(\"a\") == \"A!\"\n");
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
}

// @spec JS-020, JS-021
#[test]
fn a_library_reaches_only_what_its_import_allows() {
    let write = |access: &str| {
        let folder = Folder::new();
        fs::create_dir(folder.0.join("typings")).unwrap();
        folder.write("typings/node-fs.js.types.lid", "typings for js \"node:fs\"\n\nfn read_file_sync(path: Text, encoding: Text) -> Text\n");
        folder.write("project.lid", "project Try\n  needs node 22.0\n");
        folder.write("some.txt", "inside");
        folder.write("try.lid", format!("{TOP}\nimport read_file_sync from js \"node:fs\"\n{access}\nfn run(terminal: system.Terminal) fails JSError {{\n  terminal.print(try read_file_sync(path: \"some.txt\", encoding: \"utf8\"))\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    JSError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
        folder.lidra(&["run", "try.lid"])
    };
    let ran = write("");
    assert_eq!((ran.code, ran.err.as_str()), (1, "node:fs may not reach files here. Its import needs: access Files\n"));
    let ran = write("  access Files\n");
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "inside\n", ""));
}

// @spec ERR-042
#[test]
fn an_import_gives_one_of_its_errors_a_name() {
    let folder = program("refuse, plainly", "fn refuse() -> Text\nfn plainly() -> Text\n", "error Loud \"That is too loud.\"\n\nfn run(terminal: system.Terminal) fails JSError, Loud {\n  match plainly() {\n    JSError as it => terminal.print(it.message)\n    Loud => terminal.print(\"loud\")\n    text => terminal.print(text)\n  }\n  terminal.print(try refuse())\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError | Loud as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    let code = fs::read_to_string(folder.0.join("try.lid")).unwrap().replace("\"shout\"\n\nerror", "\"shout\"\n  error E_LOUD as Loud\n\nerror");
    folder.write("try.lid", code);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "just words\n", "That is too loud.\n"));
}

// @spec TYPING-024
#[test]
fn a_function_says_what_the_any_that_it_gets_is() {
    let typings = "fn sorted(words: List<Text>, by: fn(Any) -> Int) -> List<Text>\n";
    let code = "fn run(terminal: system.Terminal) fails JSError {\n  terminal.print((try sorted(words: [\"bb\", \"a\"], by: fn(word: Text) { word.bytes.count })).join(\" \"))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    assert_eq!(prints("sorted", typings, code), "a bb\n");
}

/// A program that imports these from `mine.js` beside it.
fn beside(names: &str, mine: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("mine.js", mine);
    folder.write("try.lid", format!("{TOP}\nimport {names} from js \"./mine.js\"\n\nfn run(terminal: system.Terminal) fails JSError {{\n{code}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    JSError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    folder
}

// @spec IMP-046, TYPING-003
#[test]
fn a_file_beside_the_program_is_a_library() {
    let folder = beside("twice", "export function twice(it) { return it * 2 }\n", "  terminal.print(\"{try twice(4)}\")\n");
    folder.write("project.lid", "project Try\n  needs node 22.13\n");
    folder.write("mine.d.ts", "export function twice(it: number): number;\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "Wrote typings/mine.js.js.types.lid\n8\n"), "{}", ran.err);
    let ran = folder.lidra(&["guide", "js", "./mine.js"]);
    assert!(ran.code == 0 && ran.out.contains("fn twice(it: Float) -> Float"), "{}{}", ran.out, ran.err);
    let typings = fs::read_to_string(folder.0.join("typings/mine.js.js.types.lid")).unwrap();
    assert_eq!(typings, "typings for js \"./mine.js\"\n\nfn twice(it: Int) -> Float\n");
    // What it says now counts, not what it said then.
    folder.write("mine.js", "export function twice(it) { return it + it + 1 }\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "9\n"), "{}", ran.err);
}

// @spec IMP-046, IMP-047, PKG-030
#[test]
fn a_file_uses_packages_and_other_files() {
    let folder = program("loud", "fn loud(text: Text) -> Text\n", "fn run(terminal: system.Terminal) fails JSError { terminal.print(try loud(\"a\")) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    fs::create_dir(folder.0.join("more")).unwrap();
    folder.write("mine.js", "import { loud } from 'shout';\nimport { end } from './more/end.js';\n/** @param {string} it @returns {string} */\nexport const louder = (it) => loud(it) + end();\n");
    folder.write("more/end.js", "import { sign } from '../sign.cjs';\nexport const end = () => sign;\n");
    folder.write("sign.cjs", "exports.sign = '?';\n");
    folder.write("try.lid", format!("{TOP}\nimport louder from js \"./mine.js\"\n\nfn run(terminal: system.Terminal) fails JSError {{\n  terminal.print(try louder(\"a\"))\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    JSError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    let ran = folder.lidra(&["build", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    // Somewhere else, without the folder that it was built from.
    let there = Folder::new();
    for name in [PROGRAM, "try.js"] {
        fs::rename(folder.0.join(name), there.0.join(name)).unwrap();
    }
    let ran = common::ran(&mut std::process::Command::new(there.0.join(PROGRAM)));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "A!?\n", ""));
}

// @spec IMP-046
#[test]
fn a_file_that_is_not_there_or_not_named_as_one_is_refused() {
    let folder = beside("twice", "export const twice = (it) => it * 2;\n", "  terminal.print(\"{try twice(4)}\")\n");
    let code = fs::read_to_string(folder.0.join("try.lid")).unwrap();
    for (written, said) in [("./other.js", "there is no file ./other.js beside this one"), ("mine.js", "try: from js \"./mine.js\", since mine.js is a file beside this one"), ("../mine.js", "../mine.js is outside the program's folder")] {
        folder.write("try.lid", code.replace("./mine.js", written));
        let ran = folder.lidra(&["check", "try.lid"]);
        assert!(ran.code == 1 && ran.err.contains(said), "{}{}", ran.out, ran.err);
    }
}
