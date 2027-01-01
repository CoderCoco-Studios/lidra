---
title: Terminal programs
summary: Command-line programs, and apps whose screen is drawn in a terminal as rows of characters or read as plain lines.
---

Two kinds of Lidra program live in a terminal. A command-line program has a `main` that asks for a `system.Terminal`: it prints lines, reads lines and ends. An app `on terminal` has a `main` that asks for a `system.Screen`, and its views are drawn in rows of characters, with the keyboard and the mouse.

This page covers running and building both, what a terminal can and cannot show, and the plain-lines mode for screen readers and agents. The elements themselves are on [Terminal views](../screens/terminal-views.md), and the functions of `system.Terminal` are in the [standard library](../library/terminal.md).

## A command-line program

```lidra
module Greet "Greet whoever is named."

fn greeting(name: Text) -> Text { "Hello, {name}." }
test greeting("Ada") == "Hello, Ada."

fn main(terminal: system.Terminal, settings: system.Settings) {
  for name in settings.words { terminal.print(greeting(name)) }
}
```

`lidra run` checks the file, runs its tests and then the program. Words after the file's name go to the program, where `settings.words` holds them:

```console
$ lidra run greet.lid Ada Grace
Hello, Ada.
Hello, Grace.
```

`lidra build` writes a native program beside the file. It runs without the `lidra` tool:

```console
$ lidra build greet.lid
Built greet
$ ./greet Ada
Hello, Ada.
```

On Windows the file is `greet.exe`.

| | A command-line program |
| --- | --- |
| Standard output | `terminal.print` |
| Standard error | `terminal.complain`, the words given to `system.exit`, and a bug's report |
| Standard input | `terminal.ask` and `terminal.lines` |
| Exit code 0 | `main` reached its end |
| Exit code 1 to 125, but 101 | The code that the program gave to `system.exit` |
| Exit code 101 | The program met a bug |

The full table of endings is in [Evaluation, errors and bugs](../reference/evaluation.md#how-a-program-ends).

### What the machine needs

A built program that uses only Lidra needs nothing installed. On Linux it uses the C library that every system has. On Windows it is an ordinary `.exe`. A program that imports a library of JavaScript, Python or Java needs that language's runtime where it runs, and `lidra build` says so when it writes the program. [Giving your program to someone](distributing.md) lists what must travel with it.

### The same program as one portable file

A command-line program can also be built as a single WebAssembly file that runs on every system with a WASI host:

```console
$ lidra check greet.lid
OK: 1 module, 2 functions, 1 test (1 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

The last line says the program fits. [WebAssembly](webassembly.md) covers `lidra build --wasm`.

## An app drawn in the terminal

An app lists `terminal` in its `on` line to promise that its views work there. It opens in the terminal when `terminal` is first in the list, or when you ask for it:

```lidra
app Counter on terminal "Count things, one press at a time."
  state count: Int = 0
```

```console
$ lidra run counter.lid
```

The terminal then shows the app's first screen. `lidra draw` prints the same picture without running the app, which is how this page shows it:

```console
$ lidra draw counter.lid --columns 30 --rows 7
  Counter

  Count: 0

  [ More ]


```

To run an app that lists `terminal` later in its list, write `lidra run counter.lid --on terminal`. For a built program, set `LIDRA_ON=terminal`. The rule is on [Where a program runs](overview.md#the-rule-that-picks-a-place).

### It needs a real terminal

The app draws only when both standard input and standard output are a terminal. Started from a pipe or a build server, it ends with exit code 2 before `main` runs:

```console
$ lidra run counter.lid --on terminal < /dev/null
This program draws in a terminal, and there is none here.
```

### How much of the window it takes

| What is shown | Room | When it ends |
| --- | --- | --- |
| A `Page` | The whole window | What the terminal showed before comes back. The rows of each `Feed` shown are printed under it |
| No `Page` | Only the rows it needs, under your command | What it last showed stays |

A chat therefore holds still while it runs, and is ordinary text in the scrollback afterwards.

### Keys and the mouse

| Key | Does |
| --- | --- |
| Tab, Shift+Tab | Moves to the next or previous thing to press or type in |
| Enter, Space | Presses. In a field, Enter runs the field's `enter` |
| Shift+Enter, Alt+Enter, Ctrl+J | A new line in a field with `lines` |
| Arrows, Page Up, Page Down | Move in a menu, a grid, a `Feed` or a `Scroll` |
| Escape | The `close` of a sheet or the `back` of a page |
| Ctrl+F | Finds words in a `Feed` or `Scroll` |
| Ctrl+C | Closes the app |
| Ctrl+Z | Steps aside. Coming back draws everything again |

While a `Page` is shown, the mouse presses, scrolls, and selects and copies. To drag with the keyboard, press Enter on the thing, move it with the arrows, and press Enter again.

### What a terminal cannot show

| In the views | In a terminal |
| --- | --- |
| `Video`, `Sound`, a view drawn by JavaScript | An error from the checker for an app that lists `terminal` |
| `Shade`, `Blur`, `Fade`, `Face`, `Turn`, `Scale`, `Hovered`, `Moves` and the other motion traits | Dropped. `lidra check` lists each with its line |
| `Letter` | Larger words are bold |
| `Picture` | A PNG or JPEG packed into the program is drawn in colored half blocks. Any other picture shows its label |
| `Drawing` | Block characters, four to a cell |

A cell counts as 8 points wide and 16 tall, so `Narrow` holds under 75 columns. `InTerminal([...])` and `InWindow([...])` are variants of a look for one of the two only, described on [Terminal views](../screens/terminal-views.md).

Colors follow the terminal. `Paper` is the terminal's own background, and the app asks the terminal for its colors to choose light or dark. The environment variable `NO_COLOR` is obeyed, and what is selected, strong or failed is marked by more than color.

### What is kept safe

- **Text is only text.** Words from a file, the network or a model may hold control codes that command a terminal. The app shows such characters as visible marks, and only Lidra's own drawing writes codes.
- **The terminal is put back.** The cursor, colors, mouse and window are as before when the program ends, meets a bug or is told to stop. Only a forced kill is beyond this.
- **Printing waits.** While a screen is shown, what the program prints or complains of is held, and written when it ends. Reading lines from the `system.Terminal` at that time is a bug, because the screen takes what is typed.

## Plain lines, for a screen reader or an agent

A screen reader cannot follow a window that is redrawn, and an AI agent cannot press keys in one. `--on lines` runs any app that lists `terminal` with no drawing. It prints what a screen reader would read, then only the lines that change. Things to press are numbered, and you type a number.

```console
$ printf '1\n1\n' | lidra run counter.lid --on lines
Counter
Count: 0
[1] More
Count: 1
Count: 2
```

For a field, type its number and then the words. For a built program, set `LIDRA_ON=lines`. This mode needs no terminal, so it works through a pipe.

## Testing

Tests never draw. A `doing` test presses and types on a mock screen, and reads what a screen reader would read, in every place alike. To assert on the picture itself, `drawn(columns:, rows:)` gives the rows of characters. Both are on [Testing a screen](../screens/testing.md).

## See also

- [Terminal views](../screens/terminal-views.md): `Feed`, `Progress`, fields that grow, and looks for the terminal.
- [Terminal](../library/terminal.md): `print`, `ask`, `lines` and `terminal.run`.
- [lidra draw](../tool/draw.md): print an app's first screen.
- [Where a program runs](overview.md): the places and the rule that picks one.
- [WebAssembly](webassembly.md): a command-line program as one `.wasm` file.
