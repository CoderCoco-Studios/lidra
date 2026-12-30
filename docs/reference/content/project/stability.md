---
title: What works today
summary: What Lidra 0.2.0 does on Linux and Windows, what it does not do yet, the two approved changes on the way, and what to expect before 1.0.
---

Lidra 0.2.0 runs on Linux and on Windows 11, on ordinary 64-bit PCs (x64). The same program gives the same answers on both. This page lists, area by area, what works in that version, what does not, and what the tool does when you ask for something that is not there.

Everything in the rest of this documentation works in 0.2.0 unless a box marked "planned" says otherwise. This page gathers those marks in one place.

## What to expect before 1.0

Lidra is young. The repository's own words for the first version are: "It works, and it will still change in ways that break programs."

| Subject | What the project says |
|---|---|
| Breaking changes | They happen. Before version 1.0, a change that breaks programs raises the middle number of the version, as a new feature does. A release that only repairs raises the last number |
| How you learn of one | The text of a release says first which programs break and what to do. See [Release notes](releases.md) |
| Repairs | Only the newest version gets repairs. `lidra upgrade` takes it |
| What checks a program after an upgrade | `lidra test`. A program's rules and tests are in its files, so a change in the language that breaks one shows there |
| Systems that are promised | Linux and Windows, on x64 |

There is no promise yet that a program written for one 0.x version checks unchanged with the next. The project file is an example: its name and first line change in the next version, with no period in which both are read. See [The project file is renamed](#the-project-file-is-renamed) below.

## Systems

| System | State in 0.2.0 |
|---|---|
| Linux, x64 | Works. All tests run there on every change |
| Windows 11, x64 | Works. A quick set of tests runs there once a day when something changed, and all tests before a release |
| macOS on Apple silicon | Not promised. There is no released tool for it: you build it from source. It runs no tests unless a person starts them, and the tool says once: `Lidra is not tested on macOS yet. It goes on, and may fail in ways of its own.` |
| A Mac with an Intel chip, Linux or Windows on ARM | Not supported. A tool built there gives the same warning with the system's name |

A released tool holds LLVM, its linker and the runtime that every program needs, so writing and building plain Lidra needs nothing else installed, on Linux and on Windows. More is needed only by programs that use other languages or open windows. See [Linux, Windows and macOS](../platforms/systems.md) and [Install Lidra](../start/install.md).

## The language and its library

| Area | State |
|---|---|
| Intent (goals, rules, choices, `keeps`), types, functions, errors, patterns, loops | Works |
| Apps, state and actions | Works |
| Tasks: `together`, `map_together`, `Queue`, `Locked` | Works. In a `.wasm` file for the command line, tasks run one after another, so a program with a `Queue` is refused there |
| Pools and references, `shared`, `with` | Works |
| The standard library: text, numbers, lists, maps, sets, time and dates, JSON, files, bytes, network, terminal, programs, chance | Works on Linux and Windows |
| A `const` outside a function that reaches a library of another language | Not refused yet, though the design says it will be (`LANG-056`) |

What a program can use where it runs is said on the last line of `lidra check`, for example `native: yes. page: no, it has no Screen. wasm: yes.`

## Where a program runs

| Place or output | Linux | Windows | Notes |
|---|---|---|---|
| A native program for the command line | Works | Works | An ordinary executable file |
| A screen in the browser (`page`) | Works | Works | |
| A screen in a terminal (`terminal`) | Works | Works | |
| A screen in its own window, drawn by the system's web view (`window`) | Works, needs `libwebkitgtk-6.0-4` | Works, needs WebView2, which comes with Edge | On macOS the app opens in the browser instead |
| A screen drawn with the system's own controls (`native window`) | Works, with GTK 4 | Works, with WinUI 3 | Not built for macOS: the program says so and ends |
| An Android app (`lidra build --android`) | Works | Works | Needs Android's build tools and Java |
| An iPhone app | Not built | Not built | `lidra build` has no option for it |
| A web page folder (`lidra build --page`) | Works | Works | |
| One `.wasm` file for the command line (`lidra build --wasm`) | Works | Works | It cannot reach the network, start programs or serve agents |
| A program for another system than the one you build on | Not built | Not built | Each system builds its own |
| Signing (`lidra build --sign`) | Not needed | Built | Tried only with stand-ins for the signing tools, not with a real certificate. On Linux the option is refused |

On a phone, these do not work in 0.2.0: libraries of other languages that are machine code, holding a network line open (`net.connect`), starting other programs, answering requests (`net.serve`) and serving agents. `lidra check` names what is in the way.

:::planned
iPhone apps are designed: `lidra build file.lid --iphone` will write a project that a Mac builds, from the same code as the Android app. In 0.2.0 the option does not exist. A window on macOS, and the system's own controls there, are designed as well.
:::

## Libraries from other languages

| | Linux | Windows |
|---|---|---|
| Calling JavaScript, Python, Java and Kotlin, Rust, Go and C libraries | Works | Works, except a C library taken `from system`, because Windows has no shared place for those |
| Sealing a C, Rust or Go library so that a crash ends the call and not the program | Works | Works, with more tools installed |
| Watching a library for data races with `lidra test --race` | Works, except for Go libraries | Not built: the tool says `Lidra cannot do that on Windows yet` |
| Calling Lidra from other languages (`lidra export` to C, JavaScript, Python, Java, Rust and Go) | Works | Not built: `lidra export does not work on Windows yet. It does on Linux.` |

Not built on any system:

| What | Instead |
|---|---|
| Go channels, and values of Go's generic types | A small `.go` file beside the program that does that part |
| Kotlin functions that suspend | None yet |
| A Lidra program filling an interface of Go or a trait of Rust | A small file in that language |
| Watching a Go library for data races | Go libraries are not watched |
| Another language calling the actions of an `app`, and an exported function that gives back a function | Export plain functions |
| Exporting a native package for a system other than your own | Export on that system |
| Python and Java libraries in a page or a `.wasm` file | `lidra check` names the import that is in the way |

## Packages

| Area | State |
|---|---|
| One project file and one lock for packages of every language | Works |
| Packages written in Lidra: `lidra add lidra`, `find`, `update`, `publish` | Works. Packages are pulled from GitHub only |
| An index or a store of packages | Not built. The design leaves the door open, so that nobody has to change code or commands later |

## Testing and the tool

| Area | State |
|---|---|
| Tests beside the code, tests files, mocks, recordings, saved results, made-up values, timing | Works |
| Coverage and broken lines (`lidra cover`) | Works |
| Race tests: many orders of a test's tasks | Works on both systems |
| `lidra test --wasm` | Works. A tool that you built from source needs the WebAssembly tools installed for it |
| `lidra debug` | Works with GDB or LLDB installed |
| `lidra upgrade`, the install lines | Linux and Windows |

## For AI agents

| Area | State |
|---|---|
| `lidra guide` and the agent kit | Works |
| `lidra mcp` | Works on Linux and Windows |
| A program's own tools (`Agents`, `Tool`, `test asking`) | Works for native programs. Not in a page, a `.wasm` file or on a phone |
| An agent and a person in one running app, tools offered to other machines, and using other programs' MCP tools from Lidra | Not built |

## Two approved changes on the way

Two changes are approved by the owner and are not in 0.2.0. This documentation describes them as the behavior and marks the difference where it matters.

### Where an app opens

In 0.2.0, an app that names no place on its `app` line always opens in the browser.

The approved rule: such an app opens in its own window, drawn by the system's web view, if the machine has a desktop and a web view, and otherwise in the browser. The browser is also used on macOS, and for apps with a view drawn by JavaScript or a library that calls the browser. With no desktop, the program prints the page's address and opens nothing. It never picks the terminal or the system's own controls by itself. `lidra run --on`, the environment variable `LIDRA_ON`, and the first place on the app's `on` line still come first.

See [Where a program runs](../platforms/overview.md).

### The project file is renamed

In 0.2.0, the file that lists a program's packages and settings is `packages.lid`, and its first line is `packages for Name`.

In 0.2.0 its `builds` line takes `page`, `wasm`, `linux`, `mac` and `windows`, and only makes `lidra check` refuse what cannot run there.

The approved change: the file is `project.lid`, and its first line is `project Name`. Its `builds` line also takes `native` and `android`, and says what `lidra build` makes, such as `builds native, page, android`. The old name is not read any more and is not renamed for you. The lock stays `packages.lock`.

See [The project file](../packages/project-file.md).

## Not part of Lidra

Some things were considered and left out on purpose. They are not waiting to be built.

| What | Why |
|---|---|
| 3D scenes for the graphics card | A project of its own, to be built with Lidra |
| A camera in the language | A package brings it, as a view |
| A JavaScript engine inside `.wasm` files | JavaScript libraries are compiled to WebAssembly instead |
| A model trained on Lidra | The tool teaches any model. See [The agent kit](../agents/kit.md) |

## See also

- [Release notes](releases.md)
- [Linux, Windows and macOS](../platforms/systems.md)
- [Where a program runs](../platforms/overview.md)
- [The project file](../packages/project-file.md)
- [Using libraries from other languages](../interop/overview.md)
- [Contributing and the design tree](contributing.md)
