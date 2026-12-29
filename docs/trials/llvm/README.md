# Trials: Lidra through LLVM

Used by the [llvm](../../intent/llvm/llvm-design.md) design. One four-core Linux machine, LLVM and Clang 18.1.3, 2026-12-26. The C that Lidra writes today
was turned into LLVM's form with Clang and then cut in two, to stand in for what Lidra would write itself. Made to learn, not to keep.

| File | Shows |
|---|---|
| `back.cpp` | The part of the tool that sits on LLVM: reads its form, makes machine code, links, and cuts a program from its runtime (`split`) |
| `one_list.py` | Puts one list and one map for every type in place of those for each type, in the C of `bench.lid` |
| `bench.lid` | Lists, maps and texts, and `Decimal` sums, timed |
| `start.s` | The first instructions of a Linux program, in place of the system's `crt1.o` |
| `lines.ll` | A function with the lines and names of a Lidra file |
| `tail.ll` | Two functions that call each other as their last step |

| Tried | Result |
|---|---|
| `back.cpp` with LLVM for x86, ARM and WebAssembly, and the linkers for Linux, macOS, Windows and WebAssembly | 55 MB, 20.6 MB with gzip. `lidra` is 10 MB today |
| `calculator_screen`: a program of 1 MB of C, through Clang | 0.65 s with `-O0` for its tests, 9.6 s with `-O1` to keep |
| The program's own part alone, without its tests: 166 functions of 1,332 | 0.09 s with `-O0`. 0.7 s with `-O1` and runtime functions of up to 40 instructions to build in, 1.9 s with up to 150 |
| The runtime alone | 7.4 s, which would be spent before a release |
| Reading LLVM's text form, 1.8 MB, in place of its binary form | 43 ms against 21 ms |
| Linked with `start.s` and a made-up `libc.so` that has 84 names and no code | 5 ms. The page of `calculator_screen` is served as before. The only other file was `libgcc.a`, for division of 128-bit numbers, which LLVM has its own form of |
| `tail.ll`, 100 million calls deep, without optimizing | Ends, native and in Node 22. LLVM's `tailcc` is refused for WebAssembly, where plain `musttail` works, tried only for functions that take the same things |
| `lines.ll` in GDB | Stops at `shop.lid:4`, and shows `n = 21` |

Seconds for `bench.lid`, the middle of three or four runs:

| | Lists | Texts and maps | `Decimal` |
|---|---|---|---|
| Today: all in one, `-O1` | 0.15 | 0.50 | 1.12 |
| One list and map for all types, built in where used | 0.13 | 0.49 | 1.12 |
| The same, called and never built in | 0.14 | 0.55 | 1.12 |
| Runtime apart, up to 40 instructions built in | 0.14 | 0.54 | 1.30 |
| Runtime apart, one list and map, up to 400 built in, `-O2` | 0.14 | 0.54 | 1.15 |
| All in one, `-O2` | 0.14 | 0.48 | 0.83 |

The same file with the LLVM output of Lidra itself, Clang 18.1.3, 2026-12-28, the middle of three runs:

| | Lists | Texts and maps | `Decimal` |
|---|---|---|---|
| Through C | 0.17 | 0.27 | 0.24 |
| Through LLVM | 0.17 | 0.27 | 0.16 |

`calculator_screen` with LLVM and the runtimes inside a release build of the tool, and no Clang on the machine:

| | Seconds |
|---|---|
| `lidra test`, nothing built before | 0.73, of which 0.34 is the tool's own work before LLVM |
| `lidra build` | 2.3 |

The whole of `calculator_screen` before and after, with release builds of the tool on one Linux machine, 2026-12-28, in seconds:

| | Through C, with Clang | LLVM inside |
|---|---|---|
| `lidra build` | 14.5 | 2.2 |
| `lidra test` after a change | 1.19 | 0.56 |
| The same without reading and checking | 0.93 | 0.36 |

Its tests once more, after a program that is built quickly was cut into pieces for each core and no longer wrote what its runtime holds, the
middle of nine runs:

| | Through C, with Clang | LLVM inside |
|---|---|---|
| `lidra test` after a change | 0.86 | 0.31 |
| The same without reading and checking | 0.66 | 0.15 |

The tool with LLVM and every runtime for Linux inside is 116 MB, or 39 MB with gzip. Without them it is 14 MB, or 5 MB.

The same way, `lidra` on Linux built `hello` for Windows, linked with MinGW's libraries, and it ran in Wine 9.

Not tried: macOS and ARM.
