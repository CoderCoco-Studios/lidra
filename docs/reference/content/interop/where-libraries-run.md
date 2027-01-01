---
title: Where a library runs
summary: Sealed, in a helper process, or direct: which place each language and build output gets, what each costs, and what a crash does.
---

A memory fault or an abort ends the whole process it happens in, and no language can reliably catch one there. So Lidra does not load another language's library into your program's process by default. A plain import is safe from a crash in the library, and giving that up takes an extra word and a reason.

Within that rule, Lidra picks the fastest safe place for each library, and `lidra check` tells you which one and why. A call looks the same in all of them and can fail in all of them, so moving a library from one place to another changes no other line of your program.

## Three places

| Place | What it is | One call costs | A crash in the library |
| --- | --- | --- | --- |
| **Sealed** | The library is compiled to WebAssembly and built into your program, with memory of its own | 0.05 to 5 µs | The call fails with the language's error. The program goes on |
| **A helper** | A second process beside your program that holds the library, or the runtime that runs it | 30 to 80 µs | The call fails with the language's error. The program goes on |
| **Direct** | The library is linked into your program as machine code. Only where the import says `unsafe` | Under 1 µs | Ends the program |

Times are from trials on one Linux machine. A µs is a millionth of a second.

Lidra takes the first place that fits:

```text
Does the import say unsafe?            yes -> direct
Is it JavaScript, Python or Java?      yes -> a helper: Node, Python or the JVM
Can it be compiled to WebAssembly,
and does it need no network, no
other programs, no threads and
no calls at once?                      yes -> sealed
Otherwise                                  -> a helper of its own
```

## Which place each language gets

| Language | Plain import | Moves to a helper when | `unsafe` |
| --- | --- | --- | --- |
| [C](c.md) | Sealed, where Lidra has the source | It is taken `from system`, or the import says `together` | Direct |
| [Rust](rust.md) | Sealed | The import says `access Network` or `together`, or the crate needs threads or C code that does not compile to WebAssembly | Direct |
| [Go](go.md) | Sealed, all Go packages together | Any Go import says `access Network` or `access Programs`. All Go packages then move together | Direct |
| [JavaScript](javascript.md) | A helper: Node | Always | Refused |
| [Python](python.md) | A helper: Python | Always | Refused |
| [Java and Kotlin](java.md) | A helper: the JVM | Always | Refused |

`lidra check` says where each library runs after every check. These are the lines it prints:

```text
dice.h is sealed into the program
sqlite3 runs in a helper, since it is the system's own and there is no source to seal. Nothing holds it to its access lines
shelf.rs runs in a helper, since its import says access Network, and a sealed library has no way to the network. Nothing holds it to its access lines
shaky.h runs in a helper, since its import says together, and a sealed library makes one call at a time
shelf.rs runs directly in the program. As WebAssembly it is sealed all the same
Needs Java 21, for org.jsoup:jsoup
```

Libraries share a place by language:

- **All JavaScript libraries share one Node**, all Python libraries one Python, and all Java libraries one JVM.
- **All Go packages share one Go runtime**, sealed or in a helper, so that one package's values can be given to another.
- **Each Rust crate and each C library** has a place of its own.

## Sealed

A sealed library is compiled to WebAssembly by its own language's compiler: Clang for C, Cargo for Rust, Go for Go. Lidra turns that WebAssembly into C with `wasm2c` and builds the C into your program. The program needs no WebAssembly engine, and nothing extra ships with it.

- **It has memory of its own** and cannot reach your program's. A write outside it, a panic and an abort are caught, and the call fails with the language's error.
- **It reaches only what its `access` lines list.** A sealed library has to ask Lidra for each file, so here an `access` line is enforced, not only stated. It always gets the time and random numbers. What it prints goes to standard error. See [Access, crashes and unsafe](access-and-safety.md).
- **It can be stopped.** A call that runs past a time limit is ended, also inside a loop, and the next call gets a fresh library.
- **It makes one call at a time.**
- **It costs some speed.** In trials, zlib took 62 ms for 10 MB sealed against 36 ms direct, and SQLite 1.6 seconds against 1.0 for a million rows.
- **It is built once** for each version of the library, and kept in Lidra's cache.
- **The program can still become WebAssembly** itself, since every sealed library already is.

:::why
The alternatives were a helper for everything, or linking libraries in as other languages do. A sealed call is 10 to 1,000 times quicker than a call to a helper and as safe. A linked library is quicker still, but a fault in it ends the program. Turning the WebAssembly into C, instead of shipping an engine such as Wasmtime, adds nothing to programs that Lidra's own toolchain does not already have.
:::

### What cannot be sealed

A library runs in a helper instead when it:

- makes several calls at once, or needs threads;
- needs sockets, so anything with `access Network`;
- starts other programs (`access Programs`);
- has assembler without a plain C form, needs a graphics card, or needs more than 4 GB;
- comes without source, such as a C library `from system`.

### What sealing needs

Sealing needs tools beside the language's own compiler:

| Tool | For | On Ubuntu |
| --- | --- | --- |
| WABT, for `wasm2c` | Turning WebAssembly into C | `wabt` |
| `wasm-ld` | Linking WebAssembly | `lld` |
| WebAssembly's C library | Every sealed library | `wasi-libc` |
| Clang's runtime for WebAssembly | Every sealed library | `libclang-rt-dev-wasm32` |
| Rust's `wasm32-wasip1` target | Rust crates | `rustup target add wasm32-wasip1` |

On macOS and Windows, install WABT and the WASI SDK, and set `WASI_SDK_PATH` to the SDK's folder. Lidra uses the SDK's Clang wherever that variable is set.

Without the tools a library still works. It runs in a helper, and `lidra check` says what to install:

```text
semver runs in a helper, since the tools that seal a library are not all here
  try: sudo apt install wabt lld wasi-libc libclang-rt-dev-wasm32
native: yes. page: no, it has no Screen and 1 more. wasm: no, semver cannot be sealed (releases.lid:5).
```

```text
semver runs in a helper, since the part of Rust that seals a library is not here
  try: rustup target add wasm32-wasip1
```

### A sealed library stays sealed

For a C library, `packages.lock` keeps the word `sealed` on its line once it was sealed:

```text
c "miniz" 3.0.2 "sha256-ada38db0b703a56d3dd6d57bf84a9c5d664921d870d8fea4db153979fb5332c5" sealed
```

If the library can no longer be sealed, after an update or on a machine without the tools, the check stops:

```text
sums.lid:4:36: miniz was sealed into the program, and now cannot be, since the tools that seal a library are not all here
  import mz_crc32, mz_version from c "miniz"
                                     ^
  try: sudo apt install wabt lld wasi-libc libclang-rt-dev-wasm32
  or, to run it in a helper: take the word sealed out of its line in packages.lock
```

A helper is not held to its `access` lines, so this is a loss of safety. Lidra makes you accept it by hand and never moves a library quietly.

## Helpers

There are two kinds of helper process.

**A runtime** runs all libraries of one language: Node for JavaScript, Python for Python, the JVM for Java. The machine that runs your program needs that runtime installed, in the version that the `needs` line of [the project file](../packages/project-file.md) names.

**A native helper** is a small program that Lidra makes for a C, Rust or Go library that cannot be sealed. `lidra build` puts it beside your program, and the machine needs nothing else, apart from the library itself for one taken `from system`.

```console
$ lidra build together.lid
Built together
Another machine needs the file together.shaky.h beside the program.
$ lidra build notes.lid
Built notes
Another machine needs sqlite3, and the file notes.sqlite3 beside the program.
$ lidra build kitchen.lid
Built kitchen
Another machine needs Java 21 or newer, and the folder kitchen.java beside the program.
```

Copy what the message names together with the program.

A helper is a normal process of the system. Nothing holds it to the `access` lines of its imports, apart from what Node and Python can enforce themselves (see [Access, crashes and unsafe](access-and-safety.md)), and `lidra check` says so for each library. Your program stops every helper it started when it ends, also one that is still starting.

### Start-up cost

| Helper | Starts | Takes | Memory while the program runs |
| --- | --- | --- | --- |
| A native helper for a C or Rust library | At the first call | About 1 ms | The library's own |
| The helper for Go | At the first call | About 6 ms | The library's own, with Go's runtime |
| Node | In the background, when `main` begins | 25 to 35 ms | About 37 MB |
| Python | In the background, when `main` begins | 25 to 35 ms | Not measured |
| The JVM | In the background, when `main` begins | Up to 70 ms | About 64 MB |

The figures are from trials on one Linux machine.

A runtime follows one rule. It is started only by a program that can reach a call to it, which Lidra works out while building. It starts early, in the background, after its version is checked, and it loads the imported libraries. `main` never waits for it. A first call then took 0.6 ms in a trial, where a runtime started at the first call would have cost the whole start. A program that ends without a call stops the runtime.

A runtime uses its memory from then on, also if nothing is called.

:::why
Starting Node at the first call makes that call 40 times slower than the ones after it, at a moment the author cannot see in the code. Starting it when `main` begins hides the cost behind the program's own start-up, and a program that cannot reach a call pays nothing.
:::

## Direct

```lidra
import counted, fall from c "shaky.h"
  unsafe "It runs for every frame."
```

`unsafe` links the library into your program as machine code, with no boundary between the two. It needs a reason in quotes, and [`lidra intent`](../tool/intent.md) lists every one, so the owner of a program sees what could end it.

- A Rust or Go **panic** during a call is still caught and fails the call.
- A **memory fault** or an abort ends the program. So does a panic in a goroutine of the library's own.
- The library can do whatever your program can. Nothing holds it to its `access` lines.
- A call that never returns cannot be stopped.
- With Go, the Go runtime stays in your program until it ends.

JavaScript, Python and Java imports cannot be `unsafe`. Node's interface for running inside another program can break in any major release, Python's needs one exact version, and a JVM inside the program takes over its signals and part of its memory for good.

## After a crash

The three programs below are the same apart from the lines under the import. The C library counts its calls in memory of its own, and `fall` writes to an address that is not its own.

```c
#include "shaky.h"

static unsigned int calls;
unsigned int counted(void) { return ++calls; }
void fall(void) { volatile int *nowhere = (int *)0xFFFFFFF0u; *nowhere = 1; }
```

```lidra
module Sealed "Carry on when a library crashes."

import counted, fall from c "shaky.h"

fn run(terminal: system.Terminal) fails CError {
  terminal.print("call {try counted()}")
  terminal.print("call {try counted()}")
  match fall() {
    CError(said) => terminal.print(said)
  }
  terminal.print("call {try counted()}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
```

Sealed, the fault is an error and the program goes on:

```console
$ lidra run sealed.lid
call 1
call 2
shaky.h reached outside its memory while it ran fall
call 1
```

With `together` under the import, the library runs in a helper. The system ends the helper, and the program goes on:

```console
$ lidra run together.lid
call 1
call 2
shaky.h was stopped by signal 11 while it ran fall
call 1
```

With `unsafe "It runs for every frame."` under the import, the fault is in your program's own process:

```console
$ lidra build unsafe.lid
Built unsafe
$ ./unsafe
call 1
call 2
Segmentation fault
```

The safe places follow the same three rules:

1. **The next call gets a fresh library**: new sealed memory, or a new helper. The counter above starts at 1 again.
2. **Lidra never repeats the call that crashed.** It may have done half its work, such as sending a message.
3. **Everything the library remembered is gone.** Using a handle from before the crash fails with the language's error, named `LibraryRestarted`: `the library has restarted since this was made, so it is gone`. Your program opens it again, as it would a lost connection.

Since libraries share a place by language, a crash in one JavaScript library loses what all JavaScript libraries of the program remembered, and likewise for Python, Java and Go. A crashed runtime is reported with its exit: `Java stopped with exit code 3 while Tea.java ran Tea.end`.

This guards against accidents. It is not a wall against a harmful package: a library in a helper can do what any program of the user can. See [What a package can do](../packages/security.md).

## In each build output

A native program has all three places. The other outputs have no second process to start, so only what is sealed can go along.

| Library | Native program | Page (`--page`) | `.wasm` file (`--wasm`) | Phone (`--android`) |
| --- | --- | --- | --- | --- |
| C, Rust or Go, sealed | Sealed | Sealed inside | Sealed inside | Not built for phones in Lidra 0.2.0 |
| C with `unsafe` | Direct | Built straight into the WebAssembly | Built straight into the WebAssembly | Not built |
| Rust or Go with `unsafe` | Direct | Sealed all the same | Sealed all the same | Not built |
| C, Rust or Go that needs a helper | A helper | Refused | Refused | Refused |
| JavaScript | Node | Runs in the browser, where the library fits one | Compiled along, where it can be | Refused |
| Python, Java | Their runtime | Refused | Refused | Refused |

JavaScript on a page and in a `.wasm` file is its own subject: see [JavaScript libraries in pages and .wasm files](../platforms/javascript-in-wasm.md).

The last line of every `lidra check` says which outputs the program can build for, and names the import that is in the way:

```text
native: yes. page: no, it has no Screen. wasm: yes.
native: yes. page: no, it has no Screen and 1 more. wasm: no, shelf.rs cannot be sealed (place_access.lid:3).
native: yes. page: no, it has no Screen and 1 more. wasm: no, org.jsoup:jsoup needs Java (titles.lid:4).
native: linux, mac. not windows: c "sqlite3" is not there (notes.lid:4). page: no, it has no Screen and 1 more. wasm: no, sqlite3 cannot be sealed (notes.lid:4).
```

`lidra build` refuses with the same reason:

```text
words.lid:3:1: java.util needs Java, which a .wasm file for the command line does not have
  import ArrayDeque from java "java.util"
  ^
```

```text
game.lid:4:1: dice.h is in machine code, which Lidra does not build for phones yet
  import ways, die_name, highest from c "dice.h"
  ^
```

```text
titles.lid:4:1: org.jsoup:jsoup needs Java, which an app on a phone does not have
  import Jsoup from java "org.jsoup:jsoup"
  ^
```

Inside WebAssembly a sealed library keeps memory of its own, and a crash in it is still an error of the call. To see whether a program behaves the same there, run its tests both ways:

```console
$ lidra test game.lid --wasm
OK: 1 module, 2 functions, 1 test (unchanged)
dice.h is sealed into the program
wasm: 1 test gave the same.
```

:::planned
C, Rust and Go libraries are designed to be sealed into phone apps as they are everywhere else. Lidra 0.2.0 does not build them for phones, and `lidra build --android` says so for each import.
:::

### Build time and size

| Library | First check | Adds to the program |
| --- | --- | --- |
| C, sealed | Seconds | The library, as compiled C |
| Rust, sealed | Seconds to tens of seconds, by the size of the crate | The crate |
| Go, sealed | 10 to 30 seconds | Go's runtime with the packages: several megabytes |
| Anything in a runtime | The time to fetch the package | Nothing: the packages lie beside the program |

`lidra check`, `lidra test` and `lidra run` build a large sealed library the quick way, so that you are not kept waiting. `lidra build` and `lidra speed` build it once more so that it runs fast, about 3 times as fast for Go in a trial. That makes the first `lidra build` of a program with Go slower, by half a minute for a small program on the machine these pages were written on. The result is kept for later builds.

## Choosing

Leave the choice to Lidra unless you have measured a problem.

| You need | Write |
| --- | --- |
| The safe default | Nothing |
| A Rust or Go library that reaches the network | `access Network` under the import. It then runs in a helper |
| Several calls into one library at the same time | `together` under the import |
| The last bit of speed from a C, Rust or Go library, and you accept that a fault ends the program | `unsafe "the reason"` under the import |

## See also

- [Access, crashes and unsafe](access-and-safety.md)
- [Using libraries from other languages](overview.md)
- [Functions given to Go, Rust and C libraries](glue.md)
- [WebAssembly](../platforms/webassembly.md)
- [How code becomes a program](../platforms/compilation.md)
- [What a package can do](../packages/security.md)
