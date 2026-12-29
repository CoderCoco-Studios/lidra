---
prefix: LIB
---
# Libraries from other languages: where they run

Status: approved by the owner. That a plain import is safe, that `unsafe` is a
choice for each import, and that a library is compiled in where it can be, are the owner's decisions.

## Context and Design Philosophy

A memory fault or an abort ends the whole process it happens in, and no language can reliably
catch it there. A plain import is safe from that; giving it up takes extra words. Within that,
the fastest safe way is used. What an import says is in the
[imports](../imports/imports-design.md) design. Figures come from
[trials](../../trials/libraries/README.md) on one Linux machine.

## Three places

| Place | For | A call costs | A crash |
|---|---|---|---|
| **Sealed**, inside the program | C, Rust and Go that compile to WebAssembly | 0.05 to 5 µs | Gives an error |
| **A helper**, beside the program | JavaScript, Python and Java, each in its own runtime. Native libraries that cannot be sealed | 30 to 60 µs | Gives an error |
| **Direct**, inside the program | A native library whose import says `unsafe` | Below 1 µs | Ends the program |

Lidra takes the first that fits, `lidra check` says which and why, and the lock keeps it:

```
slug      rust    sealed
slugify   js      Node
sqlite3   c       sealed
openssl   c       helper: it is the system's own, so there is no source to seal
```

A library that the lock has as sealed and that no longer can be, after an update, stops the build. Taking
the word `sealed` out of its line in `packages.lock` accepts a helper, so it never moves quietly.

## Sealed

Lidra has the library compiled to WebAssembly by its own language's compiler, turns that into C
with `wasm2c`, and builds the C into the program. No WebAssembly engine is needed.

- **It has memory of its own** and cannot reach the program's. A write outside it, a panic and an
  abort are caught and give the wrapped error. Firefox guards some of its C libraries this way.
- **It reaches only what `access` lists.** It asks Lidra for each file, so here an `access` line is held
  to, not only trusted. The time and chance numbers it always gets, and what it prints goes to the errors.
- **It costs some speed.** zlib took 62 ms for 10 MB against 36 ms, and SQLite 1.6 seconds against 1.0 for
  a million rows. An `unsafe` import avoids that.
- **It can be stopped.** Each loop looks now and then whether the call is to end, such as at a time limit.
- **It is built once** for each version: seconds for C and Rust, about 15 seconds for Go, whose own
  runtime comes along and adds about 6 MB. `lidra build` takes a minute more once, so that a library
  this big also runs fast, about 3 times as fast as before.
- **The program can still become WebAssembly** itself, since every sealed library already is.

Sealing needs WABT and WebAssembly's C library. Without them the library runs in a helper, and `lidra check` says how to install them.

A library cannot be sealed when it does several calls at once or needs threads, sockets, a graphics card, assembler
without a plain form, more than 4 GB, or source that is not there. It then runs in a helper.

## Helpers

A native library's helper is a small program that Lidra makes for it, started at the first
call in about 1 ms. A `.so` file is loaded there, and not into the program, because a fault in
it would end the program.

**Every runtime follows one rule**: Node, Python, the JVM, and any added later. It is started only by a
program that can reach a call to it, early, in the background, and after its version is checked.

Node and Python take 25 to 35 ms to start, and the JVM up to 70 ms, so a program that can
reach a call to them starts them in the background as `main` begins, and has them load the imported libraries. A first call then
took 0.6 ms. `main` never waits for them, and a program that ends without a call just stops them.
Node uses about 37 MB from then on and the JVM about 64 MB, also if nothing is called.

Lidra works out while building what a program can reach, and the program checks the versions before `main` begins ([packages](../packages/packages-design.md)).

## Linux, macOS and Windows

An import never names a file such as `libssl.so`. It names the library, and Lidra finds the file by the system's rules:

| | Linux | macOS | Windows |
|---|---|---|---|
| A native library | `.so` | `.dylib` | `.dll`, and the `.lib` beside it for building |
| Found by | `pkg-config`, then the system's folders | The same, and Homebrew's folder | `pkg-config` or vcpkg where installed, then the folder of the program |
| Messages to a helper | Pipes | Pipes | Pipes made the Windows way, since a program there inherits no numbered ones |
| A crash is seen as | A signal | A signal | An exit code such as `0xC0000005` |

- **Sealed libraries are the same on all three.** They hold no file of the system's, which is one more reason to prefer them.
- **C's `long` has 32 bits on Windows and in a sealed library, and 64 elsewhere.** A shape says `Int` for it, and a number that does
  not fit where the library runs makes the call fail.
- **A DLL is loaded by its full path**, never from the folder the program happens to be started in, where
  somebody could have put another.
- `lidra build` puts the DLLs that did not come with Windows beside the program, as is usual there.

## Direct

```
import resize from c "stb_image_resize2" for Photos
  unsafe "Runs for every frame, and sealed is too slow."
```

`unsafe` needs a reason, and `lidra intent` lists every one, so the owner sees what could end
the program. JavaScript and Python cannot be `unsafe`: Node's interface for running inside another
program may break in any major release, and Python's needs one exact version of it.

Calls look the same in all three places, and all can fail, so moving a library changes no other line.

## After a crash

- The next call gets a fresh library: new sealed memory, or a new helper.
- Lidra never repeats the crashed call. It may have done half its work, such as sending a message.
- Everything the library remembered is gone. Using a handle from before the crash gives the
  wrapped error named `LibraryRestarted`, and the program opens it again as it would a lost connection.

All JavaScript libraries share one Node, all Python ones one Python, and all Java ones one JVM,
so a crash there loses what all of that language's libraries remembered.

## Limits

- This guards against accidents. A malicious library in a helper can do what the program can.
- Some functions work in neither, such as one that shares memory or a window with the program. The checker
  rejects a plain import that uses one, names the function and says why.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Default | Sealed, then a helper | A helper for all | A sealed call is 10 to 1,000 times quicker and as safe |
| | | A `.so` linked in | A fault in it ends the program |
| WebAssembly in a native program | Turned into C | An engine such as Wasmtime | It adds an engine to every program; Lidra has Clang already |
| JavaScript | Node | An engine sealed into the program | Tried: no Node needed, but heavy work is far slower and Node's own modules are missing. It is for a program that itself runs as WebAssembly |
| Word for the direct kind | `unsafe` with a reason | `direct` | It names the speed and hides the risk |
| Starting Node | In the background, as `main` begins | At the first call | The owner's decision. The first call is 40 times quicker |
| Naming a native library | By its name; Lidra finds the file | The file, one line for each system | One program then builds on all three |
| After a crash | A fresh library, call not repeated | Repeat the call | It may already have sent or saved something |

## Open Questions & Future Decisions

### Deferred
1. A time limit for an `unsafe` library that never answers. One in a helper is stopped by
   replacing the helper, but one inside the program cannot be stopped.
2. Sealed libraries with threads.
