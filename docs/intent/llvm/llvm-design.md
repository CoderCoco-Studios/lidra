---
prefix: LLVM
---
# Straight to LLVM

Status: approved by the owner.

## Context and Design Philosophy

LLVM is a library that turns programs into machine code, which Clang uses too. The `lidra` tool holds LLVM
itself, so that nobody installs Clang to write Lidra, builds are quick and a debugger shows Lidra.

Figures come from [trials](../../trials/llvm/README.md) on Linux.

## From a file to a program

```mermaid
flowchart LR
  F["Lidra files"] -->|read| T["Tree (AST)"]
  T -->|check| P["Checked program"]
  P -->|lower| S["Steps"]
  S --> L["LLVM, inside lidra"]
  R["Runtime, built before lidra is released"] --> K
  L --> K["Linker, inside lidra"]
  K --> N["Program or .wasm"]
```

## What the tool holds

- **LLVM and its linker**, for x86, ARM and WebAssembly, about 60 MB.
- **The runtime**: the 16,000 lines of C behind texts, files, tasks and screens. Clang builds it once for each system.
- **What programs are linked with.** On Linux that is a list of the names in the system's own library, such as `write`, since linking needs only the names.
  For Windows and WebAssembly it is the small libraries of MinGW and WASI. No SDK has to be installed.

On Linux the whole tool is 115 MB, or 39 MB as a download.

LLVM runs in a process of its own, so the tool lives if LLVM ends badly. For tests it turns pieces of a big program into machine code side by side.

A release is built twice, on each system:

1. `LIDRA_LLVM=<LLVM's release> cargo build` gives a tool with LLVM inside, which still needs Clang.
2. That tool builds every runtime into a folder: `lidra llvm-inside hold <folder>`. Clang reads the C, and the LLVM inside writes the machine
   code, since what passes between a program and its runtime can differ from one LLVM to the next.
3. `LIDRA_HOLDS=<folder>` with the same build gives the tool that holds them.

Without these the tool builds quickly, and has the installed Clang do LLVM's work.

## The runtime, built once

What the runtime does for every type, as a list's `add` is, is written once. It is told how to keep, drop, compare and hash the type.

Small parts that run often, such as adding numbers or an item, are kept as LLVM code too, and built into the program where they are used. There
LLVM sees the type and drops the questions: one list and map for all types ran as fast as one for each.

Between a program and its runtime only whole numbers, floats, `Bool` and addresses are passed. Bigger things, a `Decimal` included, go by
address. So no system's rules for passing records matter. LLVM knows the runtime's functions from the runtime itself, and refuses a call that does not fit.

What of Lidra's own library is written in Lidra, and is the same for every program, is built with it. What each program fills in is not.

Each system has a build of it for programs, one for tests, and others for WebAssembly and pages. C, Rust and Go libraries change what the runtime knows, so each set of them gets a build when a program first imports it.

## What gets quicker

| | Through C, before | Through LLVM |
|---|---|---|
| Building `calculator_screen` for tests, quickly | 0.65 s | 0.09 s, and 0.01 s to link |
| Building it to keep | 9.6 s | 0.7 to 1.9 s |
| Running lists and whole numbers | 0.17 s | 0.17 s |
| Running texts and maps | 0.27 s | 0.27 s |
| Running `Decimal` sums | 0.24 s | 0.16 s |

What is kept as LLVM code is chosen so that no program of the speed trial runs
more than a tenth slower than through C.

## Finding a mistake

`lidra debug shop.lid` runs a program in GDB or LLDB, whichever is installed. It stops at lines of Lidra, and writes values as Lidra does:

```
#0  total (items=[Item(name: "Tea", price: 2.5)]) at shop.lid:4
#1  main () at shop.lid:9
```

A small file inside the tool, `views.py`, tells either debugger how Lidra writes them. An
editor's debugger works too, after `lidra build --debug`, and shows a record's parts.

`lidra run` and `lidra test` keep lines and names as well. `lidra build` leaves them out, to keep the file small. A text or list is let go after its
last use, and the debugger then says so. LLVM moves the values of a program made fast, so `lidra debug` builds as for tests.

## Calls that cost no depth

A function whose last step calls itself is a loop. When `recursive` functions call each other in a circle, a call that is the last step also adds nothing to the [depth](../memory/memory-design.md). The function leaves what the next one takes and returns, and whoever called it calls the next.

## What still needs Clang

| Program | Needs |
|---|---|
| Only Lidra, or with JavaScript, Python or Java libraries | Nothing |
| Apps in a window on Windows | `windres`, which comes with Clang, the first time |
| With C, Rust or Go libraries | Clang, as now, and that language's own compiler |
| `lidra export`, for other languages | Clang |
| `lidra test --race`, with those libraries watched | Clang |

`lidra check` says so when a program imports such a library.

## The code

`compiler/steps` turns a checked program into steps, with no C and no LLVM in them. `compiler/output` turns those into a program:

- `emit` finds what a program needs, by name, and puts it together.
- `runtime` holds that C, and tells it how the program's types look.
- `llvm` writes the steps in LLVM's form, joins them with the runtime, and has the LLVM inside or an installed Clang build the whole.

For `steps`:

- **A step says what it does**, by name: add, call, make a record, read a field, test. Values go by number, functions and types by name.
- **How a type is laid out** is one table. How it is dropped, hashed, shown or read from JSON is steps too.
- **Where memory is let go** is worked out on the steps, and becomes steps too.
- **A step has a place** in the Lidra file.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where LLVM is | Inside `lidra` | Installed beside it | Every system has another version, or none. It makes the tool eight times larger |
| How Lidra tells LLVM | LLVM's text form, read by the LLVM inside | Calls that build it piece by piece | It can be read and tested, and needs almost no code outside Rust. LLVM does not promise that the text stays the same between versions [R1], so each Lidra is tied to one |
| Which version | The newest when building starts, 23.1 today | | |
| The runtime | C, built once | All in Lidra | It works |
| | | C, built with each program | It is most of the wait, and needs Clang |
| Types in the runtime | One list, told about its type | One made for each type | As quick, and one place to look for a mistake |
| C as an output | None | Beside LLVM | Every change would be made twice |
| Calls in a circle | Return, and let the caller go on | LLVM's own tail calls | For WebAssembly LLVM 18 takes them only between functions that take the same |
| The C library on Linux | Its names and their versions, in a list | The library itself, inside the tool | glibc must be the one of the machine that runs the program. Zig ships such lists too [R2] |
| Clang for C libraries | Installed by those who import them | Inside too | It would make the tool larger |
| Lists in a debugger | Views for GDB and LLDB | Counts and places written into the program's debug notes | LLDB 18 showed nonsense for those, and GDB 15 ended |
| Consts worked out while building | A program run beside the tool, as now | Run inside the tool | A mistake in one must not end the tool |

## Open Questions & Future Decisions

### Not tried yet
1. Linking on macOS, where the list of names would be a `.tbd` file. Until then the tool asks for Clang there.
2. ARM Linux. Its start code is written and has not run.

### Deferred
1. Building for another system than one's own. The tool would hold all that it takes.
2. Sealed Rust and Go libraries without Clang, by turning their WebAssembly into LLVM's form.

## References

- R1: https://llvm.org/docs/DeveloperPolicy.html
- R2: https://git.jakstys.lt/motiejus/zig/raw/lib/libc/glibc/README.md
