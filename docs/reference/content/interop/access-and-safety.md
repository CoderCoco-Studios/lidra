---
title: Access, crashes and unsafe
summary: What an imported library may reach, where it runs, what happens when it crashes, the unsafe line, and the errors a call to a library fails with.
---

A library of another language is code that Lidra cannot check. It can read a file that the program was never handed, crash, or throw anything. Lidra puts three limits around it: the import says what the library may reach, the library runs where a crash cannot end the program, and every call can fail with an error that the program has to handle.

This page covers those limits for all six languages. The lines it describes stand under an import, indented. Their grammar is in [Source files](../reference/source-files.md#lines-under-an-import).

## What a library may reach

A Lidra function reaches a file, the network or another program only through a value that `main` was handed, as [Access: what a program can reach](../guide/access.md) explains. A library has no such values. An `access` line under its import says what it may reach instead. With no line, it reaches nothing outside itself.

This program reads a file through Node's own `node:fs` module:

```lidra
module Notes "Show the note that is kept in a file."

import read_file_sync from js "node:fs"

fn main(terminal: system.Terminal) {
  match read_file_sync(path: "note.txt", encoding: "utf8") {
    JSError(said) => terminal.print(said)
    note => terminal.print(note.trimmed())
  }
}
```

```console
$ lidra run notes.lid
node:fs may not reach files here. Its import needs: access Files
```

The call failed with a `JSError`, and the message names the line to add:

```lidra
import read_file_sync from js "node:fs"
  access Files
```

```console
$ lidra run notes.lid
Buy tea.
```

### The access lines

| Line | Allows |
| --- | --- |
| None, or `access none` | Nothing outside the library's own files |
| `access Files` | Reading and writing files |
| `access Programs` | Starting other programs |
| `access Network` | Connecting to other machines |
| `access Files, Network` | Several, separated by commas |
| `access Browser` | For JavaScript: the library runs on the page, and reaches what the browser offers. See [JavaScript libraries in pages and .wasm files](../platforms/javascript-in-wasm.md) |
| `access everything "why"` | All of it, native code included. The reason is required (`JS-022`) |

The names are fixed, and the checker refuses any other:

```console
$ lidra check notes.lid
notes.lid:4:10: a library can be given Files, Programs, Network, Browser, none or everything, not Disk
    access Disk
           ^
  module Notes: Show the note that is kept in a file.
```

```console
$ lidra check notes.lid
notes.lid:4:10: access everything needs a reason in quotes
    access everything
           ^
  module Notes: Show the note that is kept in a file.
```

An access line is coarser than a program's own access. `access Files` allows every file, not one folder, because a library is not handed a `system.Files` value that could be narrowed.

### One library, one answer

A library runs in one place, so two imports of it say the same about `access` and `unsafe`. The checker refuses the later one that differs (`IMP-015`):

```console
$ lidra check cart.lid
cart.lid:5:1: another import of semver says access none, and a library runs in one place, so all of its imports say the same
  import valid from js "semver"
  ^
  module Cart: Say which version of a package comes next.
```

All JavaScript libraries of a program share one Node, all Python libraries one Python, and all Java libraries one JVM. What one import of a language allows, every library of that language can do. `lidra intent` shows the sum for each language (`JS-024`):

```console
$ lidra intent notes.lid
module Notes: Show the note that is kept in a file.
packages
  js together may reach: Files
```

### How firmly each language is held

| Where the library runs | Held to its `access` lines |
| --- | --- |
| Rust, Go or C, sealed inside the program | Yes. The library asks Lidra for each file, and a call that reaches for more fails and names the line to add (`LIB-014`) |
| JavaScript, in Node | Against accidents. Node runs with its permission mode on (`JS-020`) |
| Python | Against accidents. A hook refuses a file, a program or a connection that no line allows (`PY-013`) |
| Java | No. Nothing can hold a Java library back, and its `access` lines only tell the reader |
| Rust, Go or C, in a helper or `unsafe` | No. `lidra check` says so |

Three limits apply to the middle rows:

- **They guard against accidents, not against a harmful package.** Node says of its own permissions that they do not stop malicious code. Native code inside a Python package can ask the system directly, and Python's hook does not see it.
- **Node 22 cannot refuse the network.** `lidra check` says so for each JavaScript import that does not list `system.Network` (`JS-023`):

  ```console
  $ lidra check addresses.lid
  ...
  Node here cannot refuse the network, so nothing holds slugify back from it. Node 25 can
  ```

- **A Node too old for its permission mode runs without it**, and the program warns as it starts (`JS-015`).

A Python library may always read the files of its own packages. Without `access Files` it can open no other file, and it can write none:

```console
$ lidra run stock.lid
PermissionError: stock may not reach files here. Its import needs: access Files
```

A Python helper also starts apart from the packages installed on the machine and the user's settings. It finds only what the lock file lists (`PY-011`).

[What a package can do](../packages/security.md) covers the same question for packages written in Lidra, and install scripts.

:::why
A library that needs more than its import says fails at the first test that reaches that code, with the line to add. So the line gets written when it matters, by someone who then sees it, and `lidra intent` shows a reviewer everything that the libraries of a program can reach.
:::

### What a library prints

What a JavaScript or Python library prints goes to standard error, never into the program's own output (`JS-014`). A program whose output is read by another program stays clean.

## Where a library runs

Lidra picks the first of these places that fits a library:

| Place | For | A crash |
| --- | --- | --- |
| Sealed, inside the program | C, Rust and Go that compile to WebAssembly | Is an error of the call |
| A helper, beside the program | JavaScript, Python and Java, each in its own runtime. C, Rust and Go that cannot be sealed | Is an error of the call |
| Direct, inside the program | A C, Rust or Go library whose import says `unsafe` | Ends the program |

`lidra check` says where a library runs when that is not the first choice:

```console
$ lidra check game.lid
OK: 1 module, 2 functions, 0 tests
dice.h runs in a helper, since the tools that seal a library are not all here
  try: sudo apt install wabt lld wasi-libc libclang-rt-dev-wasm32
```

A runtime (Node, Python or the JVM) starts in the background as `main` begins, and only in a program that can reach a call to it. `main` never waits for it. A first call waits only if it comes before the runtime is ready. When the program ends, it stops every helper it started (`LIB-015`, `LIB-016`).

[Where a library runs](where-libraries-run.md) describes sealing, helpers, what a call costs in each place and what differs between Linux, Windows and macOS.

## When a library crashes

A memory fault or an abort ends the whole process it happens in. A sealed library has memory of its own, and a helper is another process, so in both the crash is caught and the call fails with the language's error. The program goes on.

`stock.js` holds a class and a function that ends its process:

```js
export class Basket {
  constructor() { this.items = [] }
  add(item) { this.items.push(item); return this.items.length }
}

export function shutDown() { process.exit(3) }
```

```lidra
module Orders "Keep a basket through a crash of the library."

import Basket, shut_down from js "./stock.js"

fn run(terminal: system.Terminal) fails JSError {
  const basket = try Basket()
  const size = try basket.add("tea")
  terminal.print("{size} in the basket")
  match shut_down() {
    JSError(said) => terminal.print(said)
    text => terminal.print(text)
  }
  match basket.add("milk") {
    JSError(name, said) => terminal.print("{name}: {said}")
    more => terminal.print("{more} in the basket")
  }
  const fresh = try Basket()
  const again = try fresh.add("milk")
  terminal.print("{again} in a new basket")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run orders.lid
1 in the basket
Node stopped with exit code 3 while ./stock.js ran shut_down
LibraryRestarted: the library has restarted since this was made, so it is gone
1 in a new basket
```

Three rules hold after a crash:

- **The next call gets a fresh library**: a new helper, or new sealed memory (`LIB-002`).
- **Lidra never repeats the call that crashed** (`LIB-003`). It may have done half its work, such as sending a message.
- **Everything the library remembered is gone.** A value that the program still holds from before the crash fails with the language's error, named `LibraryRestarted` (`LIB-004`). The program makes it again, as it would reopen a lost connection.

Because the libraries of one language share a runtime, a crash in one JavaScript library loses what all JavaScript libraries of the program remembered. The same holds for Python and Java.

### A call that takes too long

A slow call is limited like any other work, with [`clock.within`](../guide/at-once.md#stopping-and-limits-on-time). When the limit passes, the call fails with `TooSlow`. A helper is replaced, and a sealed library is stopped and gets fresh memory (`LIB-022`). The next call gets a fresh library, as after a crash.

## unsafe

A C, Rust or Go library can run directly inside the program, with nothing between them. A call is then as fast as a call in C, and a crash in the library ends the program. The import says so, with a reason:

```lidra
import rolls_needed from c "dice.h"
  unsafe "Runs for every frame."
```

```console
$ lidra check game.lid
OK: 1 module, 2 functions, 0 tests
dice.h runs directly in the program
```

- **The reason is required** (`LIB-006`). `lidra intent` lists every `unsafe` import with its reason, so a reviewer sees what could end the program (`LIB-009`):

  ```console
  $ lidra intent game.lid
  module Game: Say how many rolls a game of dice needs.
  packages
    c dice.h for Game
      unsafe: Runs for every frame.
  ```

- **Nothing holds an `unsafe` library to its `access` lines.**
- **A call looks the same in all three places** and can fail in all three, so adding or removing `unsafe` changes no other line of the program.
- **JavaScript, Python and Java cannot be `unsafe`** (`LIB-007`). Their runtimes are separate processes:

  ```console
  $ lidra check notes.lid
  notes.lid:4:3: JavaScript runs in Node, beside the program, so its import cannot be unsafe
      unsafe "It is quick."
      ^
    module Notes: Show the note that is kept in a file.
  ```

  ```console
  $ lidra check stock.lid
  stock.lid:4:3: Python runs beside the program, so its import cannot be unsafe
      unsafe "It is called for every order."
      ^
    module Stock: Reserve what a customer orders.
  ```

Use `unsafe` when a measurement shows that the sealed library is too slow for the job, not before. [C](c.md), [Rust](rust.md) and [Go](go.md) say what is still caught in an `unsafe` library of each language.

:::why
The word is `unsafe` and not `direct` or `fast` because the reader of an import should see the risk, not the benefit. A plain import is safe from a crash, and giving that up takes extra words and a reason.
:::

## Several calls at once

Tasks can call one library at the same time, and each gets the result of its own call (`IMP-040`). How the library runs them depends on its language:

| Library | Calls |
| --- | --- |
| JavaScript | Run together, as JavaScript does by itself. A call that waits for a promise lets the others carry on |
| Python | Take turns, unless the function is `async` or the import says `together` |
| Java, and C, Rust or Go in a helper or `unsafe` | Take turns, unless the import says `together` |
| C, Rust or Go, sealed | Take turns |

`together` is a line under the import. It is a promise by the program's author that the library can run two calls at once, which a library's types do not say:

```lidra
import count_slowly from python "stock.py"
  together
```

Three calls to a Python function that sleeps for one second take three seconds without the line and one second with it. [Python](python.md#several-calls-at-once) shows the program. [Tasks and shared values](../reference/concurrency.md) and [Race tests](../testing/race-tests.md) cover what `together` means for the rest of the program.

## The errors

Every call to a library can fail, and the checker treats it so (`ERR-040`). A call that ignores this is refused, like any call to a function that `fails`. See [Errors](../guide/errors.md).

Each language has one error type. The standard library declares all six with the same fields:

```lidra
export error JSError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
```

| Field | Holds |
| --- | --- |
| `library` | The library, as the import names it: `slugify`, `./stock.js`, `stock.py` |
| `name` | The library's own name for the error, such as `RangeError` or `KeyError`, or empty |
| `code` | Its code, such as `ENOENT`, or empty |
| `said` | Its words. This is also the error's `message` |
| `trace` | Where it happened inside the library, where that is known |

`PythonError`, `JavaError`, `RustError`, `GoError` and `CError` are declared the same way.

`stock.js` throws a `RangeError` with a code of its own:

```js
export function reserve(item, amount) {
  if (amount > 3) throw Object.assign(new RangeError(`only 3 ${item} left`), { code: 'E_SOLD_OUT' })
  return `${amount} ${item} reserved`
}
```

```lidra
match reserve(item: "kettles", amount: 5) {
  JSError(library, name, code, said) => terminal.print(
    "{library} | {name} | {code} | {said}",
  )
  done => terminal.print(done)
}
```

```console
$ lidra run orders.lid
2 kettles reserved
./stock.js | RangeError | E_SOLD_OUT | only 3 kettles left
...
```

### What becomes an error

| In the library | The call fails with |
| --- | --- |
| A thrown exception in JavaScript, Python or Java | The error, with the exception's class as `name` and its message as `said` |
| A value thrown in JavaScript that is no error object | `JSError`, with the value's text as `said` (`ERR-045`) |
| An `Err` or a panic in Rust, an `error` or a panic in Go | `RustError`, `GoError` |
| A result that the typings of a C function call an error | `CError` (`ERR-047`) |
| A value that does not fit its typings line | The error, with `said` naming the place: `kinds[1]: 2 is not a text` |
| Something the import's `access` does not allow | The error, with `said` naming the line to add |
| A crash, or the end of the helper | The error, with `said` such as `Node stopped with exit code 3 while ./stock.js ran shut_down` |
| A value made before a crash | The error, with `name` `LibraryRestarted` |
| A failing Lidra function that the library called | That function's own error. See [Classes and callbacks](classes-and-callbacks.md#when-your-function-fails) |

Two errors of the standard library come from reading a value and from limits, not from the library itself: [`WrongKind`](typings.md#any), when `Any.read` finds another kind of value than its place wants, and `TooSlow`, from `clock.within`.

### Giving a library's error a name

An error with a clear meaning can become one of the program's own. An `error` line under the import names the library's error and the program's:

```lidra
import reserve from js "./stock.js"
  access none
  error E_SOLD_OUT as SoldOut

error SoldOut(why: Text) "Sold out: {why}."

fn order(item: Text, amount: Int) -> Text fails SoldOut, JSError {
  try reserve(item, amount)
}

fn main(terminal: system.Terminal) {
  match order(item: "kettles", amount: 5) {
    SoldOut as it => terminal.print(it.message)
    JSError(said) => terminal.print("something else went wrong: {said}")
    done => terminal.print(done)
  }
}

test sold_out: order(item: "kettles", amount: 5) fails SoldOut
```

```console
$ lidra run orders.lid
Sold out: only 3 kettles left.
```

- The library's error is matched by its `name`, its `code` or its type (`ERR-042`). A name with characters that a Lidra name cannot hold is written in quotes.
- For Python, the line takes the class it names and every class that inherits from it (`PY-009`): `error ValueError as BadWord` also takes a library's own `class Broken(ValueError)`.
- If the program's error has a `Text` field, it is filled with what the error is about: the path for an error about a file, and otherwise the library's words.
- Every call to the library can then fail with the named error too. The language's error stays on the list, because a library can always fail in a way that nobody predicted.

## In tests

A test calls the real library, in the same helper or sealed copy that the program uses. Two rules keep tests from doing harm:

- A test that can reach a library whose `access` includes the network must swap the library for a mock, or the import must say `test real` with a reason (`TEST-054`).
- A mock of a library is held to the library's typings.

A mock can also be given trouble: `post.becomes(Broken)` makes each call fail with the library's error, so that a test can prove what the program does then. `Trouble` is a choice type of the standard library. [Mocks](../testing/mocks.md#a-library-in-another-language) covers all of this.

## See also

- [Using libraries from other languages](overview.md)
- [Where a library runs](where-libraries-run.md)
- [Access: what a program can reach](../guide/access.md)
- [What a package can do](../packages/security.md)
- [Errors](../guide/errors.md)
- [Mocks](../testing/mocks.md)
