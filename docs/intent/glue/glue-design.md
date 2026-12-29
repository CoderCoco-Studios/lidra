---
prefix: GLUE
---
# Functions given to Go and Rust, and Rust calls that wait

Status: approved by the owner.

## Context and Design Philosophy

Many Go and Rust functions take a function: one that compares two things, picks some, or says what to replace a word with. Rust also has
`async` functions, whose work goes on only while something drives it. Both need a few lines of Go or Rust between the
library and the program, which are called glue here. Lidra writes them, and only for what the program uses.

[imports](../imports/imports-design.md) says how giving a function works in every language. This design says how [Go](../go/go-design.md) and
[Rust](../rust/rust-design.md) get there. Figures come from [trials](../../trials/libraries/README.md).

## An example

```
import must_compile from go "regexp" for Letters

fn shout(line: Text) -> Text fails GoError {
  const names = try must_compile("@[a-z]+")
  try names.replace_all_string_func(src: line, repl: fn(name) { name.uppercase() })
}
```

```
fn Regexp.replace_all_string_func(src: Text, repl: fn(Text) -> Text) -> Text
```

The program has no Go in it, and nothing about glue. A program that gives no function to a Go or Rust library gets no glue, builds as
before, and is not one byte larger.

## Which functions can be given one

| Go | Rust | Shape |
|---|---|---|
| `func(A) B`, also of a named type | `impl Fn(A) -> B`, `FnMut`, `FnOnce`, `&dyn Fn`, `Box<dyn Fn>` | `fn(A) -> B` |
| `func(A) (B, error)`, `func(A) error` | `Fn(A) -> Result<B, E>`, where `E` can be made from an error or a text | `fn(A) -> B`, which may fail |
| An option that is a function, such as `WithTimeout(...)` | | Held, as now |
| | A trait of the crate that every such function has, such as regex's `Replacer` | A second form of the function, which takes `fn(A) -> B` |

What goes in and comes out is mapped as for any other function. Two or more inputs have names in the shape, `fn(a: Word, b: Word) -> Bool`.
Rust's `Ordering` is an `Int`: below 0, 0 or above. A second form is called `replace_with`, or keeps the name where the first cannot be called.
A Rust `fn(A) -> B`, which is no more than an address, and a function that takes a function are not given one. A function that takes a whole
interface or trait for the program to fill is not called. A file beside the program still covers these.

## Failing inside the library

- **Where the library's function can give an error**, a Lidra error goes in as one. The library stops as it would for its own: `filepath.WalkDir`
  ends its walk. If the error comes out again, the call fails with that same Lidra error.
- **Where it cannot**, Lidra stops the library at once. The call fails with the Lidra error, and nothing gets a made-up answer.

A bug, or a stop of the task, inside a given function goes on only when the library's call is over and its whole answer is read.
What the program holds of the library survives this in Go, in a helper and with `unsafe`. A sealed Rust crate cannot be unwound, so it
starts afresh as after a panic: what was held from it fails from then on, and the message says so.

## Calling the library from inside

The function may call the same library. It often has to: what it was given is asked through the library.

```
try dates.replace_all_with(haystack: line, rep: fn(found) {
  match found.name("year") {
    Some(year) => try year.as_str()
    None => ""
  }
})
```

- **What was only lent** ends when the function returns. Keeping `found` and using it later fails with `RustError` named `Ended`.
- **What the running call is changing** cannot be used: `InUse`, as Rust itself would refuse it when compiled.
- **A Rust value for one thread only** fails with `InUse` if the crate runs the function on another.
- **Go has no such rule.** Where a library waits for itself, Go notices that nothing can go on. The call fails with `GoError` named
  `Deadlock`, and the library starts afresh. In a helper that also has other work, only a time limit ends it.

## Functions that the library keeps

The library may keep the function and call it during a later call, as in every language. A server that is given a handler works this way: the
call that serves goes on, and runs the function each time. Without `together`, one runs at a time, also when the
library asks from several goroutines or threads.

## Rust calls that wait

An `async` function has the shape of any other, and the call waits for its end:

```
fn get(url: Text) -> Response
```

- **What drives it** is Tokio where the crate uses Tokio, with the version that the crate has. Otherwise it is a short loop of Lidra's own.
- **A call that waits inside another one's function**: in a sealed crate, Tokio cannot start again there, and the inner call fails with
  `RustError` named `Waits`.
- **It lives as long as the library**, so a connection that one call opened serves the next.
- **With `together`**, several calls wait at the same time.
- **A crate with `access Network` runs in a helper**, as now. A sealed one can wait for time and for its own work.
- **A stream of results** is read to its end, like an iterator.

## When glue is written

Lidra finds each function that the program calls with one of its own, and each `async` one that it calls. The bridge of the library gets glue for those, and
is built again once: under a second in Go for a helper, about 15 seconds sealed, and some seconds in Rust. It is kept with the bridge in
Lidra's cache, not in the project. `lidra check` says when it writes some:

```
Writing glue for regexp: replace_all_string_func
```

A line in `typings/` and `lidra guide go regexp` show these functions in any case, so nobody has to call one to find it.

## What it costs

In the trial a sealed Go library called back in 0.2 µs. A helper takes about as long as a call into it, some 30 µs, so
a sort of 10,000 things with a function of the program takes seconds there and `lidra check` warns about it. Lidra's own `sort_by` needs no library.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Whose glue is written | What the program calls | All that the library has | Glue pulls in Tokio or keeps code that nobody runs. The cost is one build for a new function |
| Where it is kept | In the cache, unseen | A file beside the program | It would be one more file to read and to keep right, and says nothing about the program |
| An error where none fits | Stop the library | Give it an empty value, and fail after | A loop could go on forever, or write something wrong |
| Calling the library from inside | Allowed, apart from what is being changed | Refused | What the function was given could not be read |
| What drives `async` | Tokio where the crate has it | Always Lidra's own | Crates made for Tokio stop with a panic without it |
| | | Always Tokio | It adds code to crates that need none |

## Open Questions & Future Decisions

### Deferred
1. An interface or a trait that the program fills, such as Go's `http.Handler`.
2. Go's channels.
3. Rust's plain function addresses, `fn(A) -> B`.
