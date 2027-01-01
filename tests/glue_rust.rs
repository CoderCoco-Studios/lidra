//! Functions of the program that Rust libraries run, and Rust functions that wait.

mod common;
use common::*;
use std::fs;

const LIST: &str = r##"
use std::error::Error;
use std::fmt;

pub struct Word { text: String }
impl Word {
    pub fn new(text: &str) -> Word { Word { text: text.into() } }
    pub fn text(&self) -> &str { &self.text }
    pub fn add(&mut self, more: &str) { self.text += more }
    pub fn each(&self, mut run: impl FnMut(char)) { for letter in self.text.chars() { run(letter) } }
    pub fn changed(&mut self, by: impl Fn(&str) -> String) { self.text = by(&self.text) }
    pub fn grown(&mut self, by: impl FnOnce(&mut Word)) { by(self) }
}

pub fn joined(parts: &[&str]) -> String { parts.join("-") }
pub fn picked<F: Fn(&str) -> bool>(all: Vec<String>, keep: F) -> Vec<String> { all.into_iter().filter(|one| keep(one)).collect() }
pub fn sorted(mut all: Vec<String>, by: &dyn Fn(&str, &str) -> std::cmp::Ordering) -> Vec<String> { all.sort_by(|a, b| by(a, b)); all }
pub fn boxed(of: i64, by: Box<dyn Fn(i64) -> i64>) -> i64 { by(by(of)) }
pub fn first(words: &[&Word], less: fn(i64) -> i64) -> i64 { less(words.len() as i64) }
pub fn swapped(of: &Word, by: impl Fn(&Word) -> Word) -> String { by(of).text }
pub fn shown(of: &Word, by: impl Fn(&Word) -> &str) -> usize { by(of).len() }
pub fn renamed(all: Vec<String>, by: impl Fn(&str) -> Result<String, Box<dyn Error>>) -> Result<Vec<String>, Box<dyn Error>> {
    let mut made = vec![];
    for one in all { made.push(by(&one).map_err(|why| Box::new(Renaming(one, why)))?) }
    Ok(made)
}
#[derive(Debug)]
pub struct Renaming(String, Box<dyn Error>);
impl fmt::Display for Renaming { fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result { write!(to, "renaming {}", self.0) } }
impl Error for Renaming { fn source(&self) -> Option<&(dyn Error + 'static)> { Some(&*self.1) } }
pub fn passed<E>(by: impl Fn(i64) -> Result<i64, E>) -> Result<i64, E> { by(1) }
pub fn worded(by: impl Fn(i64) -> Result<i64, String>) -> Result<i64, String> { by(1).map_err(|why| format!("no: {why}")) }
pub fn checked(all: Vec<String>, check: impl Fn(&str) -> std::io::Result<()>) -> usize { all.iter().filter(|one| check(one).is_ok()).count() }

pub struct Keeper { it: Box<dyn Fn(&str) -> String> }
impl Keeper {
    pub fn new(it: impl Fn(&str) -> String + 'static) -> Keeper { Keeper { it: Box::new(it) } }
    pub fn used(&self, text: &str) -> String { (self.it)(text) }
}
#[derive(Default)]
pub struct Bell { all: Vec<Box<dyn Fn() -> String>> }
impl Bell {
    pub fn hang(&mut self, run: impl Fn() -> String + 'static) { self.all.push(Box::new(run)) }
    pub fn ring(&self) -> Vec<String> { self.all.iter().map(|run| run()).collect() }
}
pub fn aside(count: i64, run: impl Fn(i64) -> i64 + Send + Sync) -> i64 {
    std::thread::scope(|all| {
        let run = &run;
        let made: Vec<_> = (0..count).map(|at| all.spawn(move || run(at))).collect();
        made.into_iter().map(|one| one.join().unwrap()).sum()
    })
}

/// What stands for a match.
pub trait Stands { fn stand(&mut self, it: &Found<'_>) -> String; }
impl Stands for &str { fn stand(&mut self, _: &Found<'_>) -> String { self.to_string() } }
impl<F, T> Stands for F where F: FnMut(&Found<'_>) -> T, T: AsRef<str> { fn stand(&mut self, it: &Found<'_>) -> String { self(it).as_ref().into() } }
pub struct Found<'t> { text: &'t str, at: usize }
impl<'t> Found<'t> { pub fn text(&self) -> &'t str { self.text } pub fn at(&self) -> usize { self.at } pub fn part(&self, size: usize) -> Found<'t> { Found { text: &self.text[..size], at: self.at } } }
pub fn replaced(text: &str, mut by: impl Stands) -> String {
    let owned = text.to_string();
    owned.split(' ').enumerate().map(|(at, text)| by.stand(&Found { text, at })).collect::<Vec<_>>().join(" ")
}
pub fn nested(run: impl Fn(&dyn Fn())) { run(&|| ()) }
"##;

const LATER: &str = r##"
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Twice(bool);
impl Future for Twice {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, c: &mut Context<'_>) -> Poll<()> {
        if self.0 { return Poll::Ready(()) }
        self.0 = true;
        c.waker().wake_by_ref();
        Poll::Pending
    }
}
pub async fn doubled(of: i64) -> i64 { Twice(false).await; of * 2 }
pub fn tripled(of: i64) -> impl Future<Output = i64> { async move { Twice(false).await; of * 3 } }
pub async fn never() { std::future::pending::<()>().await }
pub async fn asked(of: i64, by: impl Fn(i64) -> i64) -> i64 { Twice(false).await; by(of) }
pub async fn refused(why: &str) -> Result<i64, String> { Twice(false).await; Err(why.into()) }
pub struct Line { sent: Vec<String> }
impl Line {
    pub fn new() -> Line { Line { sent: vec![] } }
    pub async fn send(&mut self, it: &str) -> usize { Twice(false).await; self.sent.push(it.into()); self.sent.len() }
}
"##;

const SLOW: &str = r##"
use std::sync::OnceLock;
use std::time::Duration;
use tokio::sync::mpsc;

pub async fn slept(ms: u64) -> u64 { tokio::time::sleep(Duration::from_millis(ms)).await; ms }
/// Goes through something that another call started.
static LINE: OnceLock<mpsc::Sender<(i64, tokio::sync::oneshot::Sender<i64>)>> = OnceLock::new();
pub async fn asked_aside(of: i64) -> i64 {
    let line = LINE.get_or_init(|| {
        let (to, mut from) = mpsc::channel::<(i64, tokio::sync::oneshot::Sender<i64>)>(4);
        tokio::spawn(async move { while let Some((of, back)) = from.recv().await { let _ = back.send(of + 1); } });
        to
    });
    let (to, back) = tokio::sync::oneshot::channel();
    line.send((of, to)).await.unwrap();
    back.await.unwrap()
}
pub fn counted(most: i64) -> impl futures_core::Stream<Item = i64> {
    let mut at = 0;
    Counted { at, to: most, wait: None }
}
pub struct Counted { at: i64, to: i64, wait: Option<std::pin::Pin<Box<tokio::time::Sleep>>> }
impl futures_core::Stream for Counted {
    type Item = i64;
    fn poll_next(mut self: std::pin::Pin<&mut Self>, c: &mut std::task::Context<'_>) -> std::task::Poll<Option<i64>> {
        use std::future::Future;
        let mut wait = self.wait.take().unwrap_or_else(|| Box::pin(tokio::time::sleep(Duration::from_millis(1))));
        if wait.as_mut().poll(c).is_pending() { self.wait = Some(wait); return std::task::Poll::Pending }
        if self.at == self.to { return std::task::Poll::Ready(None) }
        self.at += 1;
        std::task::Poll::Ready(Some(self.at))
    }
}
"##;

const NETWORK: &str = "  access Network\n";
const UNSAFE: &str = "  unsafe \"It is tried.\"\n";
const TOGETHER: &str = "  access Network\n  together\n";
/// Sealed into the program, in a helper, and with nothing between.
const PLACES: [&str; 3] = ["", NETWORK, UNSAFE];

struct Of(&'static str, &'static str, &'static str);
const OF_LIST: Of = Of("list", LIST, "");
const OF_LATER: Of = Of("later", LATER, "");
const OF_SLOW: Of = Of("slow", SLOW, "tokio = { version = \"1\", features = [\"sync\", \"time\", \"rt\"] }\nfutures-core = \"0.3\"\n");

fn folder(of: &Of, names: &str, says: &str, code: &str) -> Folder {
    let Of(name, text, needs) = of;
    let folder = Folder::new();
    fs::create_dir_all(folder.0.join(name).join("src")).unwrap();
    folder.write(&format!("{name}/Cargo.toml"), format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{needs}"));
    folder.write(&format!("{name}/src/lib.rs"), text);
    folder.write("project.lid", format!("project Try\n  rust \"{name}\" 0.1.0 from \"{name}\"\n"));
    folder.write("try.lid", format!("{TOP}\nimport {names} from rust \"{name}\"\n{says}\n{code}"));
    folder
}

fn main_of(lines: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("  {line}\n")).collect();
    format!("fn run(terminal: system.Terminal) fails RustError {{\n{lines}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    RustError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

fn typings(folder: &Folder, of: &Of) -> String {
    fs::read_to_string(folder.0.join(format!("typings/{}.rust.types.lid", of.0))).unwrap_or_default()
}

/// Checks and runs a program, and gives its typings and what it prints.
#[track_caller]
fn runs(of: &Of, names: &str, says: &str, code: &str) -> (String, String) {
    let folder = folder(of, names, says, code);
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{says}{}{}", checked.err, typings(&folder, of));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!(ran.code, 0, "{says}{}{}", ran.out, ran.err);
    // What is sealed there although it says `unsafe` stops at an error as a sealed one does.
    if says != UNSAFE || !["boxed, joined, Word", "aside", "Word"].contains(&names) {
        same_as_wasm(&folder, &ran);
    }
    (typings(&folder, of), ran.out)
}

// @spec RUST-017, GLUE-001, GLUE-003
#[test]
fn a_crate_runs_a_function_of_the_program() {
    for says in PLACES {
        let (typings, out) = runs(&OF_LIST, "picked, sorted, boxed, swapped, shown, Word", says, &main_of("\
const least = 1
const long = try picked(all: [\"a\", \"bcd\", \"ef\"], keep: fn(word) { word.characters.count > least })
terminal.print(long.join(\" \"))
terminal.print((try sorted(all: [\"pear\", \"fig\"], by: fn(a, b) { a.characters.count - b.characters.count })).join(\" \"))
const twice = try boxed(of: 3, by: fn(it) { it * least + 1 })
terminal.print(\"{twice}\")
const word = try Word.new(\"fig\")
try word.each(fn(letter) { terminal.print(letter) })
terminal.print(try swapped(of: word, by: fn(it) { try Word.new(\"{try it.text()}s\") }))
const size = try shown(of: word, by: fn(it) { \"{try it.text()}!!\" })
terminal.print(\"{size}\")
try word.changed(fn(text) { text.uppercase() })
try word.grown(fn(it) { try it.add(\"S\") })
terminal.print(try word.text())"));
        assert_eq!(out, "bcd ef\nfig pear\n5\nf\ni\ng\nfigs\n5\nFIGS\n", "{says}");
        for line in ["fn picked(all: List<Text>, keep: fn(Text) -> Bool) -> List<Text>", "fn sorted(all: List<Text>, by: fn(first: Text, second: Text) -> Int) -> List<Text>", "fn Word.each(run: fn(Text))", "fn Word.grown(by: fn(Word))"] {
            assert!(typings.contains(line), "no {line} in {typings}");
        }
    }
}

const LATE: &str = "error TooLate(name: Text) \"{name} is too late.\"\n\nfn rename(name: Text) -> Text fails TooLate {\n  if name == \"b\" { fail TooLate(name) }\n  \"{name}{name}\"\n}\n\nfn one(of: Int) -> Int fails TooLate {\n  if of == 1 { fail TooLate(\"one\") }\n  of\n}\n\n";

/// A `main` that ends the program with the error of `run`.
const ENDING: &str = "fn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    RustError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";

/// Prints what each call gives, or the error that it ends with.
fn tells(calls: &[&str]) -> String {
    let calls: String = calls.iter().map(|call| format!("  match {call} {{\n    it => terminal.print(\"made {{it{}}}\")\n    TooLate as it => terminal.print(\"own: {{it.message}}\")\n    RustError as it => terminal.print(\"{{it.name}}: {{it.message}}\")\n  }}\n", if call.starts_with("renamed") { ".count" } else { "" })).collect();
    format!("{LATE}fn run(terminal: system.Terminal) fails RustError {{\n  const word = try Word.new(\"still\")\n{calls}  terminal.print(try joined([\"it\", \"goes\", \"on\"]))\n")
}

// @spec GLUE-006, GLUE-007
#[test]
fn an_error_that_the_crate_lets_through_is_the_programs_own() {
    let code = tells(&["renamed(all: [\"a\", \"b\"], by: rename)", "passed(one)", "worded(one)", "checked(all: [\"a\", \"b\", \"c\"], check: fn(it) { const _ = try rename(it) })"]) + "  terminal.print(try word.text())\n}\n\n" + ENDING;
    for says in PLACES {
        assert_eq!(runs(&OF_LIST, "renamed, passed, worded, checked, joined, Word", says, &code).1, "own: b is too late.\nown: one is too late.\nown: one is too late.\nmade 2\nit-goes-on\nstill\n", "{says}");
    }
}

// @spec GLUE-008, GLUE-009
#[test]
fn an_error_that_the_crate_has_no_room_for_stops_its_call() {
    let code = tells(&["boxed(of: 1, by: one)"]) + "  match word.text() {\n    it => terminal.print(it)\n    RustError as it => terminal.print(\"{it.name}: {it.message}\")\n  }\n}\n\n" + ENDING;
    for says in PLACES {
        let kept = if says.is_empty() { "LibraryRestarted: the library has restarted since this was made, so it is gone" } else { "still" };
        assert_eq!(runs(&OF_LIST, "boxed, joined, Word", says, &code).1, format!("own: one is too late.\nit-goes-on\n{kept}\n"), "{says}");
    }
}

// @spec GLUE-005
#[test]
fn a_crate_that_asks_from_several_threads_waits_its_turn() {
    let code = main_of("const all = try aside(count: 20, run: fn(at) { at * 2 })
terminal.print(\"{all}\")");
    for says in [NETWORK, UNSAFE, TOGETHER] {
        assert_eq!(runs(&OF_LIST, "aside", says, &code).1, "380\n", "{says}");
    }
}

// @spec GLUE-004
#[test]
fn a_function_that_the_crate_kept_runs_in_a_later_call() {
    let code = main_of("\
const end = \"!\"
const kept = try Keeper.new(fn(text) { \"{text}{end}\" })
terminal.print(try kept.used(\"now\"))
terminal.print(try kept.used(\"then\"))");
    for says in PLACES {
        assert_eq!(runs(&OF_LIST, "Keeper", says, &code).1, "now!\nthen!\n", "{says}");
    }
    let code = format!("{LATE}fn run(terminal: system.Terminal) fails RustError, TooLate {{\n  const kept = try Keeper.new(rename)\n  match kept.used(\"b\") {{\n    it => terminal.print(it)\n    RustError as it => terminal.print(\"{{it.name}}: {{it.message}}\")\n  }}\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    RustError | TooLate as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n").replace("fn one(of: Int) -> Int fails TooLate {\n  if of == 1 { fail TooLate(\"one\") }\n  of\n}\n\n", "");
    for says in PLACES {
        assert_eq!(runs(&OF_LIST, "Keeper", says, &code).1, "TooLate: b is too late.\n", "{says}");
    }
}

// @spec GLUE-002, GLUE-010, GLUE-011
#[test]
fn what_was_only_lent_ends_with_the_function() {
    let code = |keeps: &str| main_of(&format!("\
terminal.print(try replaced(text: \"a b\", by: \"x\"))
const bell = try Bell.default()
const made = try replaced_with(text: \"one two\", by: fn(found) {{
  const second = try found.part(2)
  const text = try joined([found.text(), second.text()])
  {keeps}
  \"{{try found.at()}}{{text}}\"
}})
terminal.print(made)
match bell.ring() {{
  all => terminal.print(all.join(\" \"))
  RustError as it => terminal.print(\"{{it.name}}: {{it.message}}\")
}}"));
    for says in PLACES {
        let (typings, out) = runs(&OF_LIST, "replaced, replaced_with, joined, Bell", says, &code("try bell.hang(fn() { text })"));
        assert_eq!(out, "x x\n0one-on 1two-tw\none-on two-tw\n", "{says}");
        for keeps in ["found", "second"] {
            let (_, out) = runs(&OF_LIST, "replaced, replaced_with, joined, Bell", says, &code(&format!("try bell.hang(fn() {{ try {keeps}.text() }})")));
            assert_eq!(out, "x x\n0one-on 1two-tw\nEnded: this Found was only lent to a function, which is over\n", "{says}");
        }
        assert!(typings.contains("fn replaced_with \"replaced\"(text: Text, by: fn(Found) -> Text) -> Text"), "{typings}");
    }
}

// @spec GLUE-012
#[test]
fn what_the_call_is_changing_cannot_be_used() {
    let code = main_of("\
const word = try Word.new(\"a\")
match word.changed(fn(_) { try word.text() }) {
  RustError as it => terminal.print(\"{it.name}: {it.message}\")
}
terminal.print(try word.text())");
    for says in [NETWORK, UNSAFE] {
        assert_eq!(runs(&OF_LIST, "Word", says, &code).1, "InUse: this Word is being changed by the call that runs this function\na\n", "{says}");
    }
}

// @spec GLUE-018, GLUE-020
#[test]
fn only_what_the_program_calls_gets_glue() {
    let mine = folder(&OF_LIST, "joined, picked", "", &main_of("terminal.print((try picked(all: [\"a\"], keep: fn(_) { true })).join(\"\"))\nterminal.print(try joined([\"b\"]))"));
    // What stands here makes the crate another one, so that its glue is new.
    mine.write("list/src/more.rs", format!("// {}", mine.0.display()));
    let ran = mine.lidra(&["check", "try.lid"]);
    assert!(ran.code == 0 && ran.err.lines().any(|said| said == "Writing glue for list: picked"), "{}", ran.err);
    assert!(!mine.lidra(&["check", "try.lid"]).err.contains("glue"));
    let said = folder(&OF_LIST, "nested", "", &main_of("try nested(fn(_) { })")).lidra(&["check", "try.lid"]).err;
    assert!(said.contains("list's nested cannot be called directly: it takes a function that takes a function"), "{said}");
    let said = folder(&OF_LIST, "first", "", &main_of("try first(fn(_) { })")).lidra(&["check", "try.lid"]).err;
    assert!(said.contains("list's first cannot be called directly: it takes a plain pointer to a function, which has no room for one of the program's"), "{said}");
}

// @spec RUST-016, GLUE-014, GLUE-015
#[test]
fn a_call_to_an_async_function_waits_for_its_result() {
    let code = main_of("\
terminal.print(\"{try doubled(2)} {try tripled(2)}\")
const inside = try asked(of: 5, by: fn(it) { try doubled(it + 1) })
terminal.print(\"{inside}\")
const line = try Line.new()
const _ = try line.send(\"a\")
const sent = try line.send(\"b\")
terminal.print(\"{sent}\")
match refused(\"no\") {
  it => terminal.print(\"{it}\")
  RustError as it => terminal.print(it.message)
}");
    for says in PLACES {
        let (typings, out) = runs(&OF_LATER, "doubled, tripled, asked, refused, Line", says, &code);
        assert_eq!(out, "4 6\n12\n2\nno\n", "{says}");
        assert!(typings.contains("fn doubled(of: Int) -> Int") && typings.contains("fn Line.send(it: Text) -> Int"), "{typings}");
    }
    let code = "fn main(terminal: system.Terminal) {\n  match never() {\n    RustError as it => terminal.print(it.name)\n  }\n}\n";
    assert_eq!(runs(&OF_LATER, "never", "", code).1, "Deadlock\n");
}

// @spec GLUE-015, GLUE-016
#[test]
fn a_crate_that_uses_tokio_waits_on_it() {
    let code = main_of("\
terminal.print(\"{try slept(5)}\")
terminal.print(\"{try asked_aside(1)} {try asked_aside(2)}\")
const all = try counted(3)
terminal.print(all.map(fn(it) { \"{it}\" }).join(\" \"))");
    for says in PLACES {
        assert_eq!(runs(&OF_SLOW, "slept, asked_aside, counted", says, &code).1, "5\n2 3\n1 2 3\n", "{says}");
    }
}

// @spec GLUE-017
#[test]
fn several_calls_wait_at_the_same_time() {
    let code = "fn run(terminal: system.Terminal, clock: system.Clock) fails RustError {\n  const start = clock.now()\n  together {\n    const a = try slept(400)\n    const b = try slept(400)\n    const c = try slept(400)\n  }\n  const quick = clock.now() - start < 1.seconds\n  terminal.print(if quick { \"{a + b + c} quick\" } else { \"slow\" })\n}\n\nfn main(terminal: system.Terminal, clock: system.Clock) exits 1 {\n  match run(terminal, clock) {\n    RustError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    assert_eq!(runs(&OF_SLOW, "slept", TOGETHER, code).1, "1200 quick\n");
}

/// A stop or a bug inside a function goes on only after the crate's own call is over.
// @spec GLUE-008
#[test]
fn a_bug_or_a_stop_inside_a_function_leaves_the_crate_well() {
    let code = "fn wait(clock: system.Clock, all: List<Text>) -> List<Text> fails RustError {\n  try picked(all: all, keep: fn(_) {\n    clock.wait(5.seconds)\n    true\n  })\n}\n\nfn run(terminal: system.Terminal, clock: system.Clock) fails RustError {\n  match clock.within(limit: 50.milliseconds, do: fn() { try wait(clock, all: [\"a\"]) }) {\n    it => terminal.print(it.join(\"\"))\n    TooSlow => terminal.print(\"too slow\")\n    RustError as it => terminal.print(it.message)\n  }\n  terminal.print(try joined([\"still\", \"here\"]))\n  const _ = try picked(all: [\"a\"], keep: fn(_) { bug \"On purpose.\" })\n}\n\nfn main(terminal: system.Terminal, clock: system.Clock) exits 1 {\n  match run(terminal, clock) {\n    RustError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    for says in PLACES {
        let folder = folder(&OF_LIST, "picked, joined", says, code);
        let checked = folder.lidra(&["check", "try.lid"]);
        assert_eq!(checked.code, 0, "{says}{}", checked.err);
        let ran = folder.lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.out.as_str()), (101, "too slow\nstill-here\n"), "{says}{}", ran.err);
        same_as_wasm(&folder, &ran);
        assert!(ran.err.contains("On purpose."), "{}", ran.err);
    }
}

// @spec GLUE-022
#[test]
fn a_sort_in_a_helper_is_warned_about() {
    let code = "fn run(terminal: system.Terminal) fails RustError {\n  const all = try sorted(all: [\"b\", \"a\"], by: fn(one, other) { if one < other { -1 } else { 1 } })\n  terminal.print(all.join(\" \"))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    RustError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    for says in PLACES {
        let checked = folder(&OF_LIST, "sorted", says, code).lidra(&["check", "try.lid"]);
        assert_eq!(checked.code, 0, "{}", checked.err);
        let warning = "warning: sorted runs in a helper, so each time it compares two things it crosses to this program and back, about 30 microseconds\n";
        assert_eq!(checked.err.contains(warning), says == NETWORK, "{says}{}", checked.err);
        assert_eq!(checked.err.contains("sorted_by"), says == NETWORK, "{says}{}", checked.err);
    }
}
