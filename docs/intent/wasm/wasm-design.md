---
prefix: WASM
---
# Programs as WebAssembly

Status: approved.

## Context and Design Philosophy

Goal G5: one program, the same results everywhere. A native program has to be built for each system and installed. As WebAssembly, one file runs on all of
them, and a program with a screen can be a web page that opens from a link.

Nothing changes in the language. The same steps become WebAssembly instead of machine code. Figures come from
[trials](../../trials/wasm/README.md).

## Two things to build

```
lidra build calculator.lid --page     writes the folder calculator_page
lidra build word_count.lid --wasm     writes word_count.wasm
lidra run calculator.lid --on web     shows the built page on this machine
```

`run --on web` always uses the same address, so the page finds its files again, and leaves no folder behind.

| | `--page` | `--wasm` |
|---|---|---|
| For | A program with a `system.Screen` | A program for the command line |
| Runs in | Chrome 137, Firefox 153 or Safari 27, and later ones, phones included | Wasmtime, Node, and other hosts of WASI |
| Is | A folder of plain files for any web host. No server of its own | One file |
| Several tasks | Take turns. What waits, waits at the same time | One after another |

## What a program can use

| | `--page` | `--wasm` |
|---|---|---|
| Values, dates, errors, rules, limits | The same | The same |
| `system.Clock`, random numbers | Yes | Yes |
| `system.Terminal` | Prints to the browser's console | Yes, without terminal views |
| `system.Screen` | Yes, all of it | No |
| `system.Files` | A private folder that the browser keeps for this page | The folders that the host was told to give |
| `system.Network` | Yes, to sites that allow pages to ask them | No |
| `Queue`, jobs beside a screen | Yes | No |
| Serving, other programs, MCP | No | No |
| C, Rust and Go libraries | Sealed inside | Sealed inside |
| JavaScript libraries | Those that fit a browser ([webjs](../webjs/webjs-design.md)) | No |
| Python and Java libraries | No | No |

The checker finds what a program cannot have by following what `main` can reach, and names the line and what to do:

```
OK: 3 modules, 12 functions, 9 tests
native: yes. page: no, sharp needs Node's fs (blog.lid:3). wasm: no, it has a Screen
```

Only `build` and `run` refuse. A program that must stay able to run there says so in `project.lid`. Then `check` refuses too, and [`lidra build`](../packages/packages-design.md#what-lidra-build-makes) makes it with no flag:

```
project Blog
  builds page
```

## In the page

```mermaid
flowchart LR
  P["The page: draws, and hears the person"] <-->|messages| W["A worker: the program"]
  W --> F["Files kept by the browser"]
  W --> N["The network, through the browser"]
```

- **The program runs in a worker**, so the page stays quick while the program works out something long.
- **The page's own code is the one that a native program serves.** Its messages go to the worker instead of a socket.
- **A task is a call that the browser suspends** while it waits. Tasks go on one at a time, so work that never waits gains nothing from several.
- **An older browser** gets a page that says which versions it needs.
- **A bug** shows its words on the page, as from a native program.
- **Loading the page again starts the program anew**, since the program lives in the page. A native one goes on. What should last is saved, as always.
- **The browser follows redirects by itself.** Where `system.Network` is limited to some sites, a redirect is therefore an error, because it could lead to another.
- **The folder has a policy** that lets the page load only its own files, and ask only the sites that the program's `system.Network` allows.

## Libraries

A C, Rust or Go library is sealed inside as in a native program: with its own memory, so that a crash in it gives back an error. WebAssembly has no way
to notice a wrong address from outside, so each one is checked, which made one loop 2.8 times slower. A C library with `unsafe` is
built straight into the program. A Rust or Go one is sealed all the same, and `lidra check` says so: an error that ends its call then restarts it, and it cannot start threads.

Libraries that a native program runs with `together` take turns here. One that calls itself without end is stopped after
2,500 calls and gives an error. The first build with a Go library takes a minute or more; the result is kept for later ones.
A library that reaches the network or other programs, or that cannot be sealed, rules WebAssembly out.

## Tests

`lidra test --wasm` runs the tests natively as always, then builds the same tests as WebAssembly, runs them in Node, and reports each one that differs.
Tests with a mock screen need no browser. JavaScript libraries that fit a page run as they do there. A test that uses one that
does not, or a Python, Java or other library that runs beside a native program, is left out and counted; one that mocks the library is not. Tests with tasks, or that wait for a library, need Node 24
or later, which can suspend a call, and are left out with a line that says so where Node is older.

## What it needs

Nothing more than the tool, which holds the linker and WASI's C library ([Straight to LLVM](../llvm/llvm-design.md)). A program that imports a C, Rust or Go
library needs Clang, `wasm-ld` and wasi-libc, as sealing does, and `lidra check` gives the command for what is missing. Tests and the figures use
Node 22 or later.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| How it is made | The same steps, through LLVM | An output of its own | One set of rules for both |
| WASI | 0.1 | 0.3, as a component | Every host has it, and Clang's C library is built for it everywhere. 0.3 is new, and its C support is not finished. A 0.1 file can be wrapped as a component |
| Tasks in a page | Calls that the browser suspends | Threads with shared memory | Threads need headers that many web hosts cannot send |
| | | One after another | A screen with a job beside it could not be used |
| Where the program runs | A worker | The page itself | Long work would freeze the page |
| When the page comes | Now, with `--wasm` | With phones and native controls, phase 11 | The trial had the calculator in a browser with only small changes, and a link is the easiest way to show a program to anyone |
| Libraries inside | Turned into C, then built in | Loaded as files of their own beside it | Works in every host the same way. It is slower |

## Open Questions & Future Decisions

### Deferred
1. JavaScript libraries in a `.wasm` file for the command line, compiled along ([webjs](../webjs/webjs-design.md)).
2. The network and several tasks for `--wasm`, once C can be built for WASI 0.3.
3. A Lidra library that JavaScript calls: phase 8.
4. A page that works with no connection, and one that can be installed.
