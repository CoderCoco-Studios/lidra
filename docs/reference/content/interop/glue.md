---
title: Functions given to Go, Rust and C libraries
summary: How a Go, Rust or C library calls a Lidra function you give it, what happens when it fails, Rust calls that wait, and C function pointers.
---

Many library functions take a function: one that compares two things, picks some, or says what to put in place of a word. In Lidra you give such a library a Lidra function, a callback, and write nothing in the other language.

Between a compiled library and your function there have to be a few lines of Go, Rust or C. This page calls them glue. Lidra writes the glue, only for the functions your program gives one to, and keeps it out of your project. JavaScript, Python and Java need none, and their side of this subject is in [Classes and callbacks](classes-and-callbacks.md).

## Giving a Go library a function

Go's `regexp` package can ask a function what to put in place of each match:

```lidra
module Letters "Make the names in a line stand out."
  rule shout "A name after an @ is written in capitals."

import must_compile from go "regexp"

fn shout(line: Text) -> Text fails GoError {
  const names = try must_compile("@[a-z]+")
  try names.replace_all_string_func(
    src: line,
    repl: fn(name) { name.uppercase() },
  )
}

fn run(terminal: system.Terminal) fails GoError {
  terminal.print(try shout("hi @ann and @bo"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}

test shout: shout("hi @ann and @bo") == "hi @ANN and @BO"
```

```console
$ lidra check letters.lid
Reading regexp
Wrote typings/regexp.go.types.lid
Writing glue for regexp: Regexp.replace_all_string_func
Building regexp
OK: 1 module, 3 functions, 1 test (1 run)
regexp is sealed into the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run letters.lid
hi @ANN and @BO
```

The program has no Go in it. The line `Writing glue for regexp: ...` is the only sign that glue exists. In the typings, the input is a function type:

```lidra
fn Regexp.replace_all_string_func(src: Text, repl: fn(Text) -> Text) -> Text
```

What goes into your function and what comes out of it is mapped like the inputs and result of any other call: see [Go](go.md#how-types-map). Where the function takes two or more inputs, the shape names them, as in `fn(path: Text, d: DirEntry, err: Option<Text>)`.

## Giving a Rust crate a function

A Rust function that takes a closure works the same way. This is `words.rs`, a file beside the program:

```rust
use std::cmp::Ordering;

pub fn sorted(mut words: Vec<String>, by: impl Fn(&str, &str) -> Ordering) -> Vec<String> {
    words.sort_by(|a, b| by(a, b));
    words
}
```

```lidra
import sorted from rust "words.rs"

fn run(terminal: system.Terminal) fails RustError {
  const longest_first = try sorted(
    words: ["fig", "banana", "pear"],
    by: fn(a, b) { b.characters.count - a.characters.count },
  )
  terminal.print(longest_first.join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run sort.lid
banana pear fig
```

Rust's `Ordering` is an `Int` in Lidra: below 0, 0 or above 0. So `b - a` sorts from high to low.

### A Rust trait that functions have

Some Rust functions take a trait that both a plain value and every closure of one form implement. The regex crate's `replace_all` takes a `Replacer`, which a text is and a closure is. Lidra offers such a function in two forms: the plain one, and a second that takes a Lidra function. The second form's name ends in `_with`.

```lidra
module Dates "Shorten the dates in a line to their years."
  rule years "A date of a year and a month becomes the year alone."

import Regex from rust "regex"

fn years(line: Text) -> Text fails RustError {
  const dates = try Regex.new("(?P<year>[0-9]\{4\})-[0-9]\{2\}")
  try dates.replace_all_with(
    haystack: line,
    rep: fn(found) {
      match try found.name("year") {
        Some(year) => try year.as_str()
        None => ""
      }
    },
  )
}

fn run(terminal: system.Terminal) fails RustError {
  terminal.print(try years("from 2027-01 to 2028-02"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}

test years: years("from 2027-01 to 2028-02") == "from 2027 to 2028"
```

```console
$ lidra check dates.lid
Fetching regex 1.13.2
Reading regex 1.13.2
Wrote typings/regex.rust.types.lid
Writing glue for regex: Regex.replace_all_with
Building regex
OK: 1 module, 3 functions, 1 test (1 run)
regex is sealed into the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run dates.lid
from 2027 to 2028
```

The typings line keeps Rust's name in quotes:

```lidra
fn Regex.replace_all_with "replace_all"(haystack: Text, rep: fn(Captures) -> Text) -> Text
```

## Which functions can be given one

| Go | Rust | C | In the shape |
| --- | --- | --- | --- |
| `func(A) B`, also of a named type | `impl Fn(A) -> B`, `FnMut`, `FnOnce`, `&dyn Fn`, `Box<dyn Fn>` | A function pointer, `B (*f)(A)` | `fn(A) -> B` |
| `func(A) (B, error)`, `func(A) error` | `Fn(A) -> Result<B, E>`, where `E` can be made from an error or a text | A function pointer whose shape has `fails if` | `fn(A) -> B`, and your function may fail |
| | A trait of the crate that every such closure has | | A second form of the function, named `..._with` |

`lidra guide go regexp` and the typings show these functions whether your program calls them or not, so you do not have to call one to find it.

These still need a small file in the library's language, beside the program:

- A function that takes a whole Go interface or Rust trait for the program to fill, such as Go's `http.Handler`.
- A Rust plain function pointer, `fn(A) -> B`, which is no more than an address.
- A function that takes a function that takes a function.
- Go's channels.

## When your function fails

A function you give a library may fail, like any Lidra function. What happens then depends on whether the library has room for an error at that place. In both cases the call that was running fails with your own Lidra error, and the library never gets a made-up answer.

**Where the library's function type can give an error**, your error goes in as one. The library stops as it would for an error of its own. Go's `filepath.WalkDir` takes a `func(...) error`, and ends its walk:

```lidra
import walk_dir from go "path/filepath"
  access Files

error Secret(path: Text) "{path} is not to be read"

fn main(terminal: system.Terminal) {
  match walk_dir(
    root: "tree",
    fn_: fn(path, _, _) {
      if path.ends_with("secret.txt") { fail Secret(path) }
      terminal.print(path)
    },
  ) {
    Secret(path) => terminal.print("the walk ended at {path}")
    GoError(said) => terminal.print(said)
  }
}
```

```console
$ lidra run walking.lid
tree
tree/a
tree/a/one.txt
the walk ended at tree/a/secret.txt
```

**Where it cannot**, Lidra stops the library's call at once. `ReplaceAllStringFunc` takes a `func(string) string`, which has no way to report an error:

```lidra
error Banned(name: Text) "{name} may not be named"

fn shout(line: Text) -> Text fails GoError, Banned {
  const names = try must_compile("@[a-z]+")
  const loud = try names.replace_all_string_func(
    src: line,
    repl: fn(name) {
      if name == "@bo" { fail Banned(name) } else { name.uppercase() }
    },
  )
  "{loud} ({try names.to_text()})"
}
```

Called with `"hi @ann and @bo"` and then with `"hi @ann"`, with each result printed:

```console
$ lidra run stopping.lid
stopped at @bo
hi @ANN (@[a-z]+)
```

:::why
The alternative to stopping would be to hand the library an empty value and fail afterwards. A loop in the library could then go on forever, or the library could write something wrong to a file. Stopping costs one restart in the worst case and can never produce a wrong result.
:::

### What survives a stop

| The library | After a stop |
| --- | --- |
| Go, in any place | What your program holds of the library stays usable |
| Rust in a helper, or with `unsafe` | What your program holds stays usable |
| A sealed Rust crate | The crate starts afresh. Values held from before fail from then on with an error named `LibraryRestarted` |
| A C library | The library starts afresh, with the same effect. A shape with [`fails if`](#fails-if) avoids the stop |

A longer program shows both cases for Rust. `words.rs` also has a type with two methods, one whose closure can give an error and one whose closure cannot:

```rust
use std::error::Error;

/// Counts the words it was shown. It stays in Rust.
pub struct Counter { seen: u32 }
impl Counter {
    pub fn new() -> Counter { Counter { seen: 0 } }
    pub fn seen(&self) -> u32 { self.seen }

    /// The function cannot give an error here.
    pub fn each(&mut self, text: &str, by: impl Fn(&str) -> String) -> String {
        let mut made = Vec::new();
        for word in text.split(' ') { self.seen += 1; made.push(by(word)) }
        made.join(" ")
    }

    /// Here it can, and the error is let through.
    pub fn each_checked(&mut self, text: &str, by: impl Fn(&str) -> Result<String, Box<dyn Error>>) -> Result<String, Box<dyn Error>> {
        let mut made = Vec::new();
        for word in text.split(' ') { self.seen += 1; made.push(by(word)?) }
        Ok(made.join(" "))
    }
}
```

```lidra
import Counter, sorted from rust "words.rs"

error Rude(word: Text) "{word} is rude"

fn polite(word: Text) -> Text fails Rude {
  if word == "darn" { fail Rude(word) }
  word.uppercase()
}

fn run(terminal: system.Terminal) fails RustError {
  const longest_first = try sorted(
    words: ["fig", "banana", "pear"],
    by: fn(a, b) { b.characters.count - a.characters.count },
  )
  terminal.print(longest_first.join(" "))

  const counter = try Counter.new()
  terminal.print(try counter.each(
    text: "tea for two",
    by: fn(word) { word.uppercase() },
  ))

  match counter.each_checked(text: "oh darn it", by: polite) {
    Rude(word) => terminal.print("let through: {word}")
    RustError(name, said) => terminal.print("{name}: {said}")
    line => terminal.print(line)
  }
  terminal.print("seen {try counter.seen()}")

  match counter.each(text: "oh darn it", by: polite) {
    Rude(word) => terminal.print("stopped: {word}")
    RustError(name, said) => terminal.print("{name}: {said}")
    line => terminal.print(line)
  }
  match counter.seen() {
    RustError(name, said) => terminal.print("{name}: {said}")
    seen => terminal.print("seen {seen}")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run words.lid
banana pear fig
TEA FOR TWO
let through: darn
seen 5
stopped: darn
LibraryRestarted: the library has restarted since this was made, so it is gone
```

After `each_checked` let the error through, the counter was still there and had seen five words. After `each` had to be stopped, the sealed crate started afresh and the counter was gone. A sealed Rust crate cannot be unwound from the middle of a call, so a fresh start is the only safe state to leave it in.

A bug inside your function, or a stop of the task it runs in, is held back until the library's call is over and its whole answer is read. It then goes on as it would anywhere else.

## Calling the library from inside your function

Your function may call the same library. It often has to: in the regex example, `found.name("year")` and `year.as_str()` are calls into the crate from inside a function that the crate is running.

Three rules follow from what the library lent you.

| What you do | What happens |
| --- | --- |
| Keep a value that was only lent to your function, and use it after the function returned | The use fails with an error named `Ended`, such as `Ended: this Found was only lent to a function, which is over` |
| Use a Rust value that the running call is changing | The use fails with a `RustError` named `InUse`, such as `InUse: this Word is being changed by the call that runs this function`. Rust itself would refuse that code when compiled |
| Call an `async` function of a sealed crate from inside a function that another `async` call is running | The inner call fails with a `RustError` named `Waits`: Tokio cannot start again there |

Go has no rule about values in use. Where a sealed Go library ends up waiting for itself, Go notices that nothing can go on. The call fails with a `GoError` named `Deadlock`, and the library starts afresh. In a helper that also has other work, only a time limit ends such a call.

## Functions that a library keeps

A library may keep your function and call it during a later call. A server that is given a handler works this way: the call that serves goes on, and runs your function for each request.

Unless the import says `together`, one of your functions runs at a time, also when the library asks from several goroutines or threads at once. The others wait for their turn.

For Go and Rust you write nothing to allow this. For C the header does not say whether a function is kept, so the typings do: see [`kept by`](#kept-by) below.

## Rust calls that wait

An `async fn` in Rust has the same shape in Lidra as any other function, and a call to it waits for the result.

```rust
pub async fn later(number: u32) -> u32 { number * 2 }
```

```lidra
fn later(number: UInt32) -> UInt32
```

`try later(21)` gives `42`. The glue here is what drives the function to its end, and `lidra check` reports it like any other glue: `Writing glue for shelf.rs: later`. The whole example is on the [Rust](rust.md#async) page.

| Question | Answer |
| --- | --- |
| What drives the function? | Tokio where the crate depends on Tokio, in the version that the crate asks for. Otherwise a short loop that Lidra brings |
| How long does that live? | As long as the library runs, so a connection that one call opened serves the next |
| Can several calls wait at once? | Yes, when the import says `together`. Otherwise one call runs at a time |
| What about a stream of results? | It is read to its end, like an iterator, and the call gives a `List` |
| Can a sealed crate wait for the network? | No. A crate with `access Network` runs in a helper. A sealed one can wait for time and for its own work |

:::why
Crates made for Tokio stop with a panic when it is not running, so Lidra must bring Tokio for them. Bringing it always would add code to every crate that needs none. So the crate's own dependencies decide.
:::

## C functions

A C library takes a function as a function pointer. The mechanism is the same as for Go and Rust, but a header leaves two more things open, so `lidra check` asks about them once and your answers go in the typings file. The questions that every C function raises are on the [C](c.md#what-the-header-leaves-open) page.

This header, `bell.h`, has function pointers of each kind:

```c
/* Calls step for each number below count and adds up what it gives.
   A result below 0 stops it, and sum_each gives -1. */
int sum_each(int count, int (*step)(int n));

/* The same, with a pointer that is handed back to step. */
int sum_each_with(int count, int (*step)(void *data, int n), void *data);

typedef struct bell bell;
bell *bell_new(void);
void bell_free(bell *it);

/* Keeps run, and calls it at every ring from then on. */
void bell_on_ring(bell *it, void (*run)(int times));
int bell_ring(bell *it);
```

The check asks, for each function that takes one, whether the library keeps it:

```text
rings.lid:4:3: bell.h leaves open whether it keeps step, and what sum_each_with's results mean
    sum_each_with,
    ^
  in C: int sum_each_with(int count, int (*step)(void *, int), void *data)
  try in typings/bell.h.c.types.lid, if every result is good: fn sum_each_with(count: Int32, step: fn(data = None, Int32) -> Int32, data = None) -> Int32
  or, if others than 0 are errors: fn sum_each_with(count: Int32, step: fn(data = None, Int32) -> Int32, data = None) fails unless 0
  or, if it keeps step after the call: add kept by library after step's type
rings.lid:6:3: bell.h leaves open whether it keeps run
    bell_on_ring,
    ^
  in C: void bell_on_ring(bell *it, void (*run)(int))
  try in typings/bell.h.c.types.lid: fn bell_on_ring(it: Bell, run: fn(Int32))
  or, if it keeps run after the call: add kept by it after run's type, until it is freed, or kept by library
```

These typings answer them:

```lidra
typings for c "bell.h"

type Bell freed by bell_free

fn sum_each(count: Int32, step: fn(Int32) -> Int32 fails if -1) -> Int32 fails if -1

fn sum_each_with(
  count: Int32,
  step: fn(data = None, n: Int32) -> Int32,
  data = None
) -> Int32 fails if -1

fn bell_on_ring(it: Bell, run: fn(Int32) kept by it)

fn bell_ring(it: Bell) -> Int32

fn bell_new() -> Bell
```

```lidra
module Rings "Let a C library call the program."

import sum_each,
  sum_each_with,
  bell_new,
  bell_on_ring,
  bell_ring from c "bell.h"

fn run(terminal: system.Terminal) fails CError {
  const all = try sum_each(
    count: 4,
    step: fn(n) { n },
  )
  const steps = try sum_each_with(
    count: 4,
    step: fn(n) {
      if n > 1 { n } else { 0 }
    },
  )
  terminal.print("{all} {steps}")

  const bell = try bell_new()
  try bell_on_ring(
    it: bell,
    run: fn(times) { terminal.print("ring {times}") },
  )
  const _ = try bell_ring(bell)
  const rings = try bell_ring(bell)
  terminal.print("{rings} rings")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run rings.lid
6 5
ring 1
ring 2
2 rings
```

### With and without a `void *`

C libraries usually pass a `void *` beside a function pointer and hand it back at each call, so that the function can find its data. Lidra does not need it. Each Lidra function that a library holds gets a C function of its own, so the function already knows what it belongs to, and a Lidra function carries the values it uses with it.

| In C | In the shape | In your program |
| --- | --- | --- |
| `int (*step)(int n)`, with no `void *` | `step: fn(Int32) -> Int32` | `step: fn(n) { ... }` |
| `int (*step)(void *data, int n), void *data` | `step: fn(data = None, n: Int32) -> Int32, data = None` | `step: fn(n) { ... }`: neither `data` is given, and your function does not get one |

Both forms are called the same way, as `sum_each` and `sum_each_with` are above. A library that takes a function pointer with no `void *` beside it, which is common, works without anything extra.

There are 64 C functions for each such input. If a library already holds 64 Lidra functions for one input, a call that gives it another fails and says so.

:::why
C's own way would have the author say in the typings which input is the `void *` for which function. Of the 32 functions in the expat library that take a function, 29 have no `void *` beside it at all. A C function for each Lidra function works for all of them and asks nothing.
:::

### What your function takes and gives

The function's own inputs are listed in C's order. An input with a fixed value, such as `data = None`, is not given to your function.

| C gives your function | Your function gets |
| --- | --- |
| A number, an `enum` | The number type of the same size |
| `const char *` | A copy, as `Text` |
| Bytes with their count beside them | `Bytes` |
| A struct with visible fields | A copy, as a record |
| A handle (a held type) | The handle, lent: using it after your function returned fails with `Ended` |

Your function can give back a number, a `Bool`, an `enum` or nothing. It cannot give back text, because C does not say who would free it.

### `kept by`

Without `kept by`, the library may call your function only while the call that was given it runs. Lidra lets go of the function when that call returns, and a library that calls it later makes the running call fail with a `CError` named `Ended`.

| Words after the function's type | The library may call your function |
| --- | --- |
| None | While the call runs |
| `kept by it` (the name of an input that is a handle) | Until that handle is freed |
| `kept by library` | Until the library ends |

`bell_on_ring` above says `kept by it`, so the bell can call `run` at every later `bell_ring` until the bell is freed.

### `fails if`

C has no errors, so a C function pointer has no room for one. `fails if` after your function's result type says what C gets when your function fails. The library then ends its work in its own way, and the call that was running fails with your Lidra error.

Without `fails if`, a function that fails stops the library at once, as described under [When your function fails](#when-your-function-fails): a sealed library starts afresh, and what was held from it is gone.

```lidra
error TooFar(at: Int32) "{at} is too far"

fn careful(n: Int32) -> Int32 fails TooFar {
  if n == 2 { fail TooFar(n) }
  n
}

fn run(terminal: system.Terminal) fails CError {
  const bell = try bell_new()
  const _ = try bell_ring(bell)

  match sum_each(count: 4, step: careful) {
    TooFar(at) => terminal.print("the library was told: stopped at {at}")
    CError(said) => terminal.print(said)
    sum => terminal.print("{sum}")
  }
  terminal.print("{try bell_ring(bell)} rings")

  match sum_each_with(count: 4, step: careful) {
    TooFar(at) => terminal.print("the library was stopped at {at}")
    CError(said) => terminal.print(said)
    sum => terminal.print("{sum}")
  }
  match bell_ring(bell) {
    CError(name, said) => terminal.print("{name}: {said}")
    rings => terminal.print("{rings} rings")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run stopping.lid
the library was told: stopped at 2
2 rings
the library was stopped at 2
LibraryRestarted: the library has restarted since this was made, so it is gone
```

`sum_each` has `fails if -1` on `step`, so C got -1, returned by itself, and the bell was still usable. `sum_each_with` has none, so the sealed library was stopped and started afresh, and the bell was gone.

An `unsafe` import runs inside your program and cannot be stopped. There, a function that can fail needs `fails if`, and the check refuses a call without it:

```text
direct.lid:14:54: sum_each_with takes a function that cannot fail, but this one can fail with TooFar
    terminal.print("{try sum_each_with(count: 4, step: careful)}")
                                                       ^
  its import says unsafe, so nothing can stop bell.h when that fails. Handle the failure inside it, or say in typings/bell.h.c.types.lid what C gets then: fails if, after what the function gives
```

## When glue is written, and what it costs

Lidra finds each library function that your program calls with a function of its own, each `async` Rust function it calls, and each set of types it calls a [generic Go function](go.md#generic-functions) with. The library's bridge gets glue for those and no others.

- **A program that uses none gets none.** It builds to the same library code as if glue did not exist, and is not one byte larger.
- **A new use builds the bridge again, once.** That takes seconds for Rust and C, and 10 to 30 seconds for sealed Go.
- **Glue is kept in Lidra's cache**, with the bridge, and not in your project. It says nothing about your program, so there is nothing for you to read or keep right.
- **`lidra check` names what it writes**: `Writing glue for regexp: Regexp.replace_all_string_func`.

A call from a sealed library back into your program is quick: 0.2 µs for Go in one trial. From a helper process it takes about as long as a call into the helper, some 30 µs, because it crosses between two processes. A sort that asks your function for every comparison is then slow, and `lidra check` warns:

```text
sorting.lid:7:29: warning: sorted runs in a helper, so each time it compares two things it crosses to this program and back, about 30 microseconds
    const longest_first = try sorted(
                              ^
  for a long list, Lidra's own sorted_by needs no library
```

## See also

- [Classes and callbacks](classes-and-callbacks.md)
- [Go](go.md)
- [Rust](rust.md)
- [C](c.md)
- [Where a library runs](where-libraries-run.md)
- [Sorting](../library/sorting.md)
