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

**Neovim** 0.9.5 with nvim-dap 0.8.0 stopped at the line with both. With LLDB it also reported an error, since LLDB leaves out `column`.

**Read, not run.** VS Code's LLDB DAP extension 0.6.1 starts any program that `debugAdapterExecutable` names by its whole path. Zed's GDB adapter starts what `gdb_path` names, and puts
`-i=dap` first unless it is already in `gdb_args`. LSP4IJ starts any command, for files by pattern.
