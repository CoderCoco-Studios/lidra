---
title: lidra debug
summary: Reference for lidra debug, which runs a program in GDB or LLDB so that it stops at lines of Lidra and shows values as Lidra writes them.
---

## Synopsis

```console
$ lidra debug <file>.lid [<words>...]
$ lidra debug --editor
```

## Description

`lidra debug` checks the program, runs the tests that a change could affect, builds the program for a debugger and starts it in GDB or LLDB. The debugger then works as it always does: you set a breakpoint at a line of a `.lid` file, run, step, and print values. What Lidra adds is that the debugger speaks Lidra:

- **Places are Lidra's.** A breakpoint is set with the file's name and a line, such as `orders.lid:12`, and a stop shows the Lidra file, line and function.
- **Values are written as Lidra writes them.** A list of records prints as `[Item(name: "Tea", price: 2.5)]`, a `Decimal` as `5.55`, an `Option` as `Some(3)` or `None`, a `Text` in quotes. The tool hands the debugger a file of views that does this, for records, choice types, lists, maps, sets, options and `Decimal`.
- **A value that is gone says so.** Lidra frees a value straight after its last use. The debugger then shows `<no value here: not there yet, or used for the last time above>` in its place, and never stale memory.

The program is built as tests are built: with the lines and names that a debugger needs, and without the optimizations that would move values out of its sight. It is the same program otherwise, and it runs slower than one from [`lidra build`](build.md).

As with [`lidra run`](run.md), the program does not start when the checker finds a problem, a test fails or there is no `main`.

### Which debugger

`lidra debug` starts the first of these that is installed:

| System | Looks for |
| --- | --- |
| Linux | `gdb`, then `lldb` |
| macOS, Windows | `lldb`, then `gdb` |

The environment variable `LIDRA_DEBUGGER` names another program to start, by name or path. A name with `lldb` in it is started as LLDB, and any other as GDB.

While the debugger runs, Ctrl+C stops the program inside the debugger and leaves `lidra debug` and the debugger running.

### Commands from a file or a pipe

When standard input is not a terminal, the debugger reads its commands from it. This is how an agent, or a script, uses a debugger:

```console
$ lidra debug orders.lid Ann < ask.gdb
```

With LLDB, the tool reads the whole input first and gives it to the debugger as a batch, so that the lines after `run` go to the debugger and not to the program.

### In an editor

`lidra debug --editor` is what an editor starts in place of a debugger. It speaks the Debug Adapter Protocol over standard input and output, builds the program that the editor names, and runs it in GDB or LLDB with Lidra's views. [Debugging in an editor](debug-editor.md) has the settings for VS Code, Zed, Neovim and JetBrains IDEs.

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | The file that holds `main`, or a file that imports it. Required, and it comes straight after `debug` |
| `<words>...` | Handed to the program unchanged, as `settings.words` |

## Options

| Option | Effect |
| --- | --- |
| `--editor` | Waits for an editor in place of a file's name. Words after it are passed over, since some editors add their own |

Every word after a file's name goes to the program.

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| `.lidra/<file>.passed` | Yes | The tests that passed |
| A folder `lidra-<number>-<number>` in the system's temporary folder | Yes | The program, the views file `lidra_views.py`, and with LLDB the commands read from a pipe. Removed when the debugger ends |

## Exit status

| Status | Meaning |
| --- | --- |
| The debugger's own | The debugger ran. GDB and LLDB end with 0 after an ordinary session |
| 1 | A problem in the program, a failing test, or no `main`. The debugger did not start |
| 2 | No debugger is installed, or the tool could not build the program |

## Environment

| Variable | Effect |
| --- | --- |
| `LIDRA_DEBUGGER` | The debugger to start, in place of the first one that is installed |

## Examples

The examples use `orders.lid`:

```lidra
goal Orders "Add up what a table ordered."

module Orders for Orders

type Item {
  name: Text
  price: Decimal
}

fn total(items: List<Item>) -> Decimal {
  var sum: Decimal = 0
  for item in items { sum += item.price }
  sum
}
test total([Item(name: "Tea", price: 2.5)]) == 2.5

fn main(terminal: Terminal, settings: Settings) {
  const items = [
    Item(name: "Tea", price: 2.5),
    Item(name: "Scone", price: 3.05),
  ]
  const first = settings.words.first() else "nobody"
  terminal.print("{first} owes {total(items)}")
}
```

### Stop at a line and look

The file `ask.gdb` holds six GDB commands:

```text
break orders.lid:12
run
print items
info locals
bt 2
continue
```

```console
$ lidra debug orders.lid Ann < ask.gdb
Reading symbols from /tmp/lidra-6313-1798598000069251536/program...
(gdb) Breakpoint 1 at 0x1566: file orders.lid, line 12.
(gdb) Starting program: /tmp/lidra-6313-1798598000069251536/program Ann
...
Thread 2 "program" hit Breakpoint 1, total (
    items=[Item(name: "Tea", price: 2.5), Item(name: "Scone", price: 3.05)])
    at orders.lid:12
12	  for item in items { sum += item.price }
(gdb) $1 = [Item(name: "Tea", price: 2.5), Item(name: "Scone", price: 3.05)]
(gdb) sum = 0
item = <no value here: not there yet, or used for the last time above>
(gdb) #0  total (
    items=[Item(name: "Tea", price: 2.5), Item(name: "Scone", price: 3.05)])
    at orders.lid:12
#1  0x0000555555555943 in main (terminal=0x555555564430 <lidra.real_terminal>, 
    settings=0x0) at orders.lid:23
(More stack frames follow...)
(gdb) Continuing.
Ann owes 5.55
...
```

`item` has no value yet, because the loop has not started. In `main`, `settings` shows as `0x0` for the reason given above: `main` used it for the last time on the line before.

Without the redirection, the same command leaves you at the `(gdb)` prompt to type the commands yourself.

### No debugger installed

```console
$ LIDRA_DEBUGGER=nodbg lidra debug orders.lid
lidra debug starts nodbg, which is not installed.
  try: sudo apt install gdb (or your system's own installer)
```

The `try:` line names the installer of the system: `xcode-select --install` on macOS, and `winget install MartinStorsjo.LLVM-MinGW.UCRT`, which has LLDB, on Windows.

## See also

- [Debugging in an editor](debug-editor.md)
- [lidra run](run.md)
- [lidra build](build.md)
- [Evaluation, errors and bugs](../reference/evaluation.md)
- [Memory](../guide/memory.md)
- [How code becomes a program](../platforms/compilation.md)
