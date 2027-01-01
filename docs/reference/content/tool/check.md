---
title: lidra check
summary: Reference for lidra check, which finds problems, puts files in Lidra's layout, runs the tests a change could affect and says where the program can run.
---

## Synopsis

```console
$ lidra check <file>.lid [--all]
```

## Description

`lidra check` is the command to run after every change. It does four things, in this order:

1. **Reads** the file, every file it imports, their tests files, the typings files of the libraries they use, and the project file of the folder.
2. **Puts each file in Lidra's layout.** A file that is not in the one layout is written anew, and the command says how many lines changed. See [Layout and naming conventions](../guide/style.md).
3. **Checks** names, types, errors, access, and intent: every `keeps` names a rule or choice that exists, and every test named for a rule belongs to it. If there is a problem, it prints every problem in line order and stops. See [Messages from the checker](messages.md).
4. **Runs the tests** that the change could affect, and prints a summary.

`lidra check` reports a rule that has no test and does not fail on it. [`lidra test`](test.md) fails on it. Use `check` while you write, and `test` before you say that the work is done.

:::warning
`lidra check` rewrites the file. It does so even when it then reports problems. Read the file again before you edit it, and do not run `lidra check` on a file that somebody else is editing.
:::

:::why
One layout means that a difference between two versions of a file is always a difference in meaning. The layout is applied by the command that agents run most, so that no file drifts and nobody has to remember a second command. The other commands leave files alone, so that running or testing a program never changes it.
:::

### The summary

When there is no problem and every test that ran passes, the summary goes to standard output:

```console
$ lidra check bill.lid
OK: 1 module, 3 functions, 2 tests (2 run)
Not proved yet:
  rule no_one_free: Nobody pays nothing while another pays more than a cent.
native: yes. page: no, it has no Screen. wasm: yes.
```

| Line | Says | Printed when |
| --- | --- | --- |
| `OK: 1 module, 3 functions, 2 tests (2 run)` | What the program holds: its app and modules, functions, actions and views if it is an app, and tests. In brackets: how many tests ran, how many were unchanged since they last passed, and how many were left out | Always |
| `Not proved yet:` | Each rule and choice that no test is named for, and each rule whose tests never run the code that keeps it | There is one |
| `Layers: page yes. terminal yes. ...` | Which places the app's screen can be shown in | The program has a `system.Screen` |
| `Needs Node 22.24, for slugify` | The runtimes that the program's libraries need, and what holds each library back from the network and the disk | The program imports a library |
| `native: yes. page: no, it has no Screen. wasm: yes.` | Whether the program can be built as a native program, as a page and as a `.wasm` file, and the line that is in the way if not | The file has a `main` |

Skipped tests are listed with their reasons, between the first line and `Not proved yet`. A program that exports to other languages gets a line that says what each language would be given.

### Warnings

A warning is a message whose text starts with `warning:`. It has the shape of a problem, goes to standard error, and does not change the exit status. `lidra check` is the only command that prints these:

| Warning | Meaning |
| --- | --- |
| `Member and Guest both have name, street and town. Put them in a type and include it` | Two records repeat the same fields. Share them with `include`, or say with a choice that they only look alike. See [Reusing types](../guide/reusing-types.md) |
| `... runs in a helper, so each time it compares two things it crosses to this program and back` | A sort is handed a comparison that lives in a library beside the program, which is slow |
| `when a phone ends this app, ... is lost, since the app is kept as JSON` | An app that lists `phone` holds state that cannot be written down |

### What the project file adds

If the project file has a `builds` line, `lidra check` refuses what cannot be built for a target in that line. If it has an `exports` line, `lidra check` refuses what cannot be given to that language. See [The project file](../packages/project-file.md).

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | A file of the program. Required. The files it imports are checked with it |

## Options

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--all` | None | Off | Runs every test, also those that are remembered as passed |

`lidra check` takes no other option. The options that choose and repeat tests belong to [`lidra test`](test.md); given to `check`, they print the list of commands and end with exit status 2.

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| `<file>.lid` and each file it imports | Yes | In Lidra's layout, if it is not in it already |
| `<name>.tests.lid` beside each of them | Yes | In Lidra's layout |
| The project file | Yes | In Lidra's layout |
| `typings/<library>.<language>.types.lid` | Yes | A new one for each library that has none, announced with `Wrote typings/...` |
| `recordings/<name>.json`, `saved/<name>.txt` | When a test uses them | Never |
| `packages.lock` | Yes | When packages are fetched |
| `.lidra/<name>.passed` | Yes | The tests that passed |

Files of a package written in Lidra are read and never rewritten.

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | No problem, and every test that ran passed. Rules without a test and warnings do not change this |
| 1 | A problem in the program, or a failing test |
| 2 | The file is missing or is not a `.lid` file, an option is unknown, or the tool could not do its work |

## Examples

### A file that is not in the layout

This file is correct Lidra in a layout of its own:

```lidra
module Shop "Take a share off a price."
fn off(price: Int,share: Int) -> Int {
      price - (price * share).quotient(100) }
test off(price: 200, share: 50) == 100

fn main(terminal: system.Terminal) {
  terminal.print("{off(price: 200, share: 50)}")
}
```

```console
$ lidra check shop.lid
Put shop.lid in Lidra's layout: 2 lines changed.
OK: 1 module, 2 functions, 1 test (unchanged)
native: yes. page: no, it has no Screen. wasm: yes.
```

Afterwards the file reads:

```lidra
module Shop "Take a share off a price."

fn off(price: Int, share: Int) -> Int { price - (price * share).quotient(100) }
test off(price: 200, share: 50) == 100

fn main(terminal: system.Terminal) {
  terminal.print("{off(price: 200, share: 50)}")
}
```

### Problems

Every problem is reported, in line order, and no test runs:

```console
$ lidra check bill.lid
Put bill.lid in Lidra's layout: 2 lines changed.
bill.lid:11:17: else gives what to use for None, but cents.quotient(people) is an Int, which is always there
    const share = cents.quotient(people) else 0
                  ^
  rule adds_up: The shares always add up to the whole bill.
  module Bill: Split a restaurant bill fairly.
bill.lid:12:17: else gives what to use for None, but cents.remainder(people) is an Int, which is always there
    const extra = cents.remainder(people) else 0
                  ^
  rule adds_up: The shares always add up to the whole bill.
  module Bill: Split a restaurant bill fairly.
bill.lid:23:20: only a Text or a number can go in braces, and try split(cents: 1000, people: 3) is a List<Int>
    terminal.print("{try split(cents: 1000, people: 3)}")
                     ^
  try: a const on a line before, with try split(cents: 1000, people: 3).join(", ")
  module Bill: Split a restaurant bill fairly.
```

The first line shows that the layout was applied although the file has problems. The exit status is 1.

### Nothing changed

A second run finds every test remembered. `--all` runs them all the same:

```console
$ lidra check bill.lid
OK: 1 module, 2 functions, 2 tests (unchanged)
Not proved yet:
  rule no_one_free: Nobody pays nothing while another pays more than a cent.
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra check bill.lid --all
OK: 1 module, 3 functions, 2 tests (2 run)
Not proved yet:
  rule no_one_free: Nobody pays nothing while another pays more than a cent.
native: yes. page: no, it has no Screen. wasm: yes.
```

### A program with a screen

```console
$ lidra check counter.lid
OK: 1 app, 1 function, 2 actions, 1 view, 3 tests (3 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (counter.lid:1).
```

### A warning

```console
$ lidra check people.lid
people.lid:9:6: warning: Member and Guest both have name, street and town. Put them in a type and include it
  type Guest {
       ^
  or, if they only look alike, say so with a choice under the module line, and keeps with its name after the type's name
  module People: Keep the people of a club.
OK: 1 module, 1 function, 1 test (1 run)
```

The exit status is 0.

## See also

- [lidra test](test.md)
- [Messages from the checker](messages.md)
- [Layout and naming conventions](../guide/style.md)
- [Testing overview](../testing/overview.md)
- [Where a program runs](../platforms/overview.md)
- [The lidra command](overview.md)
