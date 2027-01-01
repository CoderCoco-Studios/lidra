//! JavaScript libraries in programs that are WebAssembly: docs/intent/webjs.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;
use std::fs;
use std::process::Command;

const SHOUT: &str = r#"
export const show = (n) => String(n);
export const sign = (n) => (Object.is(n, -0) ? 'minus zero' : String(n));
export const zero = () => -0;
export const broken = () => 'a\ud800b';
export const loud = (text) => text.toUpperCase() + '!';
export const later = (text, ms) => new Promise((done) => setTimeout(() => done(text), ms));
export const fails_later = (ms) => new Promise((_, no) => setTimeout(() => no(new RangeError('too late')), ms));
export const join = (words, { between = '-', atEnd } = {}) => words.join(between) + (atEnd ?? '');
export const swap = ({ firstName, lastName }) => ({ firstName: lastName, lastName: firstName, extra: 1 });
export const kinds = () => ['a', 2];
export const refuse = () => { throw Object.assign(new RangeError('too loud'), { code: 'E_LOUD' }); };
export const plainly = () => { throw 'just words'; };
export const reversed = (bytes) => bytes.slice().reverse();
export const half = (n) => n / 2;
export const large = () => 9007199254740993n;
export const day = (date) => new Date(date.getTime() + 86400000);
export const sorted = (words, by, { then } = {}) => [...words].sort((a, b) => by(a) - by(b)).map(then ?? ((it) => it));
export const caught = (what) => { try { return what('a'); } catch (error) { return `caught ${error.message}`; } };
export const afterwards = (what, ms) => new Promise((done, no) => setTimeout(() => { try { done(what('x')); } catch (error) { no(error); } }, ms));
let kept, said = '';
export const keep = (what) => { kept = what; };
export const useKept = (text) => kept(text);
export const late = (what, ms) => { setTimeout(() => { try { said = what('late'); } catch (error) { said = error.message; } }, ms); };
export const whatLate = () => said;
export const draw = () => document.createElement('p').tagName;
export const pid = () => process.pid;
export const ask = async (where) => { try { return await (await fetch(where)).text(); } catch (error) { throw error; } };
export const tools = () => ['fetch', 'XMLHttpRequest', 'WebSocket', 'EventSource', 'WebTransport', 'Worker', 'indexedDB', 'caches', 'postMessage', 'close'].filter((name) => { try { return globalThis[name] !== undefined && !(typeof globalThis[name] === 'function' && /class Refused|refuse/.test(String(globalThis[name]))); } catch { return false; } }).join(' ');
export const kept_files = () => typeof navigator.storage;
export class Box { constructor(label) { this.label = label; this.items = []; } put(item) { this.items.push(item); return this.items.length; } spill() { said = 'spilled ' + this.label; } }
"#;

const TYPINGS: &str = "\
fn loud(text: Text) -> Text
fn show(n: Int) -> Text
fn sign(n: Float) -> Text
fn zero() -> Float
fn broken() -> Text
fn later(text: Text, ms: Int) -> Text
fn fails_later(ms: Int) -> Text
fn join(words: List<Text>, options { between: Text, at_end: Text }) -> Text
fn swap(person: Person) -> Person
fn kinds() -> List<Text>
fn refuse() -> Text
fn plainly() -> Text
fn reversed(bytes: Bytes) -> Bytes
fn half(n: Float) -> Float
fn large() -> Int
fn day(date: Time) -> Time
fn sorted(words: List<Text>, by: fn(Text) -> Int, options { then: fn(word: Text, at: Int) -> Text }) -> List<Text>
fn caught(what: fn(Text) -> Text) -> Text
fn afterwards(what: fn(Text) -> Text, ms: Int) -> Text
fn keep(what: fn(Text) -> Text)
fn use_kept(text: Text) -> Text
fn late(what: fn(Text) -> Text, ms: Int)
fn what_late() -> Text
fn draw() -> Text
fn pid() -> Int
fn ask(where: Text) -> Text
fn tools() -> Text
fn kept_files() -> Text
fn Box(label: Text) -> Box
fn Box.put(item: Text) -> Int

type Box freed by spill

type Person {
  first_name: Text
  last_name: Option<Text>
}
";

/// An app whose buttons each start a job of that name, which `does` runs.
const APP: &str = "app Try \"Try something.\"
  state wanted: List<Text> = []
  state said: List<Text> = []

IMPORT
action ask_for(job: Text) { wanted = [job] }

action add(words: Text) { said = said.add(words) }

fn jobs(now: Try) -> List<Text> { now.wanted }

view Front(now: Try) {
  Page(title: \"Trying\") {
    for name in [\"One\", \"Two\", \"Three\", \"Four\"] keyed name { Button(label: name, press: ask_for(name)) }
    for at, words in now.said keyed at { Words(words) }
  }
}

fn does(job: Text, tell: fn(Action), clock: system.Clock) -> Text {
  match tried(job, tell, clock) {
    JSError as it => \"no: {it.message}\"
    text => text
  }
}

fn main(screen: system.Screen, clock: system.Clock) {
  screen.run(Front, jobs, work: fn(job, tell) { add(does(job, tell, clock)) })
}
";

/// A folder with the library `shout`, made of this code, and its typings.
fn shout(library: &str, typings: &str) -> Folder {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs node 22.0\n  js \"shout\" 1.0.0 from \"shout\"\n");
    fs::create_dir(folder.0.join("shout")).unwrap();
    folder.write("shout/package.json", r#"{"name":"shout","version":"1.0.0","type":"module","exports":"./index.js"}"#);
    folder.write("shout/index.js", library);
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/shout.js.types.lid", format!("typings for js \"shout\"\n\n{typings}"));
    folder
}

/// The app with these imports and a function `tried`, which is given only what it uses.
fn whole(imports: &str, tried: &str) -> String {
    let mut code = format!("{}\n{tried}", APP.replace("IMPORT\n", imports));
    for (used, taken) in [("tell(", [", tell: fn(Action)", ", tell"]), ("clock", [", clock: system.Clock", ", clock"])] {
        if !tried.replace("clock: system.Clock) -> Text fails JSError", "").contains(used) {
            for part in taken {
                code = code.replace(part, "");
            }
            code = code.replace("fn(job) { add(", "fn(job, _) { add(");
        }
    }
    code
}

/// The app with these names from the library, and a function `tried` that does a job.
fn app(names: &str, says: &str, tried: &str) -> Folder {
    let folder = shout(SHOUT, TYPINGS);
    let import = format!("import {names} from js \"shout\"\n{says}");
    folder.write("try.lid", whole(&import, tried));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    folder
}

/// Runs the same test on the native program and on the page of its own.
fn both(folder: &Folder, script: &str) {
    // The program is started where it finds nothing but what is in its folder.
    let node = Command::new("node").args(["-p", "process.execPath"]).output().unwrap().stdout;
    let node = String::from_utf8(node).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(node.trim(), folder.0.join("node")).unwrap();
    #[cfg(windows)]
    std::fs::copy(node.trim(), folder.0.join("node.exe")).unwrap();
    driven_in(folder, "try", script);
    paged_in(folder, "try", script);
}

// @spec WEBJS-010
#[test]
fn values_and_errors_are_those_of_a_native_program() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  match job {
    \"One\" => {
      tell(add(try loud(\"zoë \\\"x\\\" 👋\")))
      tell(add(try join(words: [\"a\", \"b\"], between: \"+\", at_end: \"?\")))
      const it = try swap(Person(first_name: \"A\", last_name: Some(\"B\")))
      const last = it.last_name else \"\"
      tell(add(\"{it.first_name} {last}\"))
      const back = try reversed(\"abc\".bytes)
      tell(add(\"{back.count}\"))
      \"{try half(5.0)} {try large()}\"
    }
    \"Two\" => {
      match refuse() {
        JSError(name, code, said) => tell(add(\"{name} {code} {said}\"))
        _ => {}
      }
      match plainly() {
        JSError as it => tell(add(it.message))
        _ => {}
      }
      match kinds() {
        JSError as it => tell(add(it.message))
        _ => {}
      }
      match fails_later(5) {
        JSError(name, said) => \"{name} {said}\"
        text => text
      }
    }
    \"Three\" => {
      tell(add(try boxed()))
      try what_late()
    }
    _ => \"\"
  }
}
fn boxed() -> Text fails JSError {
  const box = try Box(\"one\")
  const _ = try box.put(\"x\")
  const size = try box.put(\"y\")
  \"{size}\"
}
";
    let folder = app("loud, join, swap, Person, reversed, half, large, refuse, plainly, kinds, fails_later, Box, what_late", "", tried);
    both(&folder, "
  const page = await open();
  await page.press('One');
  await page.shows('ZOË \"X\" 👋!', 'a+b?', 'B A', '3', '2.5 9007199254740993');
  await page.press('Two');
  await page.shows('RangeError E_LOUD too loud', 'just words', 'kinds[1]: 2 is not a text', 'RangeError too late');
  await page.press('Three');
  await page.shows('2', 'spilled one');
  assert.deepEqual(page.troubles, []);
");
}

// @spec WEBJS-011
#[test]
fn calls_that_give_promises_wait_side_by_side() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  match job {
    \"One\" => {
      const start = clock.now()
      const words = try [\"a\", \"b\", \"c\", \"d\", \"e\"].map_together(fn(word) { try later(text: word, ms: 300) }, limit: 5)
      const quick = if clock.now() - start < 1.seconds { \"quick\" } else { \"slow\" }
      const all = words.join(\"\")
      \"{all} {quick}\"
    }
    \"Two\" => {
      const all = try numbers().map_together(fn(n) { try later(text: \"{n}\", ms: n.remainder(3)) }, limit: 50)
      if all == numbers().map(fn(n) { \"{n}\" }) { \"each its own\" } else { all.join(\" \") }
    }
    _ => match clock.within(limit: 100.milliseconds, do: fn() { try later(text: \"never\", ms: 60000) }) {
      TooSlow => try loud(\"goes on\")
      JSError as it => it.message
      text => text
    }
  }
}
fn numbers() -> List<Int> {
  var all: List<Int> = []
  for n in 1 to 200 { all = all.add(n) }
  all
}
";
    both(&app("loud, later", "", tried), "
  const page = await open();
  await page.press('One');
  await page.shows('abcde quick');
  await page.press('Two');
  await page.shows('each its own');
  await page.press('Three');
  await page.shows('GOES ON!');
  assert.deepEqual(page.troubles, []);
");
}

// @spec WEBJS-010
#[test]
fn a_library_in_a_page_calls_functions_of_the_program() {
    let tried = "error TooLong(word: Text) \"{word} is too long\"

fn size(word: Text) -> Int fails TooLong {
  if word.bytes.count > 3 { fail TooLong(word) }
  word.bytes.count
}
fn long(word: Text) -> Text fails TooLong { fail TooLong(word) }

fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  match job {
    \"One\" => {
      const words = [\"ccc\", \"a\", \"bb\"]
      tell(add((try sorted(words, by: fn(word) { word.bytes.count }, then: fn(word, at) { \"{at}{word}\" })).join(\" \")))
      match sorted(words: [\"a\", \"bbbb\"], by: size) {
        TooLong(word) => tell(add(\"long: {word}\"))
        JSError as it => tell(add(it.message))
        all => tell(add(all.join(\" \")))
      }
      match afterwards(what: long, ms: 5) {
        TooLong(word) => tell(add(\"later: {word}\"))
        JSError as it => tell(add(it.message))
        text => tell(add(text))
      }
      try caught(fn(text) { try caught(fn(inner) { try loud(\"{text}{inner}\") }) })
    }
    \"Two\" => {
      const start = \"<\"
      try keep(fn(text) { \"{start}{text}>\" })
      tell(add(try use_kept(\"k\")))
      try late(what: fn(text) { \"ran {text}\" }, ms: 5)
      clock.wait(100.milliseconds)
      tell(add(try what_late()))
      try late(what: fn(text) { \"ran {text}\" }, ms: 50)
      const _ = try later(text: \"x\", ms: 300)
      tell(add(try what_late()))
      match caught(fn(text) { try later(text, ms: 1) }) {
        JSError as it => it.message
        text => text
      }
    }
    \"Three\" => {
      const all = try [\"a\", \"b\", \"c\", \"d\"].map_together(fn(word) { try afterwards(what: fn(x) { \"{word}{x}\" }, ms: 20) }, limit: 4)
      all.join(\" \")
    }
    _ => \"\"
  }
}
";
    both(&app("sorted, caught, afterwards, loud, keep, use_kept, late, later, what_late", "", tried), "
  const page = await open();
  await page.press('One');
  await page.shows('0a 1bb 2ccc', 'long: bbbb', 'later: x', 'AA!');
  await page.press('Two');
  await page.shows('<k>', \"no call to a library is running, so the program's function cannot run\", 'ran late', 'caught later gives its answer later, and a function given to a library cannot wait for that');
  await page.press('Three');
  await page.shows('ax bx cx dx');
  assert.deepEqual(page.troubles, []);
");
}

// @spec WEBJS-012
#[test]
fn a_given_function_that_would_have_to_wait_fails_and_the_page_goes_on() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  match job {
    \"One\" => {
      tell(add(try caught(fn(text) {
        clock.wait(5.milliseconds)
        text
      })))
      tell(add(try caught(fn(text) { [text, \"b\"].map_together(fn(it) { \"{it}{it}\" }).join(\"\") })))
      match afterwards(what: fn(text) {
        clock.wait(5.milliseconds)
        text
      }, ms: 5) {
        JSError as it => tell(add(\"later {it.message}\"))
        text => tell(add(text))
      }
      clock.wait(5.milliseconds)
      try loud(\"goes on\")
    }
    _ => {
      together {
        const a = clock_says(clock)
        const b = try loud(\"both\")
      }
      \"{a} {b}\"
    }
  }
}
fn clock_says(clock: system.Clock) -> Text {
  clock.wait(5.milliseconds)
  \"waited\"
}
";
    paged_in(&app("caught, afterwards, loud", "", tried), "try", "
  const page = await open();
  const no = 'a function given to shout would have to wait, and in a web page it cannot';
  await page.press('One');
  await page.shows(`caught ${no}`, `caught ${no}`, `later ${no}`, 'GOES ON!');
  await page.press('Two');
  await page.shows('waited BOTH!');
  assert.deepEqual(page.troubles, []);
");
}

// @spec WEBJS-010, VIEW-065
#[test]
fn a_bug_in_a_given_function_ends_that_job_alone() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  if job == \"One\" { try caught(fn(text) { if text == \"a\" { bug \"There is no a.\" } else { text } }) } else { try caught(fn(text) { \"{text} goes on\" }) }
}
";
    paged_in(&app("caught", "", tried), "try", "
  const page = await open();
  await page.press('One');
  await until(() => /There is no a/.test(app.err), 'the bug');
  await page.press('Two');
  await page.shows('a goes on');
  assert.doesNotMatch(app.err, /did not expect/);
");
}

// @spec WEBJS-006
#[test]
fn a_file_beside_the_program_runs_in_its_page() {
    let folder = shout(SHOUT, TYPINGS);
    folder.write("mine.js", "import { loud } from 'shout';\nimport { end } from './more/end.js';\nexport const louder = (it) => loud(it) + end();\n");
    folder.write("typings/mine.js.js.types.lid", "typings for js \"./mine.js\"\n\nfn louder(it: Text) -> Text\n");
    fs::create_dir(folder.0.join("more")).unwrap();
    folder.write("more/end.js", "export const end = () => '?';\n");
    folder.write("try.lid", whole("import louder from js \"./mine.js\"\n", "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError { try louder(job) }\n"));
    paged_in(&folder, "try", "
  const page = await open();
  await page.press('One');
  await page.shows('ONE!?');
");
    // What it says now counts, not what it said then.
    folder.write("more/end.js", "import 'node:fs';\nexport const end = () => '.';\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert!(ran.out.contains("page: no, ./mine.js needs Node's fs (try.lid:5)"), "{}{}", ran.out, ran.err);
}

// @spec WEBJS-004
#[test]
fn what_a_page_does_not_have_is_named() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  if job == \"One\" { try draw() } else { \"{try pid()}\" }
}
";
    paged_in(&app("draw, pid", "", tried), "try", "
  const page = await open();
  await page.press('One');
  await page.shows(\"no: shout needs the page's document, and libraries run beside the page\");
  await page.press('Two');
  await page.shows(\"no: shout needs Node's process, which a web page does not have\");
");
}

// @spec WEBJS-020
#[test]
fn a_library_asks_a_site_only_where_its_import_says_so() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  if job == \"One\" { try ask(\"/index.html\") } else { \"has {try tools()}, {try kept_files()}\" }
}
";
    paged_in(&app("ask, tools, kept_files", "", tried), "try", "
  const page = await open();
  await page.press('One');
  await page.shows('no: shout may not reach the network here. Its import needs: access Network');
  await page.press('Two');
  await page.shows('has , undefined');
");
    paged_in(&app("ask, tools, kept_files", "  access Network\n  test real \"It asks nobody.\"\n", tried), "try", "
  const page = await open();
  await page.press('One');
  await until(() => page.evaluate(() => /DOCTYPE/i.test(document.body.innerText)), 'what it asked for');
");
}

const SIMPLE: &str = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError { try loud(job) }\n";

/// The app with a library of this code, and what `lidra check` and `lidra build --page` say.
fn told(library: &str, package: &str, says: &str) -> (Folder, String, Ran) {
    let folder = shout(library, "fn loud(text: Text) -> Text\n");
    if !package.is_empty() {
        folder.write("shout/package.json", package);
    }
    folder.write("try.lid", whole(&format!("import loud from js \"shout\"\n{says}"), SIMPLE));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    let built = folder.lidra(&["build", "try.lid", "--page"]);
    let line = checked.out.lines().find(|line| line.starts_with("native: ")).unwrap_or_default().to_string();
    (folder, line, built)
}

// @spec WEBJS-001, WEBJS-013
#[test]
fn the_tool_says_that_a_library_fits_a_page() {
    let (folder, line, built) = told("export const loud = (text) => text.toUpperCase();\n", "", "");
    assert!(line.starts_with("native: yes. page: yes. wasm: no, it has a Screen"), "{line}");
    assert_eq!((built.code, built.out.as_str(), built.err.as_str()), (0, "Built try_page\n", ""));
    assert!(names(&folder.0.join("try_page")).contains(&"packages.js".to_string()));
}

// @spec WEBJS-001, WEBJS-002, WASM-005
#[test]
fn the_tool_names_what_a_library_needs_of_node() {
    let (_, line, built) = told("import fs from 'fs';\nimport { spawn } from 'node:child_process';\nexport const loud = (text) => typeof fs + typeof spawn;\n", "", "  access Files, Programs\n");
    has(&line, "native: yes. page: no, shout needs Node's child_process and fs (try.lid:5). wasm: no, it has a Screen. phone: no, it does not list phone (try.lid:1) and 1 more.");
    assert_eq!(built.code, 1);
    has(&built.err, "try.lid:5:1: shout needs Node's child_process and fs, which a web page does not have");
}

// @spec WEBJS-001, WEBJS-002
#[test]
fn a_library_that_cannot_start_in_a_page_does_not_fit() {
    let (_, line, built) = told("const home = process.cwd();\nexport const loud = (text) => home + text;\n", "", "");
    has(&line, "native: yes. page: no, shout needs Node's process (try.lid:5). wasm: no, it has a Screen. phone: no, it does not list phone (try.lid:1) and 1 more.");
    assert_eq!(built.code, 1);
    let (_, line, _) = told("document.title = '';\nexport const loud = (text) => text;\n", "", "  access everything \"It is tried.\"\n");
    has(&line, "native: yes. page: no, shout needs the page's document (try.lid:5). wasm: no, it has a Screen. phone: no, it does not list phone (try.lid:1) and 1 more.");
    let (_, line, _) = told("if (typeof process === 'undefined') throw new Error('not here');\nexport const loud = (text) => text;\n", "", "");
    has(&line, "native: yes. page: no, shout cannot start in a page: not here (try.lid:5). wasm: no, it has a Screen. phone: no, it does not list phone (try.lid:1) and 1 more.");
}

// @spec WEBJS-003
#[test]
fn a_page_takes_the_files_that_a_package_has_for_browsers() {
    let (folder, line, built) = told("import fs from 'fs';\nexport const loud = (text) => typeof fs;\n", r#"{"name":"shout","version":"1.0.0","type":"module","exports":{"browser":"./browser.js","default":"./index.js"}}"#, "");
    assert!(line.contains("page: no"), "the file is not there yet: {line}");
    assert_eq!(built.code, 1);
    folder.write("shout/browser.js", "export const loud = (text) => `${text} in a browser`;\n");
    assert_eq!(folder.lidra(&["check", "try.lid"]).code, 0);
    paged_in(&folder, "try", "
  const page = await open();
  await page.press('One');
  await page.shows('One in a browser');
");
}

// @spec WEBJS-021
#[test]
fn a_library_that_may_reach_files_keeps_a_program_out_of_a_page() {
    let (_, line, built) = told("export const loud = (text) => text;\n", "", "  access Files\n");
    has(&line, "native: yes. page: no, shout may reach files (try.lid:5). wasm: no, it has a Screen. phone: no, it does not list phone (try.lid:1) and 1 more.");
    has(&built.err, "try.lid:5:1: the import of shout says access Files, and a library in a web page has no way to files");
}

/// Runs `lidra test --wasm` with this Node first on the path.
fn tested(folder: &Folder, node: Option<&str>) -> Ran {
    let mut command = folder.command();
    command.args(["test", "try.lid", "--wasm"]);
    if let Some(node) = node {
        command.env("PATH", format!("{node}:{}", std::env::var("PATH").unwrap()));
    }
    ran(&mut command)
}

/// A program for the command line, or an app on a page, with tests of its library.
fn with_tests(on_page: bool) -> Folder {
    let folder = shout(SHOUT, TYPINGS);
    let import = "import loud, sorted, later from js \"shout\"\n";
    let start = if on_page {
        whole(import, "fn tried(job: Text) -> Text fails JSError { try loud(job) }\n")
    } else {
        format!("{TOP}\n{import}\nfn run(t: system.Terminal) fails JSError {{ t.print(try loud(\"a\")) }}

fn main(t: system.Terminal) exits 1 {{
  match run(t) {{
    JSError as problem => system.exit(1, saying: problem.message)
  }}
}}\n")
    };
    folder.write("try.lid", format!("{start}\nfn short(words: List<Text>) -> Text fails JSError {{ (try sorted(words, by: fn(word) {{ word.bytes.count }})).join(\" \") }}\n\ntest loud(\"a\") == \"A!\"\n\ntest short([\"bb\", \"a\"]) == \"a bb\"\n\ntest later(text: \"x\", ms: 5) == \"x\"\n"));
    folder
}

/// An app on a page that calls one function of its library, and these tests.
fn one_call(library: &str, typings: &str, name: &str, call: &str, tests: &str) -> Folder {
    let folder = shout(library, typings);
    let start = whole(&format!("import {name} from js \"shout\"\n"), &format!("fn tried(job: Text) -> Text fails JSError {{ try {call} }}\n"));
    folder.write("try.lid", format!("{start}\n{tests}"));
    folder
}

// @spec WEBJS-005, WASM-012
#[test]
fn tests_run_with_the_libraries_as_a_page_has_them() {
    let folder = with_tests(true);
    // Where this machine has a newer Node beside its usual one, that is tried too.
    if let Some(node) = ["/opt/node24/bin"].into_iter().find(|path| fs::exists(path).unwrap()) {
        let ran = tested(&folder, Some(node));
        assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
        has(&ran.out, "wasm: 3 tests gave the same.");
    }
    let suspends = Command::new("node").args(["-p", "+process.versions.node.split('.')[0] >= 24"]).output().unwrap().stdout == b"true\n";
    let ran = tested(&folder, None);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    has(&ran.out, if suspends { "wasm: 3 tests gave the same." } else { "wasm: 2 tests gave the same. 1 test waited for a library, which needs a newer Node: 24 or later." });
}

// @spec WEBJS-005
#[test]
fn a_test_that_only_passes_with_node_is_told() {
    let folder = one_call("export const where = (text) => text + typeof process;\n", "fn where(text: Text) -> Text\n", "where", "where(job)", "test where(\"\") == \"object\"\n");
    let ran = tested(&folder, None);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    has(&ran.err, "  where(\"\") gave \"undefined\"");
    has(&ran.err, "  this is only so as WebAssembly: it passes in a native program");
}

// @spec WEBJS-005, WASM-012
#[test]
fn a_test_with_a_library_that_does_not_fit_is_counted_apart() {
    let folder = one_call("import path from 'node:path';\nexport const base = (text) => path.basename(text);\n", "fn base(text: Text) -> Text\n", "base", "base(job)", "test base(\"a/b\") == \"b\"\n\ntest \"ab\".uppercase() == \"AB\"\n");
    let ran = tested(&folder, None);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    has(&ran.out, "wasm: 1 test gave the same. 1 test used a library that runs beside a native program.");
}

// @spec WEBJS-010
#[test]
fn packages_share_what_they_both_need_and_keep_their_names() {
    let folder = shout("import { Kind } from 'kind';\nclass Trouble extends Error { constructor() { super('mine'); this.name = this.constructor.name; } }\nexport const make = () => new Kind('one');\nexport const is_one = (it) => it instanceof Kind;\nexport const throws = () => { throw new Trouble(); };\n", "type Kind\n\nfn make() -> Kind\nfn is_one(it: Kind) -> Bool\nfn throws() -> Text\n");
    for (name, code) in [("kind", "export class Kind { constructor(of) { this.of = of; } }\n"), ("other", "const { Kind } = require('kind-of-other');\nclass Trouble extends Error { constructor() { super('theirs'); this.name = this.constructor.name; } }\nexports.grumble = () => { throw new Trouble(); };\nexports.of = (it) => it.of;\n")] {
        fs::create_dir(folder.0.join(name)).unwrap();
        let kind = if name == "kind" { "module" } else { "commonjs" };
        folder.write(&format!("{name}/package.json"), format!(r#"{{"name":"{name}","version":"1.0.0","type":"{kind}","exports":"./index.js"}}"#));
        folder.write(&format!("{name}/index.js"), code.replace("const { Kind } = require('kind-of-other');\n", ""));
    }
    folder.write("project.lid", "project Try\n  needs node 22.0\n  js \"kind\" 1.0.0 from \"kind\"\n  js \"other\" 1.0.0 from \"other\"\n  js \"shout\" 1.0.0 from \"shout\"\n");
    folder.write("typings/other.js.types.lid", "typings for js \"other\"\n\nfn grumble() -> Text\n");
    folder.write("typings/kind.js.types.lid", "typings for js \"kind\"\n\ntype Kind\n\nfn Kind(of: Text) -> Kind\n");
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  match throws() {
    JSError(name) => tell(add(name))
    _ => {}
  }
  match grumble() {
    JSError(name) => tell(add(name))
    _ => {}
  }
  const same = try is_one(make())
  const _ = try Kind(\"two\")
  if job == \"One\" and same { \"the same kind\" } else { \"another kind\" }
}
";
    let import = "import make, is_one, throws from js \"shout\"\nimport grumble from js \"other\"\nimport Kind from js \"kind\"\n";
    folder.write("try.lid", whole(import, tried));
    both(&folder, "
  const page = await open();
  await page.press('One');
  await page.shows('Trouble', 'Trouble', 'the same kind');
");
}

// ---- On the page ----

const SHOWN: &str = r#"
const cards = [];
export const mark = (text) => { const el = document.createElement('p'); el.id = 'mark'; el.textContent = text; document.body.append(el); return el.tagName; };
export const later = (text, ms) => new Promise((done) => setTimeout(() => done(text), ms));
export const refuse = () => { throw Object.assign(new RangeError('too loud'), { code: 'E_LOUD' }); };
export const reversed = (bytes) => bytes.slice().reverse();
export const ticks = (count, what) => { for (let at = 1; at <= count; at++) setTimeout(() => what(at), at * 5); };
export const each_card = (what) => cards.forEach((card) => what(card));
export const seen = () => cards.map((card) => card.items.join('')).join(' ');
export const style = () => { const el = document.createElement('style'); el.textContent = '#mark { color: rgb(1, 2, 3); }'; document.head.append(el); return getComputedStyle(document.getElementById('mark')).color; };
export const pressed = async () => { await document.documentElement.requestFullscreen(); return document.fullscreenElement !== null; };
export class Card { constructor(label) { this.items = [label]; cards.push(this); } put(item) { this.items.push(item); return this.items.length; } drop_it() { document.body.dataset.gone = this.items[0]; } }
"#;

const SHOWN_TYPINGS: &str = "\
fn mark(text: Text) -> Text
fn later(text: Text, ms: Int) -> Text
fn refuse() -> Text
fn reversed(bytes: Bytes) -> Bytes
fn ticks(count: Int, what: fn(Int))
fn each_card(what: fn(Card))
fn seen() -> Text
fn style() -> Text
fn pressed() -> Bool
fn Card(label: Text) -> Card
fn Card.put(item: Text) -> Int

type Card freed by drop_it
";

/// The app with a library that runs on the page, and a function `tried` that does a job.
fn shown(imports: &str, tried: &str) -> Folder {
    let folder = shout(SHOWN, SHOWN_TYPINGS);
    if !imports.contains("\"shout\"") {
        fs::remove_file(folder.0.join("project.lid")).unwrap();
    }
    folder.write("try.lid", whole(imports, tried));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    folder
}

// @spec WEBJS-030, WEBJS-032, WEBJS-036
#[test]
fn a_library_runs_on_the_page_and_the_program_waits_for_it() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  match job {
    \"One\" => {
      const made = try mark(\"zoë 👋\")
      tell(add(\"made {made}\"))
      const back = try reversed(\"abc\".bytes)
      tell(add(\"{back.count} bytes\"))
      match refuse() {
        JSError(name, code, said) => \"{name} {code} {said}\"
        text => text
      }
    }
    \"Two\" => {
      const start = clock.now()
      const words = try [\"a\", \"b\", \"c\", \"d\"].map_together(fn(word) { try later(text: word, ms: 300) }, limit: 4)
      const quick = if clock.now() - start < 1.seconds { \"quick\" } else { \"slow\" }
      const all = words.join(\"\")
      tell(add(\"{all} {quick}\"))
      match clock.within(limit: 100.milliseconds, do: fn() { try later(text: \"never\", ms: 60000) }) {
        TooSlow => try later(text: \"goes on\", ms: 1)
        JSError as it => it.message
        text => text
      }
    }
    \"Three\" => {
      const size = try cards()
      tell(add(\"{size} on it\"))
      try style()
    }
    _ => if try pressed() { \"full\" } else { \"not full\" }
  }
}
fn cards() -> Int fails JSError {
  const card = try Card(\"one\")
  const _ = try card.put(\"x\")
  try card.put(\"y\")
}
";
    both(&shown("import mark, reversed, refuse, later, Card, style, pressed from js \"shout\"\n  access Browser\n", tried), "
  const page = await open();
  await page.press('One');
  await page.shows('made P', '3 bytes', 'RangeError E_LOUD too loud');
  assert.equal(await page.evaluate(() => document.getElementById('mark').textContent), 'zoë 👋');
  await page.press('Two');
  await page.shows('abcd quick', 'goes on');
  await page.press('Three');
  await page.shows('3 on it', 'rgb(1, 2, 3)');
  await until(() => page.evaluate(() => document.body.dataset.gone === 'one'), 'the card to be let go');
  await page.press('Four');
  await page.shows('full');
  assert.deepEqual(page.troubles, []);
");
}

// @spec WEBJS-030, WEBJS-033
#[test]
fn a_function_given_to_the_page_is_told_what_happens() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  match job {
    \"One\" => {
      try ticks(count: 4, what: fn(at) {
        clock.wait(3.milliseconds)
        tell(add(\"tick {at}\"))
      })
      \"begun\"
    }
    \"Two\" => {
      const one = try Card(\"a\")
      const two = try Card(\"b\")
      try each_card(fn(card) {
        match card.put(\"!\") {
          JSError as it => tell(add(it.message))
          size => tell(add(\"now {size}\"))
        }
      })
      clock.wait(300.milliseconds)
      const _ = try one.put(\"1\")
      const _ = try two.put(\"2\")
      try seen()
    }
    _ => \"\"
  }
}
";
    both(&shown("import ticks, Card, each_card, seen from js \"shout\"\n  access Browser\n", tried), "
  const page = await open();
  await page.press('One');
  await page.shows('begun', 'tick 1', 'tick 2', 'tick 3', 'tick 4');
  await page.press('Two');
  await page.shows('now 2', 'now 2', 'a!1 b!2');
  assert.deepEqual(page.troubles, []);
");
}

// @spec WEBJS-031, WEBJS-032, WEBJS-036
#[test]
fn the_browsers_own_functions_are_there_by_name() {
    let tried = "fn tried(job: Text, tell: fn(Action)) -> Text fails JSError {
  match job {
    \"One\" => {
      try set_item(key: \"a\", value: \"kept\")
      const kept = try get_item(\"a\")
      tell(add(kept else \"nothing\"))
      const none = try get_item(\"b\")
      tell(add(none else \"nothing\"))
      const wide = try match_media(\"(min-width: 1px)\")
      if try wide.matches() { \"wide\" } else { \"narrow\" }
    }
    \"Two\" => {
      const front = try query_selector(\"#mark\")
      if front is Some(_) { return \"there already\" }
      const made = try create_element(\"p\")
      try made.set_attribute(qualified_name: \"id\", value: \"mark\")
      const page = try body()
      try page.append([made])
      const found = (try query_selector(\"#mark\")) else return \"not there\"
      try found.tag_name()
    }
    \"Three\" => {
      try add_event_listener(js_type: \"hashchange\", listener: fn(event) {
        match event.js_type() {
          JSError as it => tell(add(it.message))
          kind => tell(add(\"heard {kind}\"))
        }
      })
      \"listening\"
    }
    _ => try write_text(\"copied\")
  }
}
";
    let imports = "import get_item, set_item from js \"browser:localStorage\"
  access Browser

import match_media, add_event_listener from js \"browser:window\"
  access Browser

import query_selector, create_element, body from js \"browser:document\"
  access Browser
";
    let tried = tried.replace("    _ => try write_text(\"copied\")\n", "    _ => \"\"\n");
    both(&shown(imports, &tried), "
  const page = await open();
  await page.press('One');
  await page.shows('kept', 'nothing', 'wide');
  await page.press('Two');
  await page.shows('P');
  await page.press('Three');
  await page.shows('listening');
  await page.evaluate(() => dispatchEvent(new Event('hashchange')));
  await page.shows('heard hashchange');
  assert.deepEqual(page.troubles, []);
");
}

// @spec WEBJS-030, WEBJS-035
#[test]
fn what_the_page_held_is_gone_once_it_is_loaded_again() {
    let tried = "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {
  const card = try Card(\"a\")
  tell(add(\"made {job}\"))
  match later(text: \"x\", ms: 60000) {
    JSError as it => tell(add(it.message))
    text => tell(add(text))
  }
  match card.put(\"!\") {
    JSError as it => tell(add(it.message))
    size => tell(add(\"now {size}\"))
  }
  try later(text: \"goes on\", ms: 1)
}
";
    driven_in(&shown("import Card, later from js \"shout\"\n  access Browser\n", tried), "try", "
  const page = await open();
  await page.press('One');
  await page.shows('made One');
  await page.reload();
  await page.shows('the page was closed or loaded again while shout ran later', 'the library has restarted since this was made, so it is gone', 'goes on');
");
}

// @spec WEBJS-035
#[test]
fn without_a_browser_such_a_call_gives_an_error() {
    let folder = shout(SHOWN, SHOWN_TYPINGS);
    let code = whole("import mark from js \"shout\"\n  access Browser\n", "fn tried(job: Text) -> Text fails JSError { try mark(job) }\n");
    folder.write("try.lid", code.replace("app Try \"", "app Try on page, terminal \"").replace("fn main(screen: system.Screen, clock: system.Clock) {\n", "fn main(screen: system.Screen, t: system.Terminal) {\n  t.print(does(\"One\"))\n").replace("fn main(screen: system.Screen) {\n", "fn main(screen: system.Screen, t: system.Terminal) {\n  t.print(does(\"One\"))\n"));
    let ran = folder.lidra(&["run", "try.lid", "--on", "lines"]);
    has(&ran.out, "no: shout runs on the page, and no browser draws this program's Screen");
}

// @spec WINDOW-030, WINDOW-033
#[test]
fn an_app_with_such_an_import_that_names_no_place_is_for_the_browser() {
    let folder = shout(SHOWN, SHOWN_TYPINGS);
    folder.write("try.lid", whole("import mark from js \"shout\"\n  access Browser\n", "fn tried(job: Text) -> Text fails JSError { try mark(job) }\n"));
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}", built.err);
    let ran = ran(std::process::Command::new(folder.0.join(PROGRAM)).env("LIDRA_ON", "window"));
    assert_eq!((ran.code, ran.err.lines().next()), (2, Some("This program does not run on window. It runs on page.")));
}

/// What `lidra check` says of the app with these imports.
fn refused(imports: &str, tried: &str) -> String {
    let folder = shout(SHOWN, &SHOWN_TYPINGS.replace("fn seen() -> Text\n", "fn seen(by: fn(Text) -> Int) -> Text\n"));
    if !imports.contains("\"shout\"") {
        fs::remove_file(folder.0.join("project.lid")).unwrap();
    }
    folder.write("try.lid", whole(imports, tried));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    ran.err
}

// @spec WEBJS-031, WEBJS-033, WEBJS-034
#[test]
fn an_import_that_cannot_run_on_the_page_is_refused() {
    let plain = "fn tried(job: Text) -> Text fails JSError { try mark(job) }\n";
    has(&refused("import mark from js \"shout\"\n  access Browser, Network\n", plain), "try.lid:6:10: what runs on the page may reach all of it and the network, so access Browser says it all");
    let bare = refused("import title from js \"browser:document\"\n", "fn tried(job: Text) -> Text fails JSError { try title() }\n");
    has(&bare, "try.lid:5:1: browser:document is the page's own, so its import needs access Browser");
    has(&bare, "  try: access Browser");
    let given = "fn tried(job: Text) -> Text fails JSError { try seen(fn(text) { text.bytes.count }) }\n";
    has(&refused("import seen from js \"shout\"\n  access Browser\n", given), "typings/shout.js.types.lid:9:9: seen is given a function that gives a value back, and the page cannot wait for the program");
    has(&refused("import nowhere from js \"browser:document\"\n  access Browser\n", "fn tried(job: Text) -> Text fails JSError { try nowhere() }\n"), "try.lid:5:8: browser:document has nothing called nowhere");
    let folder = shout(SHOWN, SHOWN_TYPINGS);
    folder.write("try.lid", format!("{TOP}\nimport mark from js \"shout\"\n  access Browser\n\nfn run(t: system.Terminal) fails JSError {{ t.print(try mark(\"a\")) }}

fn main(t: system.Terminal) exits 1 {{
  match run(t) {{
    JSError as problem => system.exit(1, saying: problem.message)
  }}
}}\n"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    has(&ran.err, "try.lid:3:1: shout runs on the page, and this program has no Screen for a browser to draw");
}

// @spec WEBJS-030, WEBJS-002
#[test]
fn a_library_for_the_page_needs_no_node() {
    let folder = shout("import fs from 'node:fs';\nexport const mark = (text) => typeof fs + text;\n", "fn mark(text: Text) -> Text\n");
    let code = whole("import mark from js \"shout\"\n  access Browser\n", "fn tried(job: Text) -> Text fails JSError { try mark(job) }\n");
    folder.write("try.lid", code);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    has(&ran.err, "try.lid:5:1: shout needs Node's fs, which a web page does not have");
    folder.write("shout/index.js", SHOWN);
    folder.write("project.lid", "project Try\n  js \"shout\" 1.0.0 from \"shout\"\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    has(&ran.out, "native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (try.lid:1) and 1 more.");
    let ran = folder.lidra(&["build", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, format!("Built {PROGRAM}\n").as_str()), "{}", ran.err);
}

// @spec WEBJS-030, TEST-054
#[test]
fn a_test_mocks_a_library_that_runs_on_the_page() {
    let folder = shout(SHOWN, "fn mark(text: Text) -> Text\n");
    let app = whole("import mark from js \"shout\"\n  access Browser\n", "fn tried(job: Text) -> Text fails JSError { try mark(job) }\n");
    folder.write("try.lid", format!("{app}\ntest does(\"a\") == \"P\"\n"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    has(&ran.err, "  try: swap js \"shout\" with a mock of it");
    assert!(ran.err.contains("this test can reach shout, which runs on the page, and a test has none"), "{}", ran.err);
    let mock = "mock Shown for js \"shout\" {\n  state asked: Int = 0\n\n  action mark(text: Text) -> Text {\n    asked = asked + 1\n    \"{text} marked\"\n  }\n}\n";
    folder.write("try.lid", app);
    folder.write("try.tests.lid", format!("tests for Try\n\n{mock}\ntest {{\n  swap js \"shout\" with Shown()\n  does(\"a\") == \"a marked\"\n}}\n"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

/// Runs a `.wasm` file in Node, which gives it no folder.
// @spec WEBJS-030, WEBJS-010
#[test]
fn a_library_makes_a_worker_from_the_text_of_a_function() {
    let folder = shout("const work = () => { function twice(text) { return text + text; } onmessage = (told) => postMessage(twice(told.data)); };\nexport const doubled = (text) => new Promise((done, lost) => { const worker = new Worker(URL.createObjectURL(new Blob([`(${work})()`]))); worker.onmessage = (told) => done(told.data); worker.onerror = (why) => lost(new Error(why.message)); worker.postMessage(text); });\n", "fn doubled(text: Text) -> Text\n");
    folder.write("try.lid", whole("import doubled from js \"shout\"\n  access Browser\n", "fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError { try doubled(job) }\n"));
    both(&folder, "
  const page = await open();
  await page.press('One');
  await page.shows('OneOne');
");
}

const HOST: &str = "import { WASI } from 'node:wasi';
import fs from 'node:fs';
const wasi = new WASI({ version: 'preview1', args: ['try'], returnOnExit: true });
const { instance } = await WebAssembly.instantiate(fs.readFileSync('try.wasm'), wasi.getImportObject());
process.exitCode = wasi.start(instance);
";

/// A program for the command line, with these names from the library.
fn on_command_line(names: &str, code: &str) -> Folder {
    let folder = shout(SHOUT, TYPINGS);
    folder.write("try.lid", format!("{TOP}\nimport {names} from js \"shout\"\n\n{code}"));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    folder
}

/// Builds it as a `.wasm` file, and runs that where no Node is that a library could find.
fn as_file(folder: &Folder) -> Ran {
    let built = folder.lidra(&["build", "try.lid", "--wasm"]);
    assert_eq!((built.code, built.err.as_str(), built.out.as_str()), (0, "", "Built try.wasm\n"));
    folder.write("host.mjs", HOST);
    // Without this Node 22 now and then ends with a fault of its own, as it collects memory in a quick call.
    ran(Command::new("node").current_dir(&folder.0).args(["--no-warnings", "--no-turbo-fast-api-calls", "host.mjs"]))
}

/// Says that a program does the same as a `.wasm` file and with Node, and what it prints.
fn the_same(folder: &Folder) -> String {
    let (native, here) = (folder.lidra(&["run", "try.lid"]), as_file(folder));
    assert_eq!((here.code, here.out.as_str(), here.err.as_str()), (native.code, native.out.as_str(), native.err.as_str()));
    here.out
}

// @spec WEBJS-010, TYPE-040, TYPE-043, TYPE-044
#[test]
fn numbers_reach_a_library_unchanged_or_not_at_all() {
    let tries = r#"  match show(9007199254740993) {
    JSError as it => SAY(it.message)
    text => SAY(text)
  }
  match broken() {
    JSError as it => SAY(it.message)
    text => SAY(text)
  }
  SAY("{try show(9007199254740991)} {try sign(0.0 * -1.0)} {try sign(1.0 / 0.0)}")
"#;
    let last = "{1.0 / (try zero())}";
    let folder = on_command_line("show, sign, zero, broken", &format!("fn run(t: system.Terminal) fails JSError {{\n{}  t.print(\"{last}\")\n}}\n\nfn main(t: system.Terminal) exits 1 {{\n  match run(t) {{\n    JSError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n", tries.replace("SAY(", "t.print(")));
    assert_eq!(the_same(&folder), "9007199254740993 does not fit a JavaScript number, which is exact up to 9007199254740991\nbroken: \\ud800 is half a letter\n9007199254740991 minus zero Infinity\n-Infinity\n");
    let tried = format!("fn tried(job: Text, tell: fn(Action), clock: system.Clock) -> Text fails JSError {{\n{}  \"{last} {{job}}\"\n}}\n", tries.replace("SAY(\"", "tell(add(\"").replace("0.0)}\")", "0.0)}\"))").replace("SAY(it.message)", "tell(add(it.message))").replace("SAY(text)", "tell(add(text))"));
    paged_in(&app("show, sign, zero, broken", "", &tried), "try", "
  const page = await open();
  await page.press('One');
  await page.shows('9007199254740993 does not fit a JavaScript number, which is exact up to 9007199254740991', String.raw`broken: \\ud800 is half a letter`, '9007199254740991 minus zero Infinity', '-Infinity One');
");
}

// @spec WEBJS-013, WEBJS-010
#[test]
fn a_file_for_the_command_line_holds_its_libraries_compiled() {
    let folder = on_command_line(
        "loud, join, swap, Person, reversed, half, large, day, refuse, plainly, kinds, fails_later, later, Box",
        "fn run(t: system.Terminal) fails JSError {
  t.print(try loud(\"zoë \\\"x\\\" 👋\"))
  t.print(try join(words: [\"a\", \"b\"], between: \"+\", at_end: \"?\"))
  const other = try swap(Person(first_name: \"A\", last_name: Some(\"Bé\")))
  const last = other.last_name else \"\"
  t.print(\"{other.first_name} {last}\")
  const back = try reversed(\"abc\".bytes)
  t.print(\"{back.count}\")
  t.print(\"{try half(5.0)} {try large()} {try day(Time.from_unix(0)).to_text()}\")
  match refuse() {
    JSError(name, code, said) => t.print(\"{name} {code} {said}\")
    _ => {}
  }
  match plainly() {
    JSError as it => t.print(it.message)
    _ => {}
  }
  match kinds() {
    JSError as it => t.print(it.message)
    _ => {}
  }
  match fails_later(5) {
    JSError(name, said) => t.print(\"{name} {said}\")
    _ => {}
  }
  t.print(try later(text: \"slow\", ms: 20))
  const box = try Box(\"one\")
  const _ = try box.put(\"x\")
  const size = try box.put(\"y\")
  t.print(\"{size}\")
}

fn main(t: system.Terminal) exits 1 {
  match run(t) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
",
    );
    let out = the_same(&folder);
    has(&out, "ZOË \"X\" 👋!");
    has(&out, "2.5 9007199254740993 1970-01-02T00:00:00Z");
    has(&out, "RangeError E_LOUD too loud");
    has(&out, "RangeError too late");
    let names = folder.names();
    assert!(names.iter().all(|name| !name.ends_with(".js")), "{names:?}");
}

// @spec WEBJS-013, WEBJS-010
#[test]
fn a_compiled_library_calls_functions_of_the_program() {
    let folder = on_command_line(
        "sorted, caught, afterwards, loud, keep, use_kept, later",
        "error TooLong(word: Text) \"{word} is too long\"

fn size(word: Text) -> Int fails TooLong {
  if word.bytes.count > 3 { fail TooLong(word) }
  word.bytes.count
}
fn long(word: Text) -> Text fails TooLong { fail TooLong(word) }

fn run(t: system.Terminal) fails JSError {
  const words = [\"ccc\", \"a\", \"bb\"]
  t.print((try sorted(words, by: fn(word) { word.bytes.count }, then: fn(word, at) { \"{at}{word}\" })).join(\" \"))
  match sorted(words: [\"a\", \"bbbb\"], by: size) {
    TooLong(word) => t.print(\"long: {word}\")
    JSError as it => t.print(it.message)
    all => t.print(all.join(\" \"))
  }
  match afterwards(what: long, ms: 5) {
    TooLong(word) => t.print(\"later: {word}\")
    JSError as it => t.print(it.message)
    text => t.print(text)
  }
  t.print(try caught(fn(text) { try caught(fn(inner) { try loud(\"{text}{inner}\") }) }))
  const start = \"<\"
  try keep(fn(text) { \"{start}{text}>\" })
  t.print(try use_kept(\"k\"))
  match caught(fn(text) { try later(text, ms: 1) }) {
    JSError as it => t.print(it.message)
    text => t.print(text)
  }
}

fn main(t: system.Terminal) exits 1 {
  match run(t) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
",
    );
    assert_eq!(the_same(&folder), "0a 1bb 2ccc\nlong: bbbb\nlater: x\nAA!\n<k>\ncaught later gives its answer later, and a function given to a library cannot wait for that\n");
}

// @spec WEBJS-042
#[test]
fn many_calls_use_the_memory_of_earlier_ones_again() {
    let folder = on_command_line(
        "loud, Box",
        "fn run(t: system.Terminal) fails JSError {
  var long = \"0123456789\"
  for _ in 1 to 13 { long = \"{long}{long}\" }
  var size = 0
  for _ in 1 to 2_000 {
    size = size + (try loud(long)).bytes.count
    const box = try Box(long)
    size = size + (try box.put(\"x\"))
  }
  t.print(\"{size}\")
}

fn main(t: system.Terminal) exits 1 {
  match run(t) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
",
    );
    let ran = as_file(&folder);
    assert_eq!((ran.code, ran.out.as_str()), (0, "163844000\n"), "{}", ran.err);
}

// @spec WEBJS-040, WEBJS-004
#[test]
fn check_names_a_library_that_cannot_be_compiled_or_started() {
    for (library, why) in [
        ("import path from 'node:path';\nexport const base = (text) => path.basename(text);\n", "needs Node's path"),
        ("const at = location.href;\nexport const base = (text) => at + text;\n", "needs location"),
        ("throw new Error('not today');\n", "cannot start in a .wasm file: not today"),
        ("export const base = new Function('text', ['return', 'text'].join(' '));\n", "cannot start in a .wasm file: "),
    ] {
        let folder = shout(library, "fn base(text: Text) -> Text\n");
        folder.write("try.lid", format!("{TOP}\nimport base from js \"shout\"\n\nfn run(t: system.Terminal) fails JSError {{ t.print(try base(\"a/b\")) }}

fn main(t: system.Terminal) exits 1 {{
  match run(t) {{
    JSError as problem => system.exit(1, saying: problem.message)
  }}
}}\n"));
        let ran = folder.lidra(&["check", "try.lid"]);
        assert_eq!(ran.code, 0, "{}", ran.err);
        assert!(ran.out.contains(&format!("wasm: no, shout {why}")), "{}", ran.out);
        let ran = folder.lidra(&["build", "try.lid", "--wasm"]);
        assert_eq!(ran.code, 1, "{}", ran.out);
        assert!(ran.err.contains(&format!("shout {why}")), "{}", ran.err);
    }
}

// @spec WEBJS-004
#[test]
fn a_compiled_library_says_what_is_not_there() {
    let folder = on_command_line(
        "draw, pid, ask, loud",
        "fn work(t: system.Terminal) fails JSError {
  for said in [heard(fn() { try draw() }), heard(fn() { \"{try pid()}\" }), heard(fn() { try ask(\"http://localhost\") })] { t.print(said) }
  t.print(try loud(\"on\"))
}

fn main(t: system.Terminal) exits 1 {
  match work(t) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

fn heard(run: fn() -> Text fails JSError) -> Text {
  match run() {
    JSError as it => it.message
    text => text
  }
}
",
    );
    let ran = as_file(&folder);
    assert_eq!((ran.code, ran.out.as_str()), (0, "shout needs document, which a .wasm file does not have\nshout needs process, which a .wasm file does not have\nshout needs fetch, which a .wasm file does not have\nON!\n"), "{}", ran.err);
}

// @spec WEBJS-041
#[test]
fn tests_of_a_command_line_program_run_with_the_compiled_libraries() {
    let folder = with_tests(false);
    let ran = tested(&folder, None);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    has(&ran.out, "wasm: 3 tests gave the same.");
    let folder = shout("export const where = () => typeof process;\n", "fn where() -> Text\n");
    folder.write("try.lid", format!("{TOP}\nimport where from js \"shout\"\n\nfn run(t: system.Terminal) fails JSError {{ t.print(try where()) }}

fn main(t: system.Terminal) exits 1 {{
  match run(t) {{
    JSError as problem => system.exit(1, saying: problem.message)
  }}
}}\n\ntest where() == \"object\"\n"));
    let ran = tested(&folder, None);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    has(&ran.err, "  where() gave \"undefined\"");
}

// @spec WEBJS-043
#[test]
fn check_advises_a_test_of_a_compiled_library() {
    let main = "fn run(t: system.Terminal) fails JSError { t.print(try loud(\"a\")) }

fn main(t: system.Terminal) exits 1 {
  match run(t) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}\n";
    let folder = on_command_line("loud", main);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(ran.out.contains("wasm: yes.\nNo test calls shout, and not every call of a compiled library works.\n  try: add a test that calls it, and run lidra test try.lid --wasm\n"), "{}", ran.out);
    folder.write("try.lid", format!("{TOP}\nimport loud from js \"shout\"\n\n{main}\ntest loud(\"a\") == \"A!\"\n"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert!(ran.out.contains("wasm: yes."), "{}", ran.out);
    assert!(!ran.out.contains("No test calls"), "{}", ran.out);
}
