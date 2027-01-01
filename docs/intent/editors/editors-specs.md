---
prefix: EDITOR
---
# Debugging from an editor: specs

Design: [editors-design.md](editors-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Starting

- [x] **EDITOR-001**: `lidra debug --editor` shall speak the Debug Adapter Protocol over standard input and output, write nothing else to standard output, and pass over any words after `--editor`.
- [x] **EDITOR-002**: When an editor asks `lidra debug --editor` to launch a `.lid` file, the tool shall check it, run the tests that a change could affect, build it as `lidra debug` does, and run it in the debugger with the `args`, `cwd` and `env` of the request.
- [x] **EDITOR-003**: If the file to launch has a problem, a failing test or no `main`, then the launch shall fail with the first line of Lidra's message, the whole message shall go to the debug console, and no program shall start.
- [x] **EDITOR-004**: If the launch names no `.lid` file, or the editor asks to join a running program, then the request shall fail and say what is supported.
- [x] **EDITOR-005**: Where `stopOnEntry` is true, the program shall stop at the first line of Lidra's `main`.
- [x] **EDITOR-006**: When an editor launches a file again after a change, the program that runs shall hold the change.

## Which debugger

- [x] **EDITOR-010**: `lidra debug --editor` shall use GDB 14 or later, or `lldb-dap`, in the order of `lidra debug`, or the one that `LIDRA_DEBUGGER` names, also where `lldb-dap` is only beside the installed `lldb`.
- [x] **EDITOR-011**: If neither is there, or only a GDB before 14, then the launch shall fail and say how to install one.

## Stopping and looking

- [x] **EDITOR-020**: When a line of a `.lid` file has a breakpoint that the editor set by the file's whole path, the program shall stop there, from the first line that runs, whichever folder the tool was started in and also in an imported file.
- [x] **EDITOR-021**: The editor shall get each value and the name of its type as Lidra writes them, with no address, from GDB and from LLDB.
- [x] **EDITOR-022**: When a value is opened in the editor, a list or set shall show its first 1,000 items, a map its first 1,000 entries, a record, case or `Some` its parts, and any other value nothing.
- [x] **EDITOR-023**: A value that is not there yet or was used for the last time shall say so in the editor, and open to nothing, except a number, `Decimal` or `Bool`, which may show what its place holds.
- [x] **EDITOR-024**: The editor shall be told that functions of Lidra's runtime in the call stack matter less than those of the program.

## Terminal and end

- [x] **EDITOR-030**: Where the editor offers a terminal, on Linux and macOS, a program whose `main` takes a `system.Terminal` and an app shown in the terminal shall run in it, and be able to ask questions there.
- [x] **EDITOR-031**: What any other program prints shall go to the editor's debug console, and so shall what a program prints where the editor offers no terminal.
- [x] **EDITOR-032**: When the editor ends the session or its side of the connection closes, the tool shall end the program and the debugger, and leave no temporary file.

## Editors

- [x] **EDITOR-040**: The documentation shall give, for VS Code, JetBrains IDEs, Zed and Neovim, what to install and settings to copy, and say where nobody has tried them.
- [x] **EDITOR-043**: The settings for JetBrains IDEs shall have been tried in one.
- [D] **EDITOR-041**: An extension for VS Code shall debug a `.lid` file with no settings, and color it.
- [D] **EDITOR-042**: An editor shall be able to debug one test.
