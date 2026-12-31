//! Debugging from an editor: docs/intent/editors. Each test plays the editor.
#![cfg(target_os = "linux")]

mod common;
#[allow(dead_code)]
#[path = "../src/shared/data.rs"]
mod data;

use common::*;
use data::Data;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// Both have to be installed, as CONTRIBUTING.md says.
const DEBUGGERS: [&str; 2] = ["gdb", "lldb"];

/// How long anything may take. The first program of all waits for its runtime.
const PATIENCE: Duration = Duration::from_secs(120);

const SHOP: &str = r#"goal Shop "Add up orders."

module Shop for Shop

import doubled from Prices

type Size = Small | Large(extra: Int)

type Item {
  name: Text
  price: Decimal
  sizes: List<Size>
}

fn total(items: List<Item>, stock: Map<Text, Int>, note: Option<Text>, none: Option<Int>, seen: Set<Int>) -> Decimal {
  var sum: Decimal = 0
  for item in items { sum += item.price }
  const count = stock.count + seen.count
  if note is Some and none is None { sum + count } else { sum }
}

fn main(terminal: Terminal, settings: Settings) {
  const items = [Item(name: "Tea", price: 2.5, sizes: [Small, Large(extra: 3)]), Item(name: "Cup", price: 10, sizes: [])]
  const all = total(items, stock: ["Tea": 3, "Cup": 0], note: Some("hi"), none: None, seen: Set([4, 5]))
  const who = settings.words.join(" ")
  const by = settings.variable("ORDERED_BY") else "nobody"
  terminal.print("{all} {doubled(4)} for {who}")
  terminal.print(by)
}
"#;

const PRICES: &str = r#"goal Prices "Work out prices."

module Prices for Prices

export fn doubled(price: Int) -> Int {
  const more = price * 2
  more
}
test doubled(2) == 4
"#;

const ASK: &str = r#"goal Ask "Greet by name."

module Ask for Ask

fn main(terminal: Terminal) {
  const name = terminal.ask("Name? ") else "nobody"
  terminal.print("Hello, {name}!")
}
"#;

/// Records whose parts have the names that the runtime's own values have, and a function that
/// has no value yet.
const NAMES: &str = r#"goal Names "Keep names."

module Names for Names

type Code { digits: Int }
type Note { letters: Text, size: Int }
type Whole { from: Int, end: Int, whole: Bool }
type Suit { case: Int, of: Int }
type Mark = Plain | Marked(case: Int, of: Int)
type Scan { digits: Option<Int>, power: Int, minus: Bool }

fn main(terminal: Terminal) {
  const code = Code(digits: 7)
  const note = Note(letters: "abc", size: 2)
  const whole = Whole(from: 1, end: 2, whole: true)
  const suit = Suit(case: 3, of: 4)
  const mark: Mark = Marked(case: 5, of: 6)
  const scan = Scan(digits: Some(8), power: 9, minus: true)
  terminal.print("here")
  const twice = fn(of: Int) { of * 2 }
  terminal.print("{twice(code.digits)} {note.letters} {whole.end} {suit.case} {scan.power}")
  if mark is Plain { terminal.print("plain") }
}
"#;

/// An app that opens in a window, unless somebody asks for the terminal.
const TWO: &str = r#"goal Two "Open in either."

app Two for Two on window, terminal
  state many: Int = 0

view Front(it: Two) {
  Page(title: "Two") {
    Words("Hello {it.many}")
  }
}

fn main(screen: Screen) { screen.run(Front) }
"#;

/// An editor with a session of `lidra debug --editor`.
struct Editor {
    lidra: Child,
    to: Option<ChildStdin>,
    from: Receiver<Data>,
    /// What came and was not asked for yet.
    kept: Vec<Data>,
    sent: usize,
    /// What the debug console shows.
    console: String,
    debugger: String,
}

fn number(count: usize) -> Data {
    Data::Number(count.to_string())
}

fn text<'d>(of: &'d Data, name: &str) -> &'d str {
    of.get(name).and_then(Data::text).unwrap_or_default()
}

fn count(of: &Data, name: &str) -> usize {
    match of.get(name) {
        Some(Data::Number(digits)) => digits.parse().unwrap(),
        _ => panic!("no number {name} in {}", of.write()),
    }
}

fn items<'d>(of: &'d Data, name: &str) -> &'d [Data] {
    match of.get(name) {
        Some(Data::Items(items)) => items,
        _ => panic!("no list {name} in {}", of.write()),
    }
}

impl Editor {
    fn start(folder: &Path, temporary: &Path, debugger: &str, words: &[&str]) -> Editor {
        let mut command = Command::new(env!("CARGO_BIN_EXE_lidra"));
        command.args(["debug", "--editor"]).args(words).current_dir(folder);
        command.env("LIDRA_CACHE", env!("CARGO_TARGET_TMPDIR")).env("LIDRA_DEBUGGER", debugger);
        command.env("TMPDIR", temporary).process_group(0);
        let mut lidra = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().unwrap();
        let mut out = BufReader::new(lidra.stdout.take().unwrap());
        let (tell, from) = channel();
        std::thread::spawn(move || loop {
            let mut line = String::new();
            if out.read_line(&mut line).unwrap() == 0 {
                return;
            }
            let size = line.trim_end().strip_prefix("Content-Length: ").unwrap_or_else(|| panic!("not of the protocol: {line:?}")).parse().unwrap();
            out.read_line(&mut line).unwrap();
            let mut body = vec![0; size];
            out.read_exact(&mut body).unwrap();
            let body = String::from_utf8(body).unwrap();
            if tell.send(Data::read(&body).unwrap_or_else(|| panic!("not JSON: {body}"))).is_err() {
                return;
            }
        });
        let to = lidra.stdin.take();
        Editor { lidra, to, from, kept: vec![], sent: 0, console: String::new(), debugger: debugger.into() }
    }

    fn write(&mut self, mut fields: Vec<(String, Data)>) -> usize {
        self.sent += 1;
        fields.insert(0, ("seq".into(), number(self.sent)));
        let body = Data::Fields(fields).write();
        let to = self.to.as_mut().unwrap();
        write!(to, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        to.flush().unwrap();
        self.sent
    }

    fn send(&mut self, command: &str, arguments: Data) -> usize {
        self.write(vec![("type".into(), Data::words("request")), ("command".into(), Data::words(command)), ("arguments".into(), arguments)])
    }

    fn wait(&mut self, what: &str, is_it: impl Fn(&Data) -> bool) -> Data {
        if let Some(at) = self.kept.iter().position(&is_it) {
            return self.kept.remove(at);
        }
        let until = Instant::now() + PATIENCE;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let Ok(message) = self.from.recv_timeout(left) else {
                panic!("{}: no {what}. The console: {}\nWhat came: {}", self.debugger, self.console, Data::Items(self.kept.clone()).write());
            };
            if text(&message, "event") == "output" {
                self.console += text(message.get("body").unwrap(), "output");
            }
            if is_it(&message) {
                return message;
            }
            self.kept.push(message);
        }
    }

    fn answer(&mut self, to: usize) -> Data {
        self.wait(&format!("answer to {to}"), |message| text(message, "type") == "response" && count(message, "request_seq") == to)
    }

    fn event(&mut self, name: &str) -> Data {
        self.wait(name, |message| text(message, "event") == name)
    }

    /// Asks, and gives what a good answer holds.
    fn ask(&mut self, command: &str, arguments: Data) -> Data {
        let asked = self.send(command, arguments);
        let answer = self.answer(asked);
        assert_eq!(answer.get("success"), Some(&Data::Flag(true)), "{}: {command}: {}", self.debugger, answer.write());
        answer.get("body").cloned().unwrap_or(Data::Null)
    }

    /// Asks, and gives why it failed.
    fn fails(&mut self, command: &str, arguments: Data) -> String {
        let asked = self.send(command, arguments);
        let answer = self.answer(asked);
        assert_eq!(answer.get("success"), Some(&Data::Flag(false)), "{}: {command}: {}", self.debugger, answer.write());
        text(&answer, "message").into()
    }

    fn hello(&mut self, has_terminal: bool) -> Data {
        self.ask("initialize", Data::fields([("adapterID", Data::words("lidra")), ("linesStartAt1", Data::Flag(true)), ("supportsVariableType", Data::Flag(true)), ("supportsRunInTerminalRequest", Data::Flag(has_terminal))]))
    }

    /// Sets breakpoints, once the session is ready for them.
    fn stop_at(&mut self, file: &Path, lines: &[usize]) {
        let lines = lines.iter().map(|line| Data::fields([("line", number(*line))])).collect();
        let source = Data::fields([("path", Data::words(file.to_string_lossy()))]);
        let set = self.ask("setBreakpoints", Data::fields([("source", source), ("breakpoints", Data::Items(lines))]));
        for one in items(&set, "breakpoints") {
            assert_eq!(one.get("verified"), Some(&Data::Flag(true)), "{}: {}", self.debugger, one.write());
        }
    }

    fn ready(&mut self) {
        self.ask("configurationDone", Data::Fields(vec![]));
    }

    /// Waits for a stop, and gives the thread and its places.
    fn stopped(&mut self) -> (usize, Vec<Data>) {
        let stop = self.event("stopped");
        let thread = count(stop.get("body").unwrap(), "threadId");
        let stack = self.ask("stackTrace", Data::fields([("threadId", number(thread))]));
        (thread, items(&stack, "stackFrames").to_vec())
    }

    fn opened(&mut self, reference: usize) -> Vec<Data> {
        let found = self.ask("variables", Data::fields([("variablesReference", number(reference))]));
        items(&found, "variables").to_vec()
    }

    /// The values with a name at a place.
    fn values(&mut self, place: &Data) -> Vec<Data> {
        let scopes = self.ask("scopes", Data::fields([("frameId", number(count(place, "id")))]));
        let named = items(&scopes, "scopes").iter().filter(|scope| ["Arguments", "Locals"].contains(&text(scope, "name")));
        named.map(|scope| count(scope, "variablesReference")).collect::<Vec<_>>().into_iter().flat_map(|scope| self.opened(scope)).collect()
    }

    /// A value and all that is in it, as `name = value` with what it opens to in braces.
    fn whole(&mut self, value: &Data) -> String {
        let said = format!("{} = {}", text(value, "name"), text(value, "value"));
        match count(value, "variablesReference") {
            0 => said,
            inside => {
                let parts = self.opened(inside);
                format!("{said} {{{}}}", parts.iter().map(|part| self.whole(part)).collect::<Vec<_>>().join("; "))
            }
        }
    }

    fn go_on(&mut self, thread: usize) {
        // Zed asks for one thread alone, and the rest of the program would stand still.
        self.ask("continue", Data::fields([("threadId", number(thread)), ("singleThread", Data::Flag(true))]));
    }

    /// Ends the session as an editor does, and waits for Lidra to end too.
    fn end(mut self) -> String {
        self.send("disconnect", Data::Fields(vec![]));
        ends(&mut self.lidra);
        std::mem::take(&mut self.console)
    }
}

fn ends(child: &mut Child) {
    let until = Instant::now() + Duration::from_secs(15);
    while child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < until, "Lidra did not end");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A terminal: the side of its screen and keys, and the side of the programs in it.
fn terminal() -> (File, File) {
    extern "C" {
        fn posix_openpt(flags: i32) -> i32;
        fn grantpt(of: i32) -> i32;
        fn unlockpt(of: i32) -> i32;
        fn ptsname(of: i32) -> *const std::ffi::c_char;
    }
    const READ_AND_WRITE: i32 = 2;
    unsafe {
        let ours = posix_openpt(READ_AND_WRITE);
        assert!(ours >= 0 && grantpt(ours) == 0 && unlockpt(ours) == 0);
        let name = std::ffi::CStr::from_ptr(ptsname(ours)).to_str().unwrap();
        let theirs = File::options().read(true).write(true).open(name).unwrap();
        (File::from_raw_fd(ours), theirs)
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        let _ = self.lidra.kill();
        let _ = self.lidra.wait();
    }
}

fn launch<const N: usize>(program: &Path, more: [(&str, Data); N]) -> Data {
    let mut fields = vec![("program".to_string(), Data::words(program.to_string_lossy()))];
    fields.extend(more.into_iter().map(|(name, value)| (name.to_string(), value)));
    Data::Fields(fields)
}

/// The number of the line that holds this text.
fn line_of(code: &str, holds: &str) -> usize {
    1 + code.lines().position(|line| line.contains(holds)).unwrap()
}

/// A folder with programs, and one for what is temporary.
fn shop() -> (Folder, PathBuf, PathBuf) {
    let folder = Folder::new();
    let (code, temporary) = (folder.0.join("my code"), folder.0.join(r#"tempo"ra\ry"#));
    std::fs::create_dir(&code).unwrap();
    std::fs::create_dir(&temporary).unwrap();
    for (name, holds) in [("shop.lid", SHOP), ("prices.lid", PRICES), ("ask.lid", ASK), ("names.lid", NAMES), ("two.lid", TWO)] {
        std::fs::write(code.join(name), holds).unwrap();
    }
    (folder, code, temporary)
}

fn nothing_is_left(temporary: &Path) {
    let until = Instant::now() + Duration::from_secs(15);
    while names(temporary).iter().any(|name| name.starts_with("lidra-")) {
        assert!(Instant::now() < until, "left behind: {:?}", names(temporary));
        std::thread::sleep(Duration::from_millis(20));
    }
}

// @spec EDITOR-001, EDITOR-002, EDITOR-010, EDITOR-020, EDITOR-021, EDITOR-022, EDITOR-023, EDITOR-024, EDITOR-031, EDITOR-032
#[test]
fn an_editor_stops_at_a_line_and_opens_values() {
    for debugger in DEBUGGERS {
        let (folder, code, temporary) = shop();
        // It is started elsewhere, as editors do, with what Zed adds.
        let mut editor = Editor::start(&folder.0, &temporary, debugger, &["-i=dap"]);
        let can = editor.hello(false);
        // Lidra has no exceptions, and the debuggers offer those of C++ and Ada.
        for name in ["supportsRestartRequest", "exceptionBreakpointFilters"] {
            assert_eq!(can.get(name), None, "{debugger}");
        }
        let program = code.join("shop.lid");
        let words = Data::Items(vec![Data::words("Ann"), Data::words("B b")]);
        let around = Data::fields([("ORDERED_BY", Data::words("Coco"))]);
        let launched = editor.send("launch", launch(&program, [("args", words), ("env", around), ("cwd", Data::words(folder.0.to_string_lossy())), ("type", Data::words("lldb-dap"))]));
        editor.event("initialized");
        let line = line_of(SHOP, "const count");
        editor.stop_at(&program, &[line]);
        editor.stop_at(&code.join("prices.lid"), &[line_of(PRICES, "  more")]);
        editor.ready();
        assert_eq!(editor.answer(launched).get("success"), Some(&Data::Flag(true)));

        let (thread, places) = editor.stopped();
        assert_eq!((text(&places[0], "name").contains("total"), count(&places[0], "line")), (true, line), "{debugger}: {}", places[0].write());
        assert_eq!(Path::new(text(places[0].get("source").unwrap(), "path")), program);
        assert!(text(&places[1], "name").contains("main"), "{debugger}: {}", places[1].write());
        for (at, place) in places.iter().enumerate() {
            count(place, "column");
            assert_eq!(text(place, "presentationHint") == "subtle", at > 1, "{debugger}: {}", place.write());
        }
        let values = editor.values(&places[0]);
        let said: Vec<String> = values.iter().map(|value| editor.whole(value)).collect();
        for wanted in [
            r#"stock = ["Tea": 3, "Cup": 0] {"Tea" = 3; "Cup" = 0}"#,
            r#"note = Some("hi") {value = "hi"}"#,
            "none = None",
            "seen = Set([4, 5]) {[0] = 4; [1] = 5}",
            "sum = 12.5",
        ] {
            assert!(said.iter().any(|said| said == wanted), "{debugger}: wanted {wanted} in {said:#?}");
        }
        for (name, of) in [("items", "List<Item>"), ("stock", "Map<Text, Int>"), ("note", "Option<Text>"), ("sum", "Decimal")] {
            let value = values.iter().find(|value| text(value, "name") == name).unwrap();
            assert_eq!(text(value, "type"), of, "{debugger}: {name}");
        }
        // The list was used for the last time above.
        assert!(said.iter().any(|said| said == "items = <no value here: not there yet, or used for the last time above>"), "{debugger}: {said:#?}");
        let values = editor.values(&places[1]);
        let said: Vec<String> = values.iter().map(|value| editor.whole(value)).collect();
        for wanted in [r#"who = "<not there yet>""#, "terminal = <something of the runtime's own>", "settings = <something of the runtime's own>"] {
            assert!(said.iter().any(|said| said == wanted), "{debugger}: wanted {wanted} in {said:#?}");
        }
        let shown = editor.ask("evaluate", Data::fields([("expression", Data::words("stock")), ("context", Data::words("hover")), ("frameId", number(count(&places[0], "id")))]));
        assert_eq!(text(&shown, "result"), r#"["Tea": 3, "Cup": 0]"#, "{debugger}");

        editor.go_on(thread);
        let (thread, places) = editor.stopped();
        assert!(text(places[0].get("source").unwrap(), "path").ends_with("prices.lid"), "{debugger}: {}", places[0].write());
        let more = editor.values(&places[0]);
        assert!(more.iter().any(|value| (text(value, "name"), text(value, "value")) == ("more", "8")), "{debugger}: {}", Data::Items(more).write());
        editor.go_on(thread);
        let ended = editor.event("exited");
        assert_eq!(count(ended.get("body").unwrap(), "exitCode"), 0);
        editor.event("terminated");
        let console = editor.end().replace('\r', "");
        assert_eq!(console, "Lidra builds shop.lid\n16.5 8 for Ann B b\nCoco\n", "{debugger}");
        nothing_is_left(&temporary);
    }
}

// @spec EDITOR-005, EDITOR-022
#[test]
fn a_program_can_stop_where_it_starts_and_a_list_opens() {
    for debugger in DEBUGGERS {
        let (_folder, code, temporary) = shop();
        let mut editor = Editor::start(&code, &temporary, debugger, &[]);
        editor.hello(false);
        // A path as one would type it.
        editor.send("launch", launch(Path::new("shop.lid"), [("stopOnEntry", Data::Flag(true))]));
        editor.event("initialized");
        editor.stop_at(&code.join("shop.lid"), &[line_of(SHOP, "for item in items")]);
        editor.ready();
        let (thread, places) = editor.stopped();
        assert_eq!(count(&places[0], "line"), line_of(SHOP, "const items = "), "{debugger}");
        editor.go_on(thread);
        let (_, places) = editor.stopped();
        let values = editor.values(&places[0]);
        let list = values.iter().find(|value| text(value, "name") == "items").unwrap().clone();
        let tea = r#"[0] = Item(name: "Tea", price: 2.5, sizes: [Small, Large(3)]) {name = "Tea"; price = 2.5; sizes = [Small, Large(3)] {[0] = Small; [1] = Large(3) {extra = 3}}}"#;
        let cup = r#"[1] = Item(name: "Cup", price: 10, sizes: []) {name = "Cup"; price = 10; sizes = []}"#;
        let whole = editor.whole(&list);
        assert!(whole.ends_with(&format!(" {{{tea}; {cup}}}")), "{debugger}: {whole}");
        editor.end();
        nothing_is_left(&temporary);
    }
}

// @spec EDITOR-003, EDITOR-006
#[test]
fn a_program_with_a_problem_does_not_start() {
    let (_folder, code, temporary) = shop();
    let debugger = DEBUGGERS[0];
    let prices = code.join("prices.lid");
    for (old, new, first, more) in [("== 4", "== 5", "prices.lid:9:1: test failed", "doubled(2) gave 4"), ("price * 2", "price * \"2\"", "prices.lid:", "goal Prices")] {
        std::fs::write(&prices, PRICES.replace(old, new)).unwrap();
        let mut editor = Editor::start(&code, &temporary, debugger, &[]);
        editor.hello(true);
        let why = editor.fails("launch", launch(&code.join("shop.lid"), []));
        assert!(why.starts_with(first) && !why.contains('\n'), "{why}");
        let console = editor.end();
        assert!(console.contains(&why) && console.contains(more), "{console}");
        nothing_is_left(&temporary);
    }
    std::fs::write(&prices, PRICES).unwrap();
    let mut editor = Editor::start(&code, &temporary, debugger, &[]);
    editor.hello(true);
    assert!(editor.fails("launch", launch(&prices, [])).contains("there is no main to run"));
    editor.end();

    // The same file again, after a change.
    std::fs::write(&prices, PRICES.replace("price * 2", "price * 2 + 1").replace("== 4", "== 5")).unwrap();
    let mut editor = Editor::start(&code, &temporary, debugger, &[]);
    editor.hello(false);
    editor.send("launch", launch(&code.join("shop.lid"), []));
    editor.event("initialized");
    editor.ready();
    editor.event("terminated");
    let console = editor.end();
    assert!(console.contains("16.5 9 for"), "{console}");
}

// @spec EDITOR-004, EDITOR-011
#[test]
fn what_cannot_be_debugged_is_said() {
    let (_folder, code, temporary) = shop();
    for (command, arguments, wanted) in [
        ("launch", Data::Fields(vec![]), "program"),
        ("launch", launch(Path::new("shop"), []), ".lid"),
        ("launch", launch(Path::new("nowhere.lid"), []), "nowhere.lid"),
        ("attach", Data::fields([("pid", number(1))]), "launch"),
    ] {
        let mut editor = Editor::start(&code, &temporary, DEBUGGERS[0], &[]);
        editor.hello(false);
        let why = editor.fails(command, arguments);
        assert!(why.contains(wanted), "{why}");
        editor.end();
    }
    let mut editor = Editor::start(&code, &temporary, "no_debugger", &[]);
    editor.hello(false);
    let why = editor.fails("launch", launch(&code.join("shop.lid"), []));
    assert!(why.contains("no_debugger, which is not installed"), "{why}");
    let console = editor.end();
    assert!(console.contains("  try: "), "{console}");
}

// @spec EDITOR-030
#[test]
fn a_program_asks_in_the_editors_terminal() {
    for debugger in DEBUGGERS {
        let (_folder, code, temporary) = shop();
        let mut editor = Editor::start(&code, &temporary, debugger, &[]);
        editor.hello(true);
        editor.send("launch", launch(&code.join("ask.lid"), []));
        let asked = editor.wait("terminal", |message| text(message, "command") == "runInTerminal");
        let wanted = asked.get("arguments").unwrap();
        assert_eq!(text(wanted, "kind"), "integrated");
        let words: Vec<&str> = items(wanted, "args").iter().map(|word| word.text().unwrap()).collect();
        let (mut screen, theirs) = terminal();
        let mut inside = Command::new(words[0]);
        inside.args(&words[1..]).stdin(theirs.try_clone().unwrap()).stdout(theirs.try_clone().unwrap()).stderr(theirs);
        let mut holding = inside.spawn().unwrap();
        editor.write(vec![("type".into(), Data::words("response")), ("request_seq".into(), number(count(&asked, "seq"))), ("success".into(), Data::Flag(true)), ("command".into(), Data::words("runInTerminal")), ("body".into(), Data::Fields(vec![]))]);
        editor.event("initialized");
        editor.stop_at(&code.join("ask.lid"), &[line_of(ASK, "terminal.print")]);
        editor.ready();
        let mut keys = screen.try_clone().unwrap();
        let (tell, shown) = channel();
        std::thread::spawn(move || {
            let mut some = [0; 200];
            while let Ok(size @ 1..) = screen.read(&mut some) {
                let _ = tell.send(String::from_utf8_lossy(&some[..size]).into_owned());
            }
        });
        let mut seen = String::new();
        let mut until = |wanted: &str| {
            while !seen.contains(wanted) {
                seen += &shown.recv_timeout(PATIENCE).unwrap_or_else(|_| panic!("{debugger}: no {wanted} in {seen}"));
            }
        };
        until("Name? ");
        // It can be asked to stop while it waits.
        editor.ask("pause", Data::fields([("threadId", number(1))]));
        let (thread, _) = editor.stopped();
        editor.go_on(thread);
        keys.write_all(b"Ann\n").unwrap();
        let (thread, places) = editor.stopped();
        let values = editor.values(&places[0]);
        assert!(values.iter().any(|value| editor.whole(value) == "name = \"Ann\""), "{debugger}: {}", Data::Items(values).write());
        editor.go_on(thread);
        editor.event("terminated");
        until("Hello, Ann!");
        editor.end();
        // The terminal is let go too.
        ends(&mut holding);
        nothing_is_left(&temporary);
    }
}

// @spec EDITOR-030
#[test]
fn an_app_opens_in_the_terminal_when_asked_to() {
    for debugger in DEBUGGERS {
        let (_folder, code, temporary) = shop();
        let mut editor = Editor::start(&code, &temporary, debugger, &[]);
        editor.hello(true);
        let around = Data::fields([("LIDRA_ON", Data::words("terminal"))]);
        editor.send("launch", launch(&code.join("two.lid"), [("env", around)]));
        editor.wait("terminal", |message| text(message, "command") == "runInTerminal");
        editor.end();
        nothing_is_left(&temporary);
    }
}

// @spec EDITOR-022, EDITOR-023
#[test]
fn a_record_opens_whatever_its_parts_are_called() {
    for debugger in DEBUGGERS {
        let (_folder, code, temporary) = shop();
        let mut editor = Editor::start(&code, &temporary, debugger, &[]);
        editor.hello(false);
        editor.send("launch", launch(&code.join("names.lid"), []));
        editor.event("initialized");
        editor.stop_at(&code.join("names.lid"), &[line_of(NAMES, "here")]);
        editor.ready();
        let (_, places) = editor.stopped();
        let values = editor.values(&places[0]);
        let said: Vec<String> = values.iter().map(|value| editor.whole(value)).collect();
        for wanted in [
            "code = Code(7) {digits = 7}",
            r#"note = Note(letters: "abc", size: 2) {letters = "abc"; size = 2}"#,
            "whole = Whole(from: 1, end: 2, whole: true) {from = 1; end = 2; whole = true}",
            "suit = Suit(case: 3, of: 4) {case = 3; of = 4}",
            "mark = Marked(case: 5, of: 6) {case = 5; of = 6}",
            "scan = Scan(digits: Some(8), power: 9, minus: true) {digits = Some(8) {value = 8}; power = 9; minus = true}",
            "twice = <no value here: not there yet, or used for the last time above>",
        ] {
            assert!(said.iter().any(|said| said == wanted), "{debugger}: wanted {wanted} in {said:#?}");
        }
        editor.end();
        nothing_is_left(&temporary);
    }
}

// @spec EDITOR-031
#[test]
fn without_a_terminal_a_question_has_no_answer() {
    for debugger in DEBUGGERS {
        let (_folder, code, temporary) = shop();
        let mut editor = Editor::start(&code, &temporary, debugger, &[]);
        editor.hello(false);
        editor.send("launch", launch(&code.join("ask.lid"), []));
        editor.event("initialized");
        editor.ready();
        editor.event("terminated");
        let console = editor.end();
        assert!(console.contains("Hello, nobody!"), "{debugger}: {console}");
    }
}

/// What of a session is still running, which has the name of the folder in how it was started.
fn running(temporary: &Path) -> Vec<String> {
    let all = ran(Command::new("ps").args(["-eo", "args"])).out;
    all.lines().filter(|line| line.contains(&*temporary.to_string_lossy())).map(String::from).collect()
}

// @spec EDITOR-032
#[test]
fn an_editor_that_is_gone_leaves_nothing_running() {
    for (debugger, how) in DEBUGGERS.iter().flat_map(|debugger| ["it closes", "it kills Lidra", "it stops all"].map(|how| (debugger, how))) {
        let (_folder, code, temporary) = shop();
        let mut editor = Editor::start(&code, &temporary, debugger, &[]);
        editor.hello(false);
        editor.send("launch", launch(&code.join("ask.lid"), [("stopOnEntry", Data::Flag(true))]));
        editor.event("initialized");
        editor.ready();
        editor.stopped();
        assert!(!running(&temporary).is_empty());
        match how {
            "it closes" => drop(editor.to.take()),
            "it kills Lidra" => editor.lidra.kill().unwrap(),
            _ => assert_eq!(ran(Command::new("kill").args(["-TERM", "--", &format!("-{}", editor.lidra.id())])).code, 0),
        }
        ends(&mut editor.lidra);
        nothing_is_left(&temporary);
        assert_eq!(running(&temporary), [""; 0], "{debugger}, {how}");
    }
}
