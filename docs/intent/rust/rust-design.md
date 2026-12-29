---
prefix: RUST
---
# Rust libraries

Status: approved by the owner.

## Context and Design Philosophy

Any crate on crates.io works as published. Rust says more about its types than any other language here, also what
may fail and what may be missing, so a call seldom leaves a question. The [imports](../imports/imports-design.md)
design has what all languages share. Figures come from [trials](../../trials/libraries/README.md).

## An example

```
import Version from rust "semver" for Releases

fn major_of(version: Text) -> UInt64 fails RustError {
  const read = try Version.parse(version)
  try read.major()
}
```

```
typings for rust "semver"

type Version

fn Version..parse(text: Text) -> Version
fn Version.major() -> UInt64
```

## Reading its types

Lidra asks `rustdoc`, Rust's own tool, for its description of the crate as JSON, once for each version of the crate.

| Rust | Shape |
|---|---|
| `String`, `&str`, `impl AsRef<str>`, `impl Into<String>`, `Path` | `Text` |
| `bool`, `char`, `i8` to `u64`, `f32`, `f64` | `Bool`, `Text`, and the number type of the same size |
| `Vec<T>`, `&[T]`, `[T; 3]`, any iterator | `List<T>`. An iterator is read to its end, or to its first error |
| `Vec<u8>`, `&[u8]` | `Bytes` |
| `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet` | `Map`, `Set` |
| `Option<T>` | `Option<T>` |
| `Result<T, E>` | `T`. An error fails the call |
| `Duration`, `SystemTime` | `Duration`, `Time` |
| `Ordering` | `Int`: below 0, 0 or above |
| `impl Fn(A) -> B` and its like | `fn(A) -> B`, see [glue](../glue/glue-design.md) |
| `async fn` | A function that gives its result, see [glue](../glue/glue-design.md) |
| A struct, all of whose fields are public and map, and that nothing changes in place | A record |
| `(A, B)` | A record named after its function, with `first` and `second` |
| An enum | A type with the same cases |
| Any other struct | A held `type`. A public field is read like a function: `version.major()` |
| `Box`, `Rc`, `Arc`, `Cow` | What is inside |

- **Methods and `new`.** `Regex::new` is called `Regex.new(...)`, and `regex.is_match(...)` as it reads. Typings write a function
  that belongs to the type itself, and not to one value, with two dots: `fn Regex..new(re: Text) -> Regex`.
- **A type that Lidra has a name for already** gets the crate's name in front: `ThingKey`. Asking for `Key` suggests it.
- **What Rust's common traits give** is there too: `version.to_text()` where a type can be shown, and what a trait of the crate adds to a type.
  What it adds to a text or a number is a function that takes it first: `graphemes(value: text, is_extended: true)`.
- **Where a trait of the crate is asked for**, Lidra gives a text if one will do, or else the one type that has the trait.
- **A type that can be gone through**, by `IntoIterator`, has `into_iter`, which gives a `List`.
- **A constant** is a function that takes nothing: `most()` for `MOST`.
- **`&mut self` changes the held value.** `self` uses it up: the bridge gives the library a copy where the type can be copied,
  and otherwise a later use fails with `UsedUp`.
- **A result that points into an input** is held together with it. `regex.find(text)` gives a `Match` that keeps the text alive.
  Changing the value that it points into fails with `InUse` as long as it is there.

In ten crates, 734 of 1,084 functions map. Nearly all the others take a generic type of the library's own.
Those need [a Rust file beside the program](../imports/imports-design.md).

## Errors

`RustError` has the words that the error shows, and `name`: its case for an enum, otherwise its type. An import's `error Empty as NoText`
uses that name. A panic gives a `RustError` named `Panic`.

## Building and running

Lidra writes one bridge for each crate: Rust code that has a function for all that maps, not only for what the program calls.
Another function of the same crate then needs no new build. Cargo compiles it to WebAssembly and it is
[sealed](../libraries/libraries-design.md), in seconds and once for each version.

- **A crate with `access Network`, threads, or C code that does not compile to WebAssembly runs in a helper**, which is the same bridge
  compiled as a small program. Nothing holds it to its `access` lines there, and `lidra check` says so.
- **`unsafe`** links the bridge into the program. A panic is still caught there; a memory fault is not.
- **A crate's features** stand under its line in `packages.lid`: `features "png", "jpeg"`.
- **A sealed crate makes one call at a time.** With `together` it runs in a helper, where calls that hold no value of the crate run at once.
- **What Rust refuses** is left out of the bridge, and asking for it shows Rust's reason.
- **Build scripts of crates run** when Cargo builds them, as they do in any Rust program.
- **Building needs Cargo and Rust's `wasm32-wasip1` target.** Running needs neither.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Reading types | rustdoc's JSON | A reader of Rust code | Macros and re-exports hide much of what a crate offers |
| The JSON is not settled in Rust | Use it, and say so when Lidra does not know its form | Wait | It carries a number for its form, so a change is noticed and never misread |
| What the bridge holds | All that maps | What the program calls | Every new call would build the crate again |
| Generic types of a library | A file beside the program | Lidra picks types | There are too many to choose from, and few make sense |

## Open Questions & Future Decisions

### Deferred
1. Slices that a function fills in, `&mut [u8]`.
