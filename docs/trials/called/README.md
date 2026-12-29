# Trials: a Lidra library called from other languages

Used by the [called](../../intent/called/called-design.md) design. One Linux machine with four processors, Clang 18, Node 22, Python 3.13, Java 21,
Rust 1.100, 2026-12-26. Written by hand, to learn, not to keep.

`prices.lid` is the library. `prices.c` is not here: it is the C that `lidra run app.lid` writes, without its `main` and `whole_program`, and with a
bug's words kept in `caught` while `acting`. `lib.c` puts one function around it that takes a block of bytes and gives one back.

| File | Shows |
|---|---|
| `lib.c` | The call itself: catching a bug, a thread with room for deep calls, functions of the caller |
| `own.h` | The memory of a call on a list, so that all of it can be given back |
| `try.c`, `try.py`, `try.mjs` with `addon.c`, `Try.java` with `jni.c`, `try.rs`, `try.go` | The same calls from each language |
| `leak.py` | What stays behind after 100,000 calls |

## In all six languages

A result, an error, a bug, a function of the caller that throws, and 10,001 calls inside each other each ended as they should, and the next call worked.
Python, JavaScript and Java got back the very exception that their function threw. Rust and Go got the panic. Java ran with threads of 512 KB.
In C, four threads made 20,000 deep calls each at the same time, and in Go fifty goroutines 200 each.
In Python, a given function called the library again, six calls inside each other.

## Time

| `total` with an order of three lines | µs |
|---|---|
| C | 0.8 |
| Rust | 1.3 |
| Java, once warm | 1.3 |
| Go | 1.6 |
| Python, `ctypes` | 6.6 |
| Node, add-on | 6 to 7 |
| Node, WebAssembly | 10 to 12 |

| Other | µs |
|---|---|
| `twice(n)`, numbers handed over directly | 0.008 |
| A bug caught | 0.3 |
| `deep(9)` on the caller's own thread | 0.08 |
| On a thread with a 512 MB stack, kept for this | 24 |
| On such a stack in the same thread, with `swapcontext` | 0.7 |
| Three questions to a function of the caller, same thread | 0.8 |
| Handed back from the thread with room | 96 |

The wrappers for Python and JavaScript put their bytes together in the plainest way, so a careful one will be quicker.

## Size and memory

- The library for Linux has 39 KB and the WebAssembly file 67 KB, 25 KB compressed.
- 100,000 calls cut short by an exception left 68 MB behind. With `own.h` they left nothing that could be told from noise, and a call took 0.88 µs in place of 0.77.

## Not tried

macOS and Windows, a browser, functions that wait, and tasks inside a call.
