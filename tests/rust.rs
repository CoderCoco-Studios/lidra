//! Rust libraries, called as they are.

mod common;
use common::*;
use std::fs;

const THING: &str = r##"
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::str::FromStr;
use std::time::Duration;

/// A version of something.
#[derive(Debug, Clone, PartialEq)]
pub struct Version { pub major: u64, minor: u64 }
#[derive(Debug, PartialEq)]
pub enum BadVersion { Empty, NotANumber(String) }
impl fmt::Display for BadVersion {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        match self { BadVersion::Empty => write!(to, "there is nothing"), BadVersion::NotANumber(it) => write!(to, "{it} is no number") }
    }
}
impl std::error::Error for BadVersion {}
impl fmt::Display for Version {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result { write!(to, "{}.{}", self.major, self.minor) }
}
impl FromStr for Version {
    type Err = BadVersion;
    fn from_str(text: &str) -> Result<Self, BadVersion> { Version::parse(text) }
}
impl Version {
    pub fn parse(text: &str) -> Result<Version, BadVersion> {
        if text.is_empty() { return Err(BadVersion::Empty) }
        let part = |it: &str| it.parse().map_err(|_| BadVersion::NotANumber(it.into()));
        let (major, minor) = text.split_once('.').unwrap_or((text, "0"));
        Ok(Version { major: part(major)?, minor: part(minor)? })
    }
    pub fn minor(&self) -> u64 { self.minor }
    pub fn is_newer(&self, than: &Version) -> bool { (self.major, self.minor) > (than.major, than.minor) }
    pub fn grow(&mut self, by: u64) { self.major += by }
    pub fn into_parts(self) -> Vec<u64> { vec![self.major, self.minor] }
}

pub trait Loud { fn loud(&self) -> String; fn louder(&self) -> String { self.loud() + "!" } }
impl Loud for Version { fn loud(&self) -> String { format!("VERSION {self}") } }

pub fn slugify<S: AsRef<str>>(text: S) -> String { text.as_ref().to_lowercase().replace(' ', "-") }
pub fn join(words: &[&str], with: char) -> String { words.join(&with.to_string()) }
pub fn sizes(a: u8, b: i16, c: u32, d: i64, e: f32, f: f64, g: usize) -> f64 { a as f64 + b as f64 + c as f64 + d as f64 + e as f64 + f + g as f64 }
pub fn tiny(of: i64) -> i8 { of as i8 }
pub fn find(text: &str, letter: char) -> Option<usize> { text.find(letter) }
pub fn or_empty(text: Option<&str>) -> String { text.unwrap_or("empty").into() }
pub fn reversed(bytes: &[u8]) -> Vec<u8> { bytes.iter().rev().copied().collect() }
pub fn counted(words: Vec<String>) -> BTreeMap<String, u32> { let mut made = BTreeMap::new(); for word in words { *made.entry(word).or_insert(0) += 1 } made }
pub fn total(of: HashMap<String, i64>) -> i64 { of.values().sum() }
pub fn odd(of: HashSet<i32>) -> HashSet<i32> { of.into_iter().filter(|it| it % 2 != 0).collect() }
pub fn twice(of: Duration) -> Duration { of * 2 }
pub fn words<'t>(text: &'t str) -> impl Iterator<Item = &'t str> { text.split(' ') }
pub fn nested(of: Vec<Vec<Option<i32>>>) -> Vec<Option<Vec<i32>>> { of.into_iter().map(|it| it.into_iter().collect()).collect() }

#[derive(Debug, Clone)]
pub struct Spot { pub x: f64, pub y: f64, pub label: Option<String> }
pub fn turned(at: Spot) -> Spot { Spot { x: at.y, y: at.x, label: at.label } }
pub fn middle(of: &[Spot]) -> Spot { let n = of.len() as f64; Spot { x: of.iter().map(|it| it.x).sum::<f64>() / n, y: of.iter().map(|it| it.y).sum::<f64>() / n, label: None } }

#[derive(Debug, Clone)]
pub enum Form { Empty, Circle(f64), Box { wide: f64, high: f64 } }
pub fn area(of: Form) -> f64 { match of { Form::Empty => 0.0, Form::Circle(r) => r * r * 3.0, Form::Box { wide, high } => wide * high } }
pub fn grown(of: Form) -> Form { match of { Form::Empty => Form::Circle(1.0), Form::Circle(r) => Form::Box { wide: r, high: r }, other => other } }

/// A piece of a text, which it points into.
pub struct Piece<'t> { text: &'t str, start: usize }
impl<'t> Piece<'t> { pub fn as_str(&self) -> &'t str { self.text } pub fn start(&self) -> usize { self.start } }
pub struct Finder { what: String }
impl Finder {
    pub fn new(what: &str) -> Finder { Finder { what: what.into() } }
    pub fn first<'t>(&self, text: &'t str) -> Option<Piece<'t>> { text.find(&self.what).map(|start| Piece { text: &text[start..start + self.what.len()], start }) }
    pub fn all<'t>(&'t self, text: &'t str) -> Pieces<'t> { Pieces { finder: self, text, at: 0 } }
}
pub struct Pieces<'t> { finder: &'t Finder, text: &'t str, at: usize }
impl<'t> Iterator for Pieces<'t> {
    type Item = Piece<'t>;
    fn next(&mut self) -> Option<Piece<'t>> { let start = self.at + self.text[self.at..].find(&self.finder.what)?; self.at = start + self.finder.what.len(); Some(Piece { text: &self.text[start..self.at], start }) }
}

pub struct Numbers<'t> { rest: std::str::Split<'t, char> }
impl<'t> Iterator for Numbers<'t> { type Item = Result<u64, BadVersion>; fn next(&mut self) -> Option<Self::Item> { self.rest.next().map(|it| it.parse().map_err(|_| BadVersion::NotANumber(it.into()))) } }
pub fn numbers(text: &str) -> Numbers<'_> { Numbers { rest: text.split(' ') } }
pub fn versions<'t>(text: &'t str) -> impl Iterator<Item = Result<Version, BadVersion>> + 't { text.split(' ').map(Version::parse) }

pub struct Shelf { all: Vec<Key> }
impl Shelf { pub fn new() -> Shelf { Shelf { all: vec![Key::new("a"), Key::new("b")] } } }
impl IntoIterator for Shelf { type Item = Key; type IntoIter = std::vec::IntoIter<Key>; fn into_iter(self) -> Self::IntoIter { self.all.into_iter() } }

pub trait Fills { fn fill(self) -> String; }
impl Fills for &str { fn fill(self) -> String { self.into() } }
impl<F: FnMut() -> String> Fills for F { fn fill(mut self) -> String { self() } }
pub fn filled(with: impl Fills) -> String { with.fill() + "!" }
pub trait Shout { fn shouted(&self, times: usize) -> String; }
impl Shout for str { fn shouted(&self, times: usize) -> String { self.to_uppercase().repeat(times) } }
pub const MOST: u32 = 7;
impl Version { pub fn weighed<T: Copy + std::ops::Add>(&self, by: T) -> T { by } }

/// Cannot be copied.
pub struct Key { of: String }
impl Key { pub fn new(of: &str) -> Key { Key { of: of.into() } } pub fn spend(self) -> String { self.of } pub fn shown(&self) -> &str { &self.of } }

pub fn give_up(why: &str) -> i32 { panic!("it is {why}") }
pub fn count_lines(path: &str) -> std::io::Result<usize> { Ok(std::fs::read_to_string(path)?.lines().count()) }
pub fn endless(n: u64) -> u64 { let mut at = n; loop { at = at.wrapping_mul(31).wrapping_add(1); if at == 0 && n == 0 { return at } } }
pub fn put_all<T: fmt::Debug + Copy + std::ops::Add>(them: &[T]) -> String { format!("{them:?}") }
pub fn write_to(text: &str, mut into: impl std::io::Write) -> std::io::Result<()> { into.write_all(text.as_bytes()) }
pub fn read_from(mut from: impl std::io::Read) -> std::io::Result<String> { let mut made = String::new(); from.read_to_string(&mut made)?; Ok(made) }
"##;

fn folder(names: &str, says: &str, code: &str) -> Folder {
    let folder = Folder::new();
    fs::create_dir_all(folder.0.join("thing/src")).unwrap();
    folder.write("thing/Cargo.toml", "[package]\nname = \"thing\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    folder.write("thing/src/lib.rs", THING);
    folder.write("project.lid", "project Try\n  rust \"thing\" 0.1.0 from \"thing\"\n");
    folder.write("try.lid", format!("{TOP}\nimport {names} from rust \"thing\"\n{says}\n{code}"));
    folder
}

const FILE: &str = "typings/thing.rust.types.lid";

fn main_of(lines: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("  {line}\n")).collect();
    format!("fn run(terminal: system.Terminal) fails RustError {{\n{lines}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    RustError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

/// Checks and runs a program, and gives what it prints and its typings.
fn runs(names: &str, says: &str, code: &str) -> (String, String) {
    let folder = folder(names, says, code);
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.err, fs::read_to_string(folder.0.join(FILE)).unwrap_or_default());
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    same_as_wasm(&folder, &ran);
    (ran.out, fs::read_to_string(folder.0.join(FILE)).unwrap())
}

fn problems(names: &str, says: &str, code: &str) -> String {
    let ran = folder(names, says, code).lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    ran.err
}

// @spec RUST-001, RUST-003
#[test]
fn numbers_texts_and_what_may_be_missing_cross() {
    let (out, typings) = runs("slugify, join, sizes, find, or_empty, reversed", "", &main_of("\
terminal.print(try slugify(\"Hello Wörld\"))
terminal.print(try join(words: [\"a\", \"b\"], with_: \"-\"))
terminal.print(\"{try sizes(a: 200, b: -5, c: 70000, d: -1, e: 0.5, f: 0.25, g: 3)}\")
const there = try find(text: \"abc\", letter: \"c\")
const missing = try find(text: \"abc\", letter: \"z\")
terminal.print(\"{there else 9} {missing else 9}\")
const full = try or_empty(text: \"full\")
terminal.print(\"{try or_empty()} {full}\")
const bytes = try reversed(\"abc\".bytes)
terminal.print(\"{bytes.count} {bytes[0] else 0}\")"));
    assert_eq!(out, "hello-wörld\na-b\n70197.75\n2 9\nempty full\n3 99\n");
    for line in ["fn slugify(text: Text) -> Text", "fn join(words: List<Text>, with_: Text) -> Text", "fn find(text: Text, letter: Text) -> Option<Int>", "fn reversed(bytes: Bytes) -> Bytes"] {
        assert!(typings.contains(line), "{typings}");
    }
}

// @spec RUST-003, RUST-005
#[test]
fn collections_records_and_cases_cross() {
    let (out, typings) = runs("counted, total, odd, words, nested, turned, middle, Spot, area, grown, Form, twice", "", &main_of("\
const counts = try counted([\"b\", \"a\", \"b\"])
const a = counts[\"a\"] else 0
const b = counts[\"b\"] else 0
terminal.print(\"{a} {b}\")
const all = try total([\"x\": 2, \"y\": 40])
terminal.print(\"{all}\")
const odds = try odd(Set([1, 2]))
terminal.print(if odds.count == 1 and odds.contains(1) { \"odd\" } else { \"no\" })
terminal.print((try words(\"one two\")).join(\"/\"))
const deep = try nested([[Some(1), Some(2)], [None]])
terminal.print(\"{deep.count}\")
const point = try turned(Spot(x: 1, y: 2, label: Some(\"here\")))
const label = point.label else \"-\"
terminal.print(\"{point.x} {point.y} {label}\")
const between = try middle([point, Spot(x: 4, y: 3, label: None)])
terminal.print(\"{between.x} {between.y}\")
terminal.print(\"{try area(Box(wide: 2, high: 3))} {try area(Empty)}\")
terminal.print(\"{try area(grown(grown(Empty)))}\")
terminal.print(\"{(try twice(90.seconds)).in_minutes()}\")"));
    assert_eq!(out, "1 2\n42\nodd\none/two\n2\n2 1 here\n3 2\n6 0\n1\n3\n");
    assert!(typings.contains("type Form = Empty | Circle(first: Float) | Box(wide: Float, high: Float)"), "{typings}");
    assert!(typings.contains("type Spot {\n  x: Float\n  y: Float\n  label: Option<Text>\n}"), "{typings}");
}

// @spec RUST-001, RUST-007, RUST-015
#[test]
fn a_type_stays_in_the_library_with_its_functions() {
    let (out, typings) = runs("Version, ThingKey", "", &main_of("\
const old = try Version.parse(\"1.2\")
const new = try Version.from_str(\"1.10\")
terminal.print(if try new.is_newer(old) { \"newer\" } else { \"older\" })
terminal.print(if try old.is_newer(new) { \"newer\" } else { \"older\" })
try old.grow(by: 3)
terminal.print(\"{try old.major()} {try old.minor()} {try old.to_text()} {try old.loud()}\")
const parts = try old.into_parts()
terminal.print(\"{parts.count} {try old.minor()}\")
const key = try ThingKey.new(\"gold\")
terminal.print(\"{try key.shown()} {try key.spend()}\")
match key.spend() {
  _ => terminal.print(\"Not used up\")
  RustError as fault => terminal.print(\"{fault.name}: {fault.message}\")
}"));
    assert_eq!(out, "newer\nolder\n4 2 4.2 VERSION 4.2\n2 2\ngold gold\nUsedUp: this ThingKey was used up by an earlier call\n");
    for line in ["type Version\n", "fn Version..parse(text: Text) -> Version", "fn Version.major() -> UInt64", "fn Version.is_newer(than: Version) -> Bool", "fn Version.to_text \"to_string\"() -> Text"] {
        assert!(typings.contains(line), "{typings}");
    }
}

// @spec RUST-003, RUST-015
#[test]
fn traits_and_constants_of_the_crate_are_functions() {
    let (out, typings) = runs("filled, shouted, most", "", &main_of("\
terminal.print(try filled(\"a\"))
terminal.print(try shouted(value: \"b\", times: 2))
terminal.print(\"{try most()}\")"));
    assert_eq!(out, "a!\nBB\n7\n");
    assert!(typings.contains("fn most \"MOST\"() -> UInt32"), "{typings}");
}

// @spec RUST-006
#[test]
fn what_points_into_an_input_keeps_it() {
    let code = "\
fn found(what: Text, text: Text) -> Option<Piece> fails RustError { try Finder.new(what).first(\"{text}{text}\") }
".to_string() + &main_of("\
if try found(what: \"lo\", text: \"hello\") is Some(piece) {
  terminal.print(\"{try piece.as_str()} at {try piece.start()}\")
}
const all = try Finder.new(\"a\").all(\"banana\")
terminal.print(\"{all.count}\")
for piece in all { terminal.print(\"{try piece.start()}\") }");
    assert_eq!(runs("Finder, Piece", "", &code).0, "lo at 3\n3\n1\n3\n5\n");
}

// @spec RUST-004, RUST-013
#[test]
fn errors_come_back_by_name() {
    let says = "  error Empty as Nothing\n";
    let code = "error Nothing(why: Text) \"There is nothing: {why}\"\n\nfn shown(text: Text) -> Text {\n  const version = match Version.parse(text) {\n    good => good\n    Nothing as it => return it.message\n    RustError as it => return \"{it.library} {it.name}: {it.message}\"\n  }\n  match version.to_text() {\n    said => said\n    RustError | Nothing => \"?\"\n  }\n}\n\nfn main(terminal: system.Terminal) {\n  terminal.print(shown(\"\"))\n  terminal.print(shown(\"1.x\"))\n  terminal.print(shown(\"3\"))\n}\n";
    assert_eq!(runs("Version", says, code).0, "There is nothing: there is nothing\nthing NotANumber: x is no number\n3.0\n");
}

// @spec RUST-009, RUST-010, LIB-024
#[test]
fn a_panic_ends_the_call_and_not_the_program() {
    let code = "fn tried(why: Text) -> Text {\n  match give_up(why) {\n    made => \"{made}\"\n    RustError as it => \"{it.name}: {it.message}\"\n  }\n}\n\nfn main(terminal: system.Terminal) {\n  terminal.print(tried(\"broken\"))\n  terminal.print(tried(\"still broken\"))\n}\n";
    for says in ["", "  unsafe \"It is tried.\"\n", "  access Network\n"] {
        let folder = folder("give_up", says, code);
        let checked = folder.lidra(&["check", "try.lid"]);
        assert_eq!(checked.code, 0, "{}", checked.err);
        let place = match says {
            "" => "thing is sealed into the program",
            says if says.contains("unsafe") => "thing runs directly in the program",
            _ => "thing runs in a helper, since its import says access Network, and a sealed library has no way to the network. Nothing holds it to its access lines",
        };
        assert!(checked.out.contains(place), "{}", checked.out);
        assert_eq!(folder.lidra(&["run", "try.lid"]).out, "Panic: it is broken\nPanic: it is still broken\n", "{says}");
    }
}

// @spec RUST-008
#[test]
fn what_cannot_be_called_is_said() {
    let said = problems("put_all", "", "fn run(terminal: system.Terminal) fails RustError { terminal.print(try put_all([1])) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    has(&said, "try.lid:3:8: thing's put_all cannot be called directly: it takes &[T], a type that each call would have to name");
    has(&said, "  try: a small Rust file beside the program with a function that calls it");
    let said = problems("Version", "", "fn run(terminal: system.Terminal) fails RustError {\n  const version = try Version.parse(\"1.2\")\n  terminal.print(\"{try version.weighed(2)}\")\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    RustError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    has(&said, "try.lid:7:32: thing's Version.weighed cannot be called directly: it takes T, a type that each call would have to name");
    let said = problems("Key", "", "fn run(terminal: system.Terminal) fails RustError { terminal.print(try (try Key.new(\"a\")).shown()) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    has(&said, "try.lid:3:8: thing has nothing called Key. Did you mean ThingKey?");
    let said = problems("slugfy", "", "fn run(terminal: system.Terminal) fails RustError { terminal.print(try slugfy(\"a\")) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    has(&said, "try.lid:3:8: thing has nothing called slugfy. Did you mean slugify?");
}

// @spec IMP-045
#[test]
fn streams_are_bytes() {
    let (out, typings) = runs("write_to, read_from", "", &main_of("\
const made = try write_to(\"hello\")
terminal.print(\"{made.count} {try read_from(made)}\")"));
    assert_eq!(out, "5 hello\n");
    assert!(typings.contains("fn write_to(text: Text, out into: Bytes)") && typings.contains("fn read_from(from: Bytes) -> Text"), "{typings}");
}

// @spec IMP-046, IMP-047
#[test]
fn a_file_beside_the_program_can_use_a_package() {
    let folder = folder("Version", "", "");
    folder.write("more.rs", "/// Which of them is newest.\npub fn newest(of: &[String]) -> Option<String> {\n    let mut all: Vec<thing::Version> = of.iter().filter_map(|it| thing::Version::parse(it).ok()).collect();\n    all.sort_by(|a, b| a.is_newer(b).cmp(&b.is_newer(a)));\n    all.last().map(|it| it.to_string())\n}\n");
    folder.write("try.lid", format!("{TOP}\nimport newest from rust \"more.rs\"\n\n{}", main_of("terminal.print(try newest([\"1.2\", \"3.1\", \"2.9\"]) else \"none\")")));
    has(&folder.lidra(&["check", "try.lid"]).out, "Wrote typings/more.rs.rust.types.lid");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("3.1\n", ""));
    same_as_wasm(&folder, &ran);
}

// @spec PKG-034, PKG-035, IMP-008
#[test]
fn a_crate_is_added_with_the_optional_parts_that_it_is_to_have() {
    let folder = folder("extra", "", &main_of("terminal.print(try extra())"));
    folder.write("thing/Cargo.toml", "[package]\nname = \"thing\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\nmore = []\n");
    folder.write("thing/src/lib.rs", "/// Only there when it is asked for.\n#[cfg(feature = \"more\")]\npub fn extra() -> String { \"extra\".into() }\npub fn plain() {}\n");
    folder.write("project.lid", "project Try\n");
    let added = folder.lidra(&["add", "rust", "thing", "from", "thing"]);
    assert_eq!((added.code, added.out.as_str()), (0, "Added thing 0.1.0.\n"), "{}", added.err);
    has(&folder.lidra(&["check", "try.lid"]).err, "try.lid:3:8: thing has nothing called extra");
    let list = fs::read_to_string(folder.0.join("project.lid")).unwrap();
    assert_eq!(list, "project Try\n  rust \"thing\" 0.1.0 from \"thing\"\n");
    folder.write("project.lid", list + "    features \"more\"\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "extra\n");
    has(&folder.lidra(&["guide", "rust", "thing"]).out, "fn extra() -> Text");
    folder.write("project.lid", "project Try\n  rust \"thing\" 0.1.0 from \"thing\"\n    features more\n");
    has(&folder.lidra(&["check", "try.lid"]).err, "project.lid:3:14: expected the name of a feature in quotes, with commas between them, but found more");
}

// @spec RUST-011, CLIB-024
#[test]
fn a_built_program_has_the_helper_beside_it() {
    let folder = folder("slugify", "  access Network\n", &main_of("terminal.print(try slugify(\"A B\"))"));
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!((built.code, built.out.as_str()), (0, &*format!("Wrote typings/thing.rust.types.lid\nBuilt {PROGRAM}\nAnother machine needs the file try.thing.rust beside the program.\n")), "{}", built.err);
    let elsewhere = Folder::new();
    for name in [PROGRAM, "try.thing.rust"] {
        fs::copy(folder.0.join(name), elsewhere.0.join(name)).unwrap();
    }
    let ran = ran(std::process::Command::new(elsewhere.0.join(PROGRAM)).env("PATH", "/nowhere"));
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("a-b\n", ""));
}

// @spec TEST-050, TEST-052
#[test]
fn a_mock_stands_in_for_a_crate() {
    let code = "fn told(text: Text) -> Text fails RustError {\n  const version = try Version.parse(text)\n  const at = try turned(Spot(x: 1, y: 2, label: None))\n  \"{try version.minor()} {at.x} {try area(Box(wide: 2, high: 2))}\"\n}\n\n";
    let folder = folder("Version, Spot, Form, turned, area", "", &format!("{code}{}", main_of("terminal.print(try told(\"1.2\"))")));
    folder.write("try.tests.lid", "tests for Try\n\nmock Thing for rust \"thing\" {\n  state asked: Int = 0\n\n  action Version.minor() -> UInt64 {\n    asked = asked + 1\n    7\n  }\n\n  action turned(at: Spot) -> Spot { Spot(x: 9, y: at.x, label: None) }\n\n  action area(_: Form) -> Float { 0.5 }\n}\n\ntest {\n  swap rust \"thing\" with Thing()\n  told(\"none at all\") == \"7 9 0.5\"\n}\n\ntest told(\"1.2\") == \"2 2 4\"\n");
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    assert!(ran.out.contains("2 tests"), "{}", ran.out);
}

// @spec RUST-002, RUST-014
// The Cargo that stands in here is a script.
#[cfg(unix)]
#[test]
fn what_rust_lacks_is_said() {
    let real = std::env::split_paths(&std::env::var_os("PATH").unwrap()).map(|path| path.join("cargo")).find(|path| path.exists()).unwrap();
    let tried = |script: &str| {
        let folder = folder("slugify", "", &main_of("terminal.print(try slugify(\"A B\"))"));
        let mine = folder.0.join("bin");
        fs::create_dir(&mine).unwrap();
        folder.write("bin/cargo", format!("#!/bin/sh\n{}\n", script.replace("CARGO", &real.display().to_string())));
        ran(std::process::Command::new("chmod").arg("+x").arg(mine.join("cargo")));
        let path = std::env::join_paths(std::iter::once(mine).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
        ran(folder.command().args(["check", "try.lid"]).env("PATH", path).env("LIDRA_CACHE", folder.0.join("cache")))
    };
    let written = |change: &str| tried(&format!("CARGO \"$@\" || exit 1\ncase $1 in rustdoc) perl -i -pe '{change}' target/doc/*.json;; esac"));
    let said = written("s/\"format_version\":[0-9]*/\"format_version\":1/");
    assert_eq!(said.code, 2);
    assert!(said.err.contains("This Rust is too old for Lidra, which needs Rust 1.93 or newer."), "{}", said.err);
    let said = written("s/\"format_version\":[0-9]*/\"format_version\":9999/");
    assert_eq!(said.code, 0, "{}{}", said.out, said.err);
    let said = written("s/\"format_version\":[0-9]*/\"format_version\":9999/; s/\"inner\":/\"changed\":/g");
    assert!(said.err.contains("This Rust describes a crate in a new way that Lidra cannot read yet"), "{}{}", said.out, said.err);
    let said = tried("case \"$*\" in *wasm32*) echo 'error[E0463]: can'\\''t find crate for `std`' >&2; exit 1;; esac\nexec CARGO \"$@\"");
    assert!(said.out.contains("rustup target add wasm32-wasip1"), "{}{}", said.out, said.err);
}

// @spec RUST-005
#[test]
fn an_iterator_ends_at_its_first_error() {
    let lines = "fn all(text: Text) -> Text {\n  match numbers(text) {\n    it => \"{it.count}\"\n    RustError as it => \"{it.name}: {it.message}\"\n  }\n}\n\nfn run(terminal: system.Terminal) fails RustError {\n  terminal.print(all(\"1 2 3\"))\n  terminal.print(all(\"1 b c\"))\n  const made = try versions(\"1.2 3\")\n  terminal.print(\"{made.count}\")\n  for key in try (Shelf.new()).into_iter() { terminal.print(try key.shown()) }\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    RustError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    let (out, typings) = runs("numbers, versions, Shelf", "", lines);
    assert_eq!(out, "3\nNotANumber: b is no number\n2\na\nb\n");
    assert!(typings.contains("fn numbers(text: Text) -> List<UInt64>"), "{typings}");
}
