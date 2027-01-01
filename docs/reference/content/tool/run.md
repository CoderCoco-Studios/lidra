---
title: lidra run
summary: Reference for lidra run, which checks a program, runs its tests and then runs it, with the words it is given and the place chosen by --on.
---

## Synopsis

```console
$ lidra run <file>.lid [--on <place> [--phone <name>]] [<words>...]
```

## Description

`lidra run` checks the program, runs the tests that a change could affect, builds the program in a temporary folder and runs it. The program's standard input, output and error are those of the terminal, so it reads what you type and prints straight to the screen. When the program ends, `lidra run` ends with the same exit status, and the temporary folder is removed.

The program does not start when:

- the checker finds a problem;
- a test fails;
- the file, and the files it imports, hold no `main`.

A rule without a test does not stop it. Each such rule is printed as a warning on standard error, every time.

`lidra run` builds for the machine it runs on, with the lines and names that a debugger shows. It writes no program beside the file: use [`lidra build`](build.md) for that. It does not rewrite the file: use [`lidra check`](check.md) for that.

:::why
Running the tests first means that code which breaks a rule cannot be run by mistake. Because passed tests are remembered, an unchanged program starts at once.
:::

### Where an app opens

A program whose `main` takes a `system.Screen` is an app with a screen, and a place must be chosen for it. A place is where an app runs: `page` (the browser), `window`, `native window`, `terminal` or `phone`. The first of these that applies decides:

1. `--on <place>` on the command line, or the environment variable `LIDRA_ON` when there is no `--on`.
2. The first place in the app's `on` line, such as `app Counter on terminal, page "..."`.
3. For an app that names no place: a window of its own, drawn by the system's web view, when the computer has a desktop and a web view, and the browser otherwise.

The third rule never picks the terminal or `native window`. It picks the browser on macOS, and for an app that has a view drawn by JavaScript or a library that calls the browser. On a machine with no desktop, such as a server reached over SSH, it opens nothing and prints the address of the page.

[Where a program runs](../platforms/overview.md) describes each place and what it needs.

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | The file that holds `main`, or a file that imports it. Required, and it comes straight after `run` |
| `<words>...` | Handed to the program unchanged, as `settings.words`. A word that starts with `--` is handed over like any other |

Everything after the file's name belongs to the program. The one exception is `--on` and its place straight after the name, and only for a program with a `system.Screen`. A program without one is handed `--on` like any other word:

```console
$ lidra run greet.lid --on terminal Ann
Hello, --on!
Hello, terminal!
Hello, Ann!
```

## Options

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--on` | `page`, `window`, `native window`, `terminal`, `phone`, `lines` or `web` | See [Where an app opens](#where-an-app-opens) | Picks where an app with a screen runs. It must stand straight after the file's name |
| `--phone` | The name of a phone | The phone that is plugged in | Only after `--on phone`: says which phone, when several are connected |

The values of `--on`:

| Value | The app runs |
| --- | --- |
| `page` | As a page in the browser, served by the program on this machine. The command prints the address |
| `window` | In a window of its own, drawn by the system's web view |
| `native window` | In a window made of the system's own controls. Two words, not quoted |
| `terminal` | As rows of characters that fill the terminal. See [Terminal views](../screens/terminal-views.md) |
| `lines` | As plain numbered lines, read and written one at a time. It needs `terminal` among the app's places, and suits a pipe or an agent |
| `phone` | On the Android phone that is plugged in. See [Android](../platforms/android.md) |
| `web` | As WebAssembly in the browser: the same page that `lidra build --page` writes, served from this machine until you stop the command |

If the app lists places, `--on` must name one of them. `lines` goes with `terminal`, and `web` is allowed for every app. If the app lists none, `--on` takes any place that can show the app.

With `--on phone` the app is given no words.

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| `.lidra/<file>.passed` | Yes | The tests that passed |
| A folder `lidra-<number>-<number>` in the system's temporary folder | Yes | The built program. Removed when the command ends |
| The cache folder | Yes | Libraries and runtimes, the first time they are needed. See [Environment variables and files](environment.md#the-cache-folder) |

The program itself reads and writes what its `main` asks for. See [Access](../guide/access.md).

## Exit status

| Status | Meaning |
| --- | --- |
| The program's own | The program ran. 0 when `main` reached its end, 1 when it gave back an error or met a bug |
| 1 | A problem in the program, a failing test, or no `main`. The program did not start |
| 2 | The file is missing, the app does not run in the place asked for, or the tool could not build the program |

## Environment

| Variable | Effect |
| --- | --- |
| `LIDRA_ON` | The place, when `--on` is not given. Takes the same values, apart from `web` and `phone` |
| `BROWSER` | On Linux, `xdg-open` heeds it when a page is opened. On Windows, the program named opens the page |

The program inherits the environment of the command. See [Environment variables and files](environment.md).

## Examples

### A program for the terminal

```lidra
module Greet "Greet whoever is named on the command line."

error NoName "Give a name or more."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("Ann") == "Hello, Ann!"

fn run(terminal: system.Terminal, settings: system.Settings) fails NoName {
  if settings.words.is_empty() { fail NoName }
  for name in settings.words { terminal.print(greeting(name)) }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NoName as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run greet.lid Ann Ben
Hello, Ann!
Hello, Ben!
$ lidra run greet.lid --loud Ann
Hello, --loud!
Hello, Ann!
```

Without a name, `run` gives back `NoName`. `main` ends the program with the message on standard error and exit status 1:

```console
$ lidra run greet.lid
Give a name or more.
```

### A failing test

The program does not start:

```console
$ lidra run bill.lid
bill.lid:19:1: test failed
  test adds_up: split(cents: 1000, people: 3).sum() == 1000
  ^
  split(cents: 1000, people: 3).sum() gave 999
  expected 1000
  rule adds_up: The shares add up to the bill, to the cent.
  module Bill: Split a dinner bill so that nobody argues.
...
```

### No main

```console
$ lidra run no_main.lid
no_main.lid:1:1: there is no main to run
  module NoMain "Hold a function and no main."
  ^
  try: fn main(terminal: system.Terminal) { ... }
  module NoMain: Hold a function and no main.
```

### A rule without a test

```console
$ lidra run untested_bill.lid
untested_bill.lid:3:8: warning: rule no_one_free has no test
    rule no_one_free "Nobody pays nothing while another pays more than a cent."
         ^
  module UntestedBill: Split a restaurant bill fairly.
334, 333, 333
```

### An app, as plain lines

This app lists three places: `app Counter on terminal, page, window`. With `--on lines`, each line typed is the number of a button:

```console
$ printf '2\n2\n1\n' | lidra run counter.lid --on lines
Counter
Count: 0
[1] Less
[2] More
Count: 1
Count: 2
Count: 1
```

### An app, as a page

```console
$ lidra run counter.lid --on page
Showing Counter at http://127.0.0.1:59591/#tlvH8nR-HX-en1ic208FgWpmnWGc0dRt
```

The command runs until the app is closed or the command is stopped.

### A place the app does not list

```console
$ lidra run counter.lid --on phone
counter.lid:1:1: this app does not say that it runs on a phone
  app Counter on terminal, page, window "Count things, one press at a time."
  ^
  try: add phone to its layers, after on
  app Counter: Count things, one press at a time.
```

### No terminal to draw in

The first place of this app is `terminal`, and here its input is not a terminal:

```console
$ lidra run counter.lid < /dev/null
This program draws in a terminal, and there is none here.
```

## See also

- [Where a program runs](../platforms/overview.md)
- [lidra build](build.md)
- [lidra debug](debug.md)
- [Terminal programs](../platforms/terminal.md)
- [Screens overview](../screens/overview.md)
- [Environment variables and files](environment.md)
