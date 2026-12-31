# Trials: debugging from an editor

Linux x64, Ubuntu 24.04, GDB 15.1, LLDB 18.1.3, 2026-12-31. For [debugging from an editor](../../intent/editors/editors-design.md).

A script of 40 lines stood between a client and the debugger: it built the file named in `launch` with `lidra build --debug`, put the built program in its place, loaded `views.py`
and passed everything else on. The program was the `orders.lid` of the [documentation](../../reference/content/tool/debug.md), with a breakpoint in its loop.

| | `gdb -i=dap` | `lldb-dap` |
|---|---|---|
| Stops at the breakpoint, shows the Lidra line and file | Yes, once `launch` waits for the breakpoints. Otherwise it never answered | Yes, once the program names the file's folder |
| A list of records | `[Item(name: "Tea", price: 2.5), ...]`, and does not open | The same after an address. Opens to `count` and raw memory |
| A value that is gone | Says so | Says so, and opens to errors |
| Steps, runs on, gives the exit code | Yes | Yes |
| The runtime's functions below `main` | Three, without a file | Three, without a file |
| A program that asks a question, in a terminal of the client | Yes, with `set inferior-tty` and a process that holds the terminal | Yes, with `runInTerminal` |

From starting the debugger to the stop, build included, took less than a second with either, and more than 11 s the very first time LLDB ran.

**Files without their folder.** `lidra build p/orders.lid --debug`, started above `p`, writes the starting folder and `orders.lid` into the program. LLDB then finds no
line for a breakpoint at `/.../p/orders.lid`.

## In the editors themselves

With `lidra debug --editor` as built, the settings of the [documentation](../../reference/content/tool/debug-editor.md), and a program that asks a question:

| | Debugger | Breakpoint, values, steps | Answer typed in the editor's terminal | Ends clean |
|---|---|---|---|---|
| VSCodium 1.143 (VS Code's open build), LLDB DAP 0.4.1 | GDB and LLDB | Yes | Yes, with LLDB | Yes |
| Zed 1.33.0 | GDB | Yes | Yes | Yes |
| Neovim 0.13.0, nvim-dap 0.8.0 | GDB and LLDB | Yes | Not tried | Yes |
| IntelliJ IDEA 2025.3.4 without a subscription, LSP4IJ 0.31.2 | GDB | Yes | Yes | Yes |

What they showed that a script had not:

- VS Code brings its debug console to the front, over the terminal where the program asks. `internalConsoleOptions` stops that.
- Zed goes on with `singleThread`, and the program's other threads then stood still for good.
- IntelliJ shows each value's type, which GDB writes as `struct Item *`.
- IntelliJ marks functions without a file as `<invalid frame>`, and leaves its terminal closed while the program asks there.
- One `Text` without a value made GDB fail the whole list of variables.
