---
prefix: EDITOR
---
# Debugging from an editor

Status: approved by the owner on 2026-12-31.

## Context and Design Philosophy

`lidra debug` starts GDB or LLDB in a terminal and has it write values [as Lidra does](../llvm/llvm-design.md#finding-a-mistake). An editor starts a debugger too, but
without Lidra's views, and on a program that somebody has built first.

Editors talk to debuggers through the Debug Adapter Protocol (DAP): messages in JSON over standard input and output [R1]. GDB and LLDB both speak it.

One rule: **Lidra stands between the editor and the debugger, and does only what neither can know.** It builds the program and puts Lidra's words in the debugger's
answers. Breakpoints, steps and threads stay the debugger's work. Figures come from [trials](../../trials/editors/README.md).

## What a session is

```mermaid
sequenceDiagram
  participant E as Editor
  participant L as lidra debug --editor
  participant D as GDB or LLDB
  E->>L: launch orders.lid
  L->>L: check, test, build
  L->>D: launch the built program, with Lidra's views
  E->>D: breakpoints, steps (passed on)
  D->>L: stopped, values
  L->>E: the same, as Lidra writes them
```

The editor starts `lidra debug --editor` and names the file in its `launch` request:

| In the request | Meaning |
|---|---|
| `program` | The `.lid` file with `main`, or one that imports it. Needed |
| `args` | Words for the program |
| `cwd` | Where the program runs, and where a relative `program` is looked for. Without it, the folder where the editor started Lidra |
| `env` | More environment variables for the program |
| `stopOnEntry` | Stops at the first line of `main` |

Other names are passed over, since each editor adds its own. The same goes for words after `--editor`: Zed adds `-i=dap` to what it starts as GDB.

Everything `lidra debug` does first happens here too, and is built the same way. A problem or a failing test ends the launch: Lidra's whole message goes to the editor's debug
console, and its first line to the editor's own error. Standard output holds only messages of the protocol.

## Which debugger

The order and `LIDRA_DEBUGGER` are those of `lidra debug`. GDB speaks DAP from version 14. LLDB does through `lldb-dap`, a program of its own from LLVM 18, which is looked for
in the path, then beside the real `lldb`, and on macOS through `xcrun`. Ubuntu installs it as `lldb-dap-18`, so the path alone would miss it. A GDB that is too
old counts as not installed. With neither, the launch fails with the line that installs one.

## What Lidra changes on the way

| Of the debugger | What the editor gets |
|---|---|
| A list opens to nothing in GDB, and to `count` and raw memory in LLDB | It opens to its items, a map to its entries, a record to its fields, and a number or `Decimal` to nothing |
| LLDB writes an address before a value | The value alone |
| The type of an `Item` is `struct Item *` in GDB and `Item *` in LLDB | `Item` |
| A value that is gone opens to errors | It opens to nothing |
| A long list has as many parts as it has items | The first 1,000 |
| The call stack ends in functions of the runtime | They are marked as less important, which editors show in grey or fold |
| LLDB leaves out a place's column, which the protocol asks for | 0 |
| GDB 14 and 15 answer `launch` only once the program runs, and GDB 16 and LLDB wait for the breakpoints | Each gets the requests in the order it needs, with all breakpoints set before the program starts |
| They offer to stop at C++ and Ada exceptions, and to run one thread alone | Neither: Lidra has no such exceptions, and a program whose other threads stand still may never end |
| GDB and LLDB 20 write lines of their own among what the program prints | Only what the program prints |
| GDB may say that the program ended before its last lines are read | The end comes after the last lines |
| A restart runs the old program | Lidra does not offer one, so the editor ends the session and starts another, which builds again |

The parts of a value come from `views.py`, for both debuggers.

**Places need whole paths.** An editor names a file by its whole path. What the program says of its files for a debugger therefore holds the folder that each file is in, wherever
the tool was started.

## The program's own terminal

A program whose `main` takes a `system.Terminal`, or an app shown in the terminal, runs in the editor's own terminal, where it can ask and draw. Lidra asks the editor for one.
LLDB does this itself. For GDB, Lidra has the editor start a small process that holds the terminal open, and gives GDB its name.

What any other program prints goes to the debug console. So does everything in an editor that offers no terminal, and a question then gets no answer.

## The end

When the editor ends the session, closes its side or crashes, Lidra ends the program and the debugger and removes the temporary folder.

## What each editor needs

Neovim and Zed need settings only. VS Code starts a debugger only through an extension, and JetBrains IDEs through a plugin, so each borrows one that is free and made for any debugger or for LLDB.

| Editor | To install | To set |
|---|---|---|
| Neovim | nvim-dap [R2] | An adapter of the type `executable`, and that `.lid` files are `lidra` |
| Zed | Nothing | `.zed/debug.json`: the adapter `GDB`, with `gdb_path` and `gdb_args` [R3] |
| VS Code | LLDB DAP, by the LLVM project [R4] | `launch.json`: `debugAdapterExecutable`, `debugAdapterArgs` and `internalConsoleOptions`, which keeps the debug console from covering the program's terminal; and `debug.allowBreakpointsEverywhere`, since no extension there knows `.lid` |
| JetBrains IDEs, from 2025.3 | LSP4IJ, by Red Hat [R5] | A debug adapter with the command, and `*.lid` as its files |

CLion can start a debugger that speaks DAP without a plugin [R6], but the other JetBrains IDEs cannot, so the documentation gives the way that all share.

VS Code wants the whole path of `lidra`. For Zed:

```json
[{
  "label": "Debug this file", "adapter": "GDB", "request": "launch",
  "program": "$ZED_FILE",
  "gdb_path": "lidra", "gdb_args": ["debug", "--editor", "-i=dap"]
}]
```

The documentation has a page with the settings of all four, to copy.

## Limits

- What is typed to be worked out, and the condition of a breakpoint, is the debugger's language, not Lidra's: names, their parts, and sums of whole numbers.
- On Windows a program gets no terminal yet.
- A number, `Decimal` or `Bool` that has no value yet shows as 0 or `false`, since every pattern of its bits is a value.
- Only a native program. A web page or a phone has debuggers of its own.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Who speaks DAP | GDB and LLDB, with Lidra between | Lidra alone, driving a debugger | Breakpoints, threads and steps would be written again |
| | | The editor starts GDB or LLDB itself, with the views | Somebody builds first and can debug an old program, and each editor needs the path of the views |
| VS Code | The LLVM project's extension | One of Lidra's own | Something more to publish and keep up. It would give a shorter setting and colors for `.lid` files, and can come later without a change here |
| JetBrains IDEs | LSP4IJ | CLion's own support | It is in CLion alone |
| How to ask for it | `--editor` | A command of its own | It is the same work as `lidra debug`, with somebody else asking |
| Where the program runs | By whether it has a `system.Terminal` | A setting | Each editor names that setting differently |
| Transport | Standard input and output | A port | All four editors offer it, and nobody else on the machine can connect |

## Open Questions & Future Decisions

### Not tried yet
1. macOS and Windows, and a terminal on Windows.

### Deferred
1. Debugging one test.
2. Joining a program that already runs.
3. An extension for VS Code, with colors for `.lid` files.

## References

- R1: https://microsoft.github.io/debug-adapter-protocol/
- R2: https://codeberg.org/mfussenegger/nvim-dap
- R3: https://github.com/zed-industries/zed/blob/main/crates/dap_adapters/src/gdb.rs
- R4: https://github.com/llvm/llvm-project/tree/main/lldb/tools/lldb-dap/extension
- R5: https://github.com/redhat-developer/lsp4ij/blob/main/docs/dap/UserGuide.md
- R6: https://www.jetbrains.com/help/clion/dap-support.html
