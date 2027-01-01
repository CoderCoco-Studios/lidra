---
title: Rust
summary: Add, import and call Rust crates: how types, Result, Option, traits, ownership and async map to Lidra, and how a crate is sealed in.
---

A Lidra program can call any crate on crates.io as it is published, and a `.rs` file of your own. Rust says more about its types than any other language Lidra calls: what can fail, what can be missing, and who owns a value. A call therefore seldom leaves a question open, and the typings are written without asking you anything.

This page covers what is particular to Rust. The model that every language shares (the import, the typings file, `access` lines, `try` on every call) is in [Using libraries from other languages](overview.md). Read that page first.

## A first crate

The program below uses the [semver](https://crates.io/crates/semver) crate, which reads version numbers the way Cargo does.

```lidra
module Releases "Read version numbers the way Cargo does."
  rule major "The major part of 2.7.1 is 2."
  rule newer "2.10.0 is newer than 2.9.0."

import Version from rust "semver"

fn major_of(version: Text) -> UInt64 fails RustError {
  const read = try Version.parse(version)
  try read.major()
}

fn is_newer(left: Text, right: Text) -> Bool fails RustError {
  const old = try Version.parse(right)
  const new = try Version.parse(left)
  (try new.cmp_precedence(old)) > 0
}

fn run(terminal: system.Terminal) fails RustError {
  const major = try major_of("2.7.1")
  const newer = try is_newer(left: "2.10.0", right: "2.9.0")
  terminal.print("major {major}")
  terminal.print(if newer { "newer" } else { "not newer" })
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}

test major: major_of("2.7.1") == 2
test newer: is_newer(left: "2.10.0", right: "2.9.0")
```

Add the crate by its name on crates.io:

```console
$ lidra add rust semver
Fetching semver 1.0.28
Added semver 1.0.28.
```

That writes one line into [the project file](../packages/project-file.md):

```lidra
project Releases
  rust "semver" 1.0.28
```

Then check and run. The first check reads the crate and builds it once:

```console
$ lidra check releases.lid
Reading semver 1.0.28
Wrote typings/semver.rust.types.lid
Building semver
OK: 1 module, 4 functions, 2 tests (2 run)
semver is sealed into the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run releases.lid
major 2
newer
```

The [typings file](typings.md) holds the three functions the program calls:

```lidra
typings for rust "semver"

type Version

fn Version..parse(text: Text) -> Version
fn Version.major() -> UInt64
fn Version.cmp_precedence(other: Version) -> Int
```

Two dots mark an associated function, one that belongs to the type itself (`Version::parse` in Rust). One dot marks a method of a value. You call both with one dot.

## Adding a crate

| Command | Effect |
| --- | --- |
| `lidra add rust semver` | Adds the newest version |
| `lidra add rust semver 1.0.20` | Adds that version |
| `lidra add rust humantime features mu` | Adds it with an optional part |
| `lidra add rust shapes from shapes` | Adds a crate from a folder beside the program, which holds its `Cargo.toml` |
| `lidra update rust semver` | Takes the newest version and runs the tests |
| `lidra remove rust semver` | Takes it out |
| `lidra guide rust semver` | Lists every type and function of the crate that Lidra can call |

The commands are described in full in [lidra add, remove, update and find](../tool/packages.md).

### Features

A crate's Cargo features stand on a line under the crate in the project file. They are added to the crate's default features.

```lidra
project Spans
  rust "humantime" 2.4.0
    features "mu"
```

The crate is read and built again for each set of features, since a feature can add functions. A name the crate does not have stops the check, with Cargo's own words:

```text
package `lidra-bridge` depends on `humantime` with feature `nope` but `humantime` does not have that feature.
help: available features: mu
```

:::warning
Lidra 0.2.0 reads one feature name on a `features` line. A line with several names and commas between them, which `lidra add rust regex features perf std` writes, is refused with `expected the name of a feature in quotes, with commas between them`. Until that is fixed, keep to one feature for each crate.
:::

### A Rust file of your own

A `.rs` file beside the program is imported by its file name and needs no line in the project file. It can use every crate that the project file lists.

```lidra
import initials from rust "shelf.rs"
```

Use one for anything that Lidra cannot call directly: see [What cannot be called](#what-cannot-be-called).

## How types map

Lidra asks `rustdoc`, Rust's own documentation tool, for its description of the crate, once for each version and set of features. Macros and re-exports are therefore seen as Rust sees them.

| Rust | Lidra |
| --- | --- |
| `String`, `&str`, `impl AsRef<str>`, `impl Into<String>`, `Path`, `char` | `Text` |
| `bool` | `Bool` |
| `i8` to `i64`, `u8` to `u64`, `f32`, `f64` | The number type of the same size: `i64` is `Int`, `u32` is `UInt32`, `f64` is `Float` |
| `Vec<T>`, `&[T]`, `[T; 3]`, any iterator | `List<T>` |
| `Vec<u8>`, `&[u8]` | `Bytes` |
| `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet` | `Map`, `Set` |
| `Option<T>` | `Option<T>` |
| `Result<T, E>` | `T`. An `Err` fails the call |
| `Duration`, `SystemTime` | `Duration`, `Time` |
| `Ordering` | `Int`: below 0, 0 or above 0 |
| `(A, B)` | A record named after its function, with `first` and `second` |
| A struct whose fields are all public and map, and that no method changes in place | A record |
| An `enum` | A choice type with the same cases |
| Any other struct | A held `type`: the value stays in Rust |
| `Box<T>`, `Rc<T>`, `Arc<T>`, `Cow<T>` | What is inside |
| `impl Fn(A) -> B`, `FnMut`, `FnOnce`, `&dyn Fn`, `Box<dyn Fn>` | `fn(A) -> B`, see [Functions given to Go, Rust and C libraries](glue.md) |
| `async fn` | A function that gives its result: the call waits |

The general rules are in [How types cross over](types.md). The file `shelf.rs` below stands beside the program and uses most rows of the table.

```rust
use std::fmt;

pub const MOST: u32 = 7;

#[derive(Debug, Clone)]
pub struct Spot { pub x: f64, pub y: f64, pub label: Option<String> }

#[derive(Debug, Clone)]
pub enum Form { Empty, Circle(f64), Box { wide: f64, high: f64 } }

#[derive(Debug)]
pub enum BadBook { Empty, TooLong(usize) }
impl fmt::Display for BadBook {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BadBook::Empty => write!(to, "a book needs a title"),
            BadBook::TooLong(size) => write!(to, "{size} letters is too long"),
        }
    }
}
impl std::error::Error for BadBook {}

/// A book on the shelf. Its fields are private, so it stays in Rust.
pub struct Book { title: String, pub pages: u32 }
impl Book {
    pub fn new(title: &str, pages: u32) -> Result<Book, BadBook> {
        if title.is_empty() { return Err(BadBook::Empty) }
        if title.len() > 40 { return Err(BadBook::TooLong(title.len())) }
        Ok(Book { title: title.into(), pages })
    }
    pub fn title(&self) -> &str { &self.title }
    pub fn add_pages(&mut self, more: u32) { self.pages += more }
    pub fn into_title(self) -> String { self.title }
}
impl fmt::Display for Book {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result { write!(to, "{} ({} pages)", self.title, self.pages) }
}

pub fn turned(at: Spot) -> Spot { Spot { x: at.y, y: at.x, label: at.label } }
pub fn area(of: Form) -> f64 {
    match of { Form::Empty => 0.0, Form::Circle(r) => r * r * 3.0, Form::Box { wide, high } => wide * high }
}
pub fn initials(text: &str) -> Vec<String> {
    text.split_whitespace()
        .filter_map(|word| word.chars().next())
        .map(|letter| letter.to_uppercase().collect())
        .collect()
}
pub fn first_letter(text: &str) -> Option<char> { text.chars().next() }
pub fn halves(text: &str) -> (String, String) {
    let (left, right) = text.split_at(text.len() / 2);
    (left.into(), right.into())
}
pub fn give_up(why: &str) -> i32 { panic!("it is {why}") }
pub async fn later(number: u32) -> u32 { number * 2 }
pub fn largest<T: PartialOrd + Copy>(of: &[T]) -> T { of.iter().copied().fold(of[0], |a, b| if b > a { b } else { a }) }
```

```lidra
module Library "Keep books with a Rust file of our own."

import Book,
  Spot,
  Form,
  most,
  turned,
  area,
  initials,
  first_letter,
  halves,
  later from rust "shelf.rs"

fn run(terminal: system.Terminal) fails RustError {
  terminal.print("most: {try most()}")

  const spot = try turned(Spot(x: 1.0, y: 2.0, label: Some("door")))
  const label = spot.label else "no label"
  terminal.print("{spot.x} {spot.y} {label}")
  terminal.print(
    "{try area(Box(wide: 2.0, high: 3.0))} {try area(Circle(1.0))} {try area(Empty)}",
  )

  terminal.print((try initials("ada lovelace")).join(""))
  terminal.print((try first_letter("")) else "nothing")
  const both = try halves("teapot")
  terminal.print("{both.first} and {both.second}")

  const book = try Book.new(title: "Emma", pages: 474)
  try book.add_pages(6)
  terminal.print("{try book.title()}, {try book.pages()}: {try book.to_text()}")

  terminal.print("{try later(21)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra check library.lid
Reading shelf.rs
Wrote typings/shelf.rs.rust.types.lid
Writing glue for shelf.rs: later
Building shelf.rs
OK: 1 module, 2 functions, 0 tests
shelf.rs is sealed into the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run library.lid
most: 7
2 1 door
6 3 0
AL
nothing
tea and pot
Emma, 480: Emma (480 pages)
42
```

The typings that `lidra check` wrote:

```lidra
typings for rust "shelf.rs"

type Book

type Spot {
  x: Float
  y: Float
  label: Option<Text>
}

type Form = Empty | Circle(first: Float) | Box(wide: Float, high: Float)

type Halves {
  first: Text
  second: Text
}

fn most "MOST"() -> UInt32

fn turned(at: Spot) -> Spot

fn area(of: Form) -> Float

fn initials(text: Text) -> List<Text>

fn first_letter(text: Text) -> Option<Text>

fn halves(text: Text) -> Halves

fn later(number: UInt32) -> UInt32

fn Book..new(title: Text, pages: UInt32) -> Book
fn Book.title() -> Text
fn Book.add_pages(more: UInt32)
fn Book.to_text "to_string"() -> Text
fn Book.pages() -> UInt32
```

### Structs, methods and fields

A struct whose fields are all public is plain data, so it becomes a record that is copied across: `Spot` above. A struct with a private field becomes a held `type`, and its value stays in Rust: `Book`. Your program holds on to it and calls its methods.

| In Rust | In Lidra |
| --- | --- |
| `Book::new("Emma", 474)` | `Book.new(title: "Emma", pages: 474)` |
| `book.title()` | `book.title()` |
| A public field of a held struct, `book.pages` | A function that takes nothing: `book.pages()` |
| A constant, `MOST` | A function that takes nothing: `most()` |
| A type that implements `Display` | It has `to_text()` |
| A type that implements `IntoIterator` | It has `into_iter()`, which gives a `List` |
| A type whose name Lidra already uses, such as `Key` | The crate's name goes in front: `ThingKey` |

### Traits

Lidra has no traits to implement, but what a crate's traits give to its types is there to call.

- **A method that a public trait of the crate gives to a type** is a method of that type in Lidra.
- **What a trait adds to a text or a number** is a function that takes the value first. The `unicode-segmentation` crate adds `graphemes` to every `str`, and in Lidra you call `graphemes(value: text, is_extended: true)`.
- **Where a function asks for a trait of the crate**, Lidra gives a `Text` if a text has the trait, or else the one type that has it.
- **Where every function of one form has the trait**, as with the regex crate's `Replacer`, Lidra offers a second form of the function that takes a Lidra function. Its name ends in `_with`. See [Functions given to Go, Rust and C libraries](glue.md#a-rust-trait-that-functions-have).

You cannot write a type in Lidra that implements a crate's trait. Write it in a `.rs` file beside the program.

### Generics

A function that is generic over a common standard trait maps to the type that the trait stands for: `impl AsRef<str>` and `impl Into<String>` are `Text`. A function that is generic over a type the caller would have to name cannot be called directly, and the check says so:

```text
generic.lid:3:8: shelf.rs's largest cannot be called directly: it takes &[T], a type that each call would have to name
  import largest from rust "shelf.rs"
         ^
  try: a small Rust file beside the program with a function that calls it
```

A line of Rust in the file beside the program names the type:

```rust
pub fn largest_whole(of: &[i64]) -> i64 { largest(of) }
```

```lidra
import largest_whole from rust "shelf.rs"

fn run(terminal: system.Terminal) fails RustError {
  terminal.print("{try largest_whole([3, 9, 4])}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run largest.lid
9
```

:::why
A generic type of a library could be filled by many types, and few of them make sense. Rather than pick one, Lidra leaves the choice to a line of Rust that says it plainly.
:::

## Errors and panics

A function that gives `Result<T, E>` has the result type `T` in Lidra. An `Err` fails the call with `RustError`:

| Field | Holds |
| --- | --- |
| `library` | The crate or file, such as `semver` |
| `name` | The case of the error where `E` is an enum, otherwise its type |
| `said` | The error's `Display` text |

A panic inside the crate does not end your program. The call fails with a `RustError` named `Panic`.

To handle one error by a name of your own, add an `error` line under the import. It goes by `name`. The line holds for every function of that import, so each `match` on one of them has a branch for it.

```lidra
import Book, give_up from rust "shelf.rs"
  error Empty as NoTitle

error NoTitle "a book needs a title"

fn used() -> Text fails RustError, NoTitle {
  const book = try Book.new(title: "Emma", pages: 474)
  const title = try book.into_title()
  "{title} and {try book.title()}"
}

fn main(terminal: system.Terminal) {
  match Book.new(title: "", pages: 1) {
    NoTitle => terminal.print("no title")
    RustError(said) => terminal.print(said)
    _ => terminal.print("made")
  }
  match Book.new(
    title: "A very long title that goes on and on and on",
    pages: 1,
  ) {
    NoTitle => terminal.print("no title")
    RustError(name, said) => terminal.print("{name}: {said}")
    _ => terminal.print("made")
  }
  match give_up("late") {
    NoTitle => terminal.print("no title")
    RustError(name, said) => terminal.print("{name}: {said}")
    number => terminal.print("{number}")
  }
  match used() {
    NoTitle => terminal.print("no title")
    RustError(name, said) => terminal.print("{name}: {said}")
    title => terminal.print(title)
  }
}
```

```console
$ lidra run failing.lid
no title
TooLong: 44 letters is too long
Panic: it is late
UsedUp: this Book was used up by an earlier call
```

## Null

Rust has no null. `Option<T>` is `Option<T>` in Lidra, and nothing else can be missing, so no call fails for a value that was not there.

## Ownership and borrowing

Rust's rules about who owns a value are checked by Rust when the crate is built. Lidra keeps them for the values your program holds, and reports a break as an error of the call, never as undefined behavior.

| In Rust | In Lidra |
| --- | --- |
| `&self` | Reads the held value |
| `&mut self` | Changes the held value in place: `book.add_pages(6)` |
| `self`, on a type that is `Clone` or `Copy` | The crate gets a copy, and your value stays usable |
| `self`, on any other type | Uses the value up. A later call on it fails with a `RustError` named `UsedUp`, as the last line of the output above shows |
| A result that borrows from an input, such as a `Match<'t>` that points into a text | The result keeps the input alive until your program lets go of it |
| A value that a running call is changing | Using it from inside a function given to that call fails with `InUse` |
| A value that was only lent to a function you gave | Using it after that function returned fails with `Ended` |

The last two rows come up only when you give a crate a function. They are explained in [Functions given to Go, Rust and C libraries](glue.md).

Iterators are read to their end: a function that gives an iterator gives a `List` of all it had. Where the items are `Result`s, the call fails with the first error among them.

## Async

An `async fn` has the same shape as any other function, and the call waits for its result. `later` in the example above is one.

- **What drives it** is Tokio where the crate depends on Tokio, in the version the crate asks for. Otherwise it is a short loop that Lidra brings.
- **It lives as long as the library runs**, so a connection that one call opened serves the next.
- **Several calls wait at the same time** when the import says `together`. Without it, one call runs at a time.
- **A stream of results** is read to its end, like an iterator.

Lidra writes the few lines of Rust that drive an `async` function, and only for those your program calls. `lidra check` says so with a line such as `Writing glue for shelf.rs: later`. See [Rust calls that wait](glue.md#rust-calls-that-wait).

## What must be installed

| To | You need |
| --- | --- |
| Check and build | Cargo and Rust, from [rustup.rs](https://rustup.rs) |
| Seal a crate into the program | Rust's `wasm32-wasip1` target, and the tools that seal any library (see [Where a library runs](where-libraries-run.md#what-sealing-needs)) |
| Run the built program | Nothing |

When something is missing, the check says how to get it:

```text
Lidra needs Cargo for Rust libraries, and it is not installed.
  try: install Rust from rustup.rs
```

```text
semver runs in a helper, since the part of Rust that seals a library is not here
  try: rustup target add wasm32-wasip1
```

The second message is not an error. The crate still works, in a helper process.

## How it is built and where it runs

Lidra writes one bridge for each crate: Rust code with a function for everything in the crate that maps, not only for what your program calls. Calling another function of the same crate later builds nothing. Cargo compiles the bridge, and the result is kept in Lidra's cache for each version and set of features. Build scripts of crates run when Cargo builds them, as in any Rust program.

`lidra check` says where each crate runs. There are three places, described in [Where a library runs](where-libraries-run.md):

| The import | `lidra check` says | A panic | A memory fault |
| --- | --- | --- | --- |
| Plain | `shelf.rs is sealed into the program` | `RustError` | `RustError` |
| `access Network`, `together`, or a crate that does not compile to WebAssembly | `shelf.rs runs in a helper, since its import says access Network, and a sealed library has no way to the network. Nothing holds it to its access lines` | `RustError` | `RustError` |
| `unsafe "reason"` | `shelf.rs runs directly in the program. As WebAssembly it is sealed all the same` | `RustError` | Ends the program |

A sealed crate reaches only what the `access` lines under its import list, and makes one call at a time. A crate in a helper is not held to its `access` lines, and `lidra check` says so.

```lidra
import initials from rust "shelf.rs"
  unsafe "It runs for every key that is pressed."
```

`unsafe` needs a reason in quotes, and [`lidra intent`](../tool/intent.md) lists every one. See [Access, crashes and unsafe](access-and-safety.md).

A program with sealed crates builds for every output: a native program, a page and a `.wasm` file. One whose crate runs in a helper builds only as a native program, and `lidra build` puts the helper beside it.

## What cannot be called

In a trial with ten crates, 734 of 1,084 public functions used only types that Lidra has a match for. Nearly all the others take a generic type of the crate's own.

| In the crate | What to do |
| --- | --- |
| A function that is generic over a type the caller names | A `.rs` file beside the program that names it |
| A trait for the program to implement | A `.rs` file that implements it |
| A plain function pointer, `fn(A) -> B`, or a function that takes a function that takes a function | A `.rs` file with a function that passes a closure of its own |
| A slice that the function fills in, `&mut [u8]` | A `.rs` file that gives back a `Vec<u8>` |
| Anything Rust itself refuses to compile for the bridge | It is left out of the bridge, and importing it shows Rust's reason |

The file is imported like a crate, as `shelf.rs` is on this page, and can use the crates in the project file.

## See also

- [Using libraries from other languages](overview.md)
- [Typings files](typings.md)
- [Functions given to Go, Rust and C libraries](glue.md)
- [Where a library runs](where-libraries-run.md)
- [Go](go.md)
- [The project file](../packages/project-file.md)
