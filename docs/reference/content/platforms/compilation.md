---
title: How code becomes a program
summary: The path from a .lid file to a running program, through reading, checking, steps, the LLVM inside the tool, the runtime and the linker, and how a debugger shows Lidra.
---

You do not need this page to write Lidra. It is for readers who want to know what the `lidra` tool does between a file and a running program, why a build takes the time it takes, what the tool holds, and what a debugger can show.

The short version: the tool reads the file, checks it, turns it into steps, and has LLVM turn the steps into machine code. LLVM, a linker and Lidra's runtime are inside the tool, so a program that is only Lidra is built with nothing else installed.

## The pipeline

```text
  .lid files --read--> tree --check--> checked program --lower--> steps
                                                                    |
                                                         LLVM, inside lidra
                                                                    |
  runtime, built before lidra is released -----------> linker, inside lidra
                                                                    |
                                                          program, or .wasm
```

| Stage | Takes | Gives | Stops for |
| --- | --- | --- | --- |
| Read | The file, and every file it imports | A tree of declarations for each file | Text that is not Lidra. `lidra check` also puts the file in Lidra's layout here |
| Check | The trees | A checked program: every name resolved, every expression typed | Unknown names, wrong types, access that `main` was not handed, intent that does not hold together, something a listed place cannot show |
| Tests | The checked program | Outcomes of the tests a change could affect | A failing test. `lidra test` also stops for a rule with no test |
| Lower | The checked program | Steps | Nothing: a checked program always lowers |
| LLVM | The steps, and the runtime | Machine code | Nothing that is your file's fault |
| Link | Machine code, and what libraries add | A program beside your file | A missing tool, for programs that import C, Rust or Go libraries |

Every command walks the same path and stops at a different point. `lidra check` and `lidra test` stop after the tests. `lidra run` goes on to build the program in a temporary folder and starts it. `lidra build` writes it beside your file.

## Reading

The reader turns each file into a tree: the `module` or `app` line with its goal, rules and choices, the imports, and the declarations. It reads the file named on the command line, the standard library, and every file and package that an import reaches. The grammar it accepts is the one in the [language reference](../reference/grammar.md).

Lidra has one layout, and the reader knows it. `lidra check` rewrites a file into that layout before anything else, and says how many lines changed.

## Checking

Checking is where almost every message comes from. The checker settles:

| Checked | Meaning |
| --- | --- |
| Names | Every name refers to one declaration that is in scope |
| Types | Every expression has a type, and every call fits its function. Types are inferred inside a function and written at its edges |
| Errors | Every error that can leave a function is in its `fails` list, and every `try` has somewhere to go |
| Access | Code reaches files, the network, the clock and the screen only through values that `main` was handed |
| Intent | Every `keeps` names a rule or choice of the file or of a module above it, and every test of a rule names one that exists |
| Places | An app that lists a place uses nothing that the place cannot show |
| Outputs | What the program could be built as, for the last line of `lidra check` |

The result is a checked program: the trees, with every name and type resolved. Nothing after this stage can fail because of what you wrote.

Some values are worked out while building, such as a `const` at the top of a file. The tool builds a small program for them, runs it beside itself and reads what it prints. A mistake in a constant therefore cannot end the tool.

## Tests before programs

After checking, the tool builds one program that holds the tests, and runs it on every processor. `lidra check` and `lidra run` run the tests that a change could affect, and the others are reported as unchanged. What passed is remembered in a folder named `.lidra` beside your file, by a fingerprint of the code each test reaches.

Only then is the program itself built. A program with a failing test does not run and is not built.

:::why
The reason for the code is part of the code in Lidra, and a rule is only as good as the test that proves it. Running the tests on the way to every run makes "it runs" mean "its rules still hold".
:::

## Steps

Lowering turns the checked program into steps: a small, flat form in which each step does one thing by name. Add, call, make a record, read a field, test a condition.

- Values go by number, functions and types by name.
- How a type is laid out in memory is one table.
- How a value is dropped, hashed, shown or read from JSON is steps too, made for each type that needs it.
- Where memory is let go is worked out on the steps, and becomes steps: a text or a list is released after its last use.
- Every step keeps the place in the Lidra file that it came from, for bug reports and for the debugger.

The steps hold no C and no LLVM. The same steps become machine code for your computer, WebAssembly for a page or a `.wasm` file, and machine code for an Android phone. That is why nothing changes in the language between those outputs.

## LLVM, inside the tool

LLVM is the library that turns programs into machine code, the one Clang uses. The `lidra` tool holds LLVM itself, with its linker, for x86, ARM and WebAssembly.

The tool writes the steps in LLVM's text form and hands that to the LLVM inside. The environment variable `LIDRA_KEEP` names a file to keep that text in, if you want to read it:

```console
$ LIDRA_KEEP=shop.ll lidra build shop.lid
Built shop
```

For the function `total` of the example, the text begins:

```text
define internal %decimal @lidra.f_Shop_total(ptr %in0) nounwind {
start:
  %x1 = alloca ptr
  %x2 = alloca %decimal
  ...
```

- **LLVM runs in a process of its own**, so the tool lives if LLVM ends badly.
- **For tests and for `lidra debug`, the build is made quick**, not the program. A big program is split into pieces that become machine code side by side.
- **For `lidra run` and `lidra build`, the program is made quick.** LLVM then sees the whole program at once.

:::why
LLVM is inside the tool, and not installed beside it, because every system has another version of it, or none. Nobody installs a compiler to write Lidra. The price is size: the tool is about 115 MB on Linux, or 39 MB as a download, of which LLVM is about 60 MB.
:::

## The runtime

The runtime is the C code behind texts, lists, maps, files, tasks and screens: about 16,000 lines. It is built once for each system, before the tool is released, and the tool carries it as machine code. There is a build of it for programs, one for tests, and others for WebAssembly and for pages.

- **What the runtime does for every type is written once.** A list's `add` is one function, told how to keep, drop, compare and hash the item type.
- **Small parts that run often are kept as LLVM code too**, and are built into your program where they are used. There LLVM sees the type and removes the questions. In a trial, one list and map for all types ran as fast as one made for each type.
- **Only simple values pass between a program and its runtime**: whole numbers, floats, `Bool` and addresses. Bigger things, a `Decimal` included, go by address. So no system's rules for passing records matter.

## Linking

The linker, also inside the tool, joins your program's machine code with the runtime.

| System | What the program is linked with |
| --- | --- |
| Linux | A list of the names in the system's C library, such as `write`. Linking needs only the names, and the library itself must be the one of the machine that runs the program |
| Windows | The small libraries of MinGW, inside the tool |
| WebAssembly | The C library of WASI, inside the tool |

No SDK has to be installed. On Linux the result uses the system's C library and nothing else:

```console
$ ldd shop
	linux-vdso.so.1 (0x00007febf27ee000)
	libm.so.6 => /lib/x86_64-linux-gnu/libm.so.6 (0x00007febf26e2000)
	libc.so.6 => /lib/x86_64-linux-gnu/libc.so.6 (0x00007febf2400000)
	/lib64/ld-linux-x86-64.so.2 (0x00007febf27f0000)
```

### What still needs Clang

| Program | Needs |
| --- | --- |
| Only Lidra, or with JavaScript, Python or Java libraries, in every place on a computer | Nothing |
| With C, Rust or Go libraries | Clang, and that language's own compiler |
| `lidra export`, for other languages | Clang |
| `lidra test --race`, with those libraries watched | Clang |

`lidra check` says so when a program imports such a library, and when Clang is missing the tool gives the line that installs it. A tool that you build yourself from source with a plain `cargo build` holds no LLVM, and has an installed Clang do LLVM's work for every program.

## Where the files go

| File | Where | Kept |
| --- | --- | --- |
| The built program of `lidra build` | Beside your file | Yes |
| Everything on the way, and the program of `lidra run` | A folder of its own in the system's temporary folder. On Linux only you can read it | Removed when the command ends |
| What tests passed, and saved timings | `.lidra`, beside your file | Yes. It is safe to delete |
| Fetched packages, typings and tools | Lidra's cache folder, which `LIDRA_CACHE` can move | Yes |

On Linux and macOS the temporary folder of `lidra run` is removed as soon as the program has started, so nothing is left behind when you stop the program with Ctrl-C.

## Finding a mistake

`lidra debug shop.lid` builds the program as for tests and runs it in a debugger: GDB or LLDB, whichever is installed. The debugger stops at lines of Lidra, and writes values as Lidra writes them.

```console
$ lidra debug shop.lid
(gdb) break shop.lid:13
(gdb) run
...
Thread 2 "program" hit Breakpoint 1, total (
    items=[Item(name: "Tea", price: 2.5), Item(name: "Milk", price: 1.2)])
    at shop.lid:13
13	  for item in items { sum += item.price }
(gdb) backtrace
#0  total (
    items=[Item(name: "Tea", price: 2.5), Item(name: "Milk", price: 1.2)])
    at shop.lid:13
#1  0x0000555555555822 in main (terminal=0x5555555633f0 <lidra.real_terminal>)
    at shop.lid:23
...
(gdb) continue
Continuing.
Total: 3.7
```

- **Every kind of value is shown**: numbers, texts, records, lists, maps, sets and options. A small file inside the tool tells either debugger how Lidra writes them.
- **A value can be gone.** A text or a list is let go after its last use, and the debugger then says that there is no value.
- **`LIDRA_DEBUGGER=lldb`** picks a debugger when both are installed. Linux looks for GDB first, other systems for LLDB.
- **Words after the file's name** go to the program, as with `lidra run`.
- **For an editor's debugger**, build with `lidra build shop.lid --debug`. It keeps the lines and names, and shows the parts of a record by name.
- **`lidra run` and `lidra test` keep lines and names as well**, so a debugger that starts them can stop them. `lidra build` leaves them out, to keep the file small.

When no debugger is installed, the tool says which to install: `sudo apt install gdb` on Linux, and on Windows the LLVM-MinGW package, which has LLDB.

It was tried on Linux with both debuggers and on Windows with LLDB. The command is on [lidra debug](../tool/debug.md).

## What it costs in time

Figures from one Linux machine, for the `calculator_screen` example, measured for Lidra's design. Treat them as proportions, not promises.

| | Time |
| --- | --- |
| Checking and testing after a change | About 0.3 s |
| Building it for tests | 0.09 s, and 0.01 s to link |
| Building it to keep | 0.7 to 2.2 s |

Two things take longer. The first build with a library of C, Rust or Go compiles that library, and the result is kept. The first use of a JavaScript library in a `.wasm` file compiles it, in 5 to 50 seconds, and is remembered too.

## Calls that cost no depth

A function whose last step calls itself is turned into a loop. When `recursive` functions call each other in a circle, a call that is the last step also adds nothing to the depth: the function returns what the next one takes, and its caller calls the next. [Calls that go deep](../reference/evaluation.md#calls-that-go-deep) has the limits.

## Not built

:::planned
Not in Lidra 0.2.0: linking with the LLVM inside the tool on macOS, where the tool asks for Clang, ARM Linux, building for another system than your own, and sealing Rust and Go libraries without Clang.
:::

## See also

- [lidra build](../tool/build.md), [lidra run](../tool/run.md) and [lidra debug](../tool/debug.md).
- [Messages from the checker](../tool/messages.md).
- [Environment variables and files](../tool/environment.md).
- [WebAssembly](webassembly.md): the same steps, another output.
- [Memory](../guide/memory.md): when a value is let go.
- [Evaluation, errors and bugs](../reference/evaluation.md).
