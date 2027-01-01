---
title: Terminal
summary: The Terminal access handed to main: printing, complaining to standard error, asking, reading typed lines, running an app's loop, and its mock form.
---

A `system.Terminal` is the access to the text that a program prints and the lines that are typed into it: standard output, standard error and standard input. `main` asks for it as an input and hands it on, as [Access](../guide/access.md) describes. A function that was given no `system.Terminal` prints nothing, and its signature shows that. Lidra has no global `print`.

This page covers the `system.Terminal` value. A screen drawn in the terminal with views, keys and colors is a different thing, built on `system.Screen`, and is covered in [Terminal views](../screens/terminal-views.md).

## How to read the signatures

Signatures are shown as the library declares them in `core.lid`. `fn Terminal.print(text: Text)` is a method: with `terminal: system.Terminal` you write `terminal.print("Hello")`. No function here lists errors, so none needs `try`.

## Summary

| To | Write | Gives |
| --- | --- | --- |
| Print a line | [`terminal.print(text)`](#terminalprint) | |
| Print a line to standard error | [`terminal.complain(text)`](#terminalcomplain) | |
| Ask a question | [`terminal.ask(text)`](#terminalask) | `Option<Text>` |
| Read every typed line | [`terminal.lines()`](#terminallines) | [`Typed`](#typed), for a `for` |
| Run an app's loop | [`terminal.run(read, show)`](#terminalrun) | |
| Stand in for the terminal in a test | [`system.Terminal.mock(typed:)`](#terminalmock) | `system.Terminal` |
| See what a mock was given | [`printed()`](#terminalprinted), [`complained()`](#terminalcomplained) | `List<Text>` |

## Where it runs

| Place | `system.Terminal` |
| --- | --- |
| Native program (Linux, Windows) | Standard output, standard error and standard input |
| `.wasm` file for the command line | The same, through the host |
| Web page | Prints to the browser's console |
| Phone | Goes to the terminal of `lidra run`, or to the phone's log |

The examples are fragments of the programs `survey.lid` and `piggy.lid`.

## Terminal

```lidra
export type Terminal native
```

The access to printed and typed text. The smallest program that prints asks for one:

```lidra
fn main(terminal: system.Terminal) {
  greet(terminal)
  terminal.print("Type numbers, one to a line.")
  terminal.print("Sum: {total(terminal)}")
}
```

`main` may ask only for accesses. Anything else is refused:

```text
two_mains.lid:3:43: main asks for what the program may touch, and an Int is not that
```

A `system.Terminal` is not data: it cannot be compared, written as JSON or kept in an app's state.

### Terminal.print

```lidra
fn Terminal.print(text: Text)
```

Prints a text and a line end to standard output. Lidra writes `\n` on every system.

`print` takes one `Text`. To print a number or another value, put it in braces inside a text, `terminal.print("{count}")`, or call its `to_text()`.

When standard output is a terminal, each line shows at once. When it is a pipe or a file, the system collects the lines and writes them in larger pieces, at the latest when the program ends. Set the environment variable `LIDRA_BY_LINE` to have each line written as soon as it is printed.

### Terminal.complain

```lidra
fn Terminal.complain(text: Text)
```

Prints a text and a line end to standard error, where messages about trouble belong, so that they do not mix with the program's results when its output is piped on. What was printed before is written out first, so the order of the two stays.

### Terminal.ask

```lidra
fn Terminal.ask(text: Text) -> Option<Text>
```

Prints a text without a line end, then gives the next line typed, without its line end. It gives `None` when the input has ended.

```lidra
fn greet(terminal: system.Terminal) {
  match terminal.ask("Your name? ") {
    Some(name) => terminal.print("Hello, {name}.")
    None => terminal.complain("Nobody answered.")
  }
}
```

### Terminal.lines

```lidra
fn Terminal.lines() -> Typed
```

Gives the lines typed or piped in, for a `for` to go through, until the input ends. Every line comes, empty ones too. Reading typed lines cannot fail, so the `for` needs no `try`.

```lidra
fn total(terminal: system.Terminal) -> Int {
  var sum = 0
  for line in terminal.lines() {
    match Int(line) {
      number => sum += number
      NotANumber as problem => terminal.complain(problem.message)
    }
  }
  sum
}
```

The whole program, with five lines piped in:

```console
$ printf 'Ann\n1\ntwo\n\n3\n' | lidra run survey.lid
Your name? Hello, Ann.
Type numbers, one to a line.
"two" is not a number.
"" is not a number.
Sum: 4
```

The two lines about numbers went to standard error. With standard error sent elsewhere:

```console
$ printf 'Ann\n1\ntwo\n\n3\n' | lidra run survey.lid 2>/dev/null
Your name? Hello, Ann.
Type numbers, one to a line.
Sum: 4
```

With no input at all, `ask` gives `None`:

```console
$ lidra run survey.lid </dev/null
Your name? Nobody answered.
Type numbers, one to a line.
Sum: 0
```

### Terminal.run

```text
terminal.run(read:, show:, start:, save:, jobs:, work:)
```

Runs the loop of an [app](../guide/apps.md) in the terminal until the input ends. `run` is built into the checker, not declared in `core.lid`, because the types of its inputs depend on the app of the file. It is allowed only in a file that holds an `app`.

| Input | Type | Says |
| --- | --- | --- |
| `read` | A function that takes a `Text` and gives an `Action`. It may fail | How a typed line becomes an action |
| `show` | A function that takes the app and gives a `Text`. It cannot fail | What to print after each action |
| `start` | The app's state | The state to begin with, in place of the starting one, for example what was loaded from a file |
| `save` | A function that takes the app and gives nothing. It may fail | Called with the new state after each action that ends without an error, before anything is printed |
| `jobs`, `work` | See [Apps](../guide/apps.md) | Slow work beside the loop. The two go together |

For each line, `run` drops the spaces around it, skips it when it is blank, makes it an action with `read`, runs the action, and prints what `show` gives. When `read`, the action or `save` gives back an error, `run` prints the error's message instead, leaves the state unchanged, and goes on to the next line (`APP-030` to `APP-034`). A bug in an action is reported on standard error, and the loop carries on. When the input ends, the program ends with exit code 0.

Where a person is typing, `run` prints `> ` before each line.

```lidra
fn main(terminal: system.Terminal) { terminal.run(read, show) }
```

```console
$ printf 'put 5\n\n  take 9  \nhello\ntake 2\n' | lidra run piggy.lid
Saved: 5
There is only 5.
Type: put <amount> or take <amount>.
Saved: 3
```

With `start` and `save`, in tests:

```lidra
test {
  const terminal = system.Terminal.mock(typed: [
    "put 2",
    "",
    "spend 1",
    "take 1",
  ])
  terminal.run(read, show, start: Piggy(saved: 10))
  terminal.printed() == [
    "Saved: 12",
    "Type: put <amount> or take <amount>.",
    "Saved: 11",
  ]
}
test {
  const files = system.Files.mock()
  const terminal = system.Terminal.mock(typed: ["put 2", "take 5"])
  terminal.run(
    read,
    show,
    save: fn(piggy) {
      try files.write_text(name: "piggy.txt", text: "{piggy.saved}")
    },
  )
  files.read_text("piggy.txt") == "2"
  terminal.printed() == ["Saved: 2", "There is only 2."]
}
```

:::why
Every terminal app needs the same loop. One that is written once in the library cannot forget to handle an error, and the program's state changes only where `run` changes it.
:::

### Terminal.mock

```lidra
fn mock_terminal(typed: List<Text> = []) -> system.Terminal
```

Gives a `system.Terminal` that prints nowhere and is typed into from a list, for tests. It is declared as `mock_terminal` and called as `system.Terminal.mock(...)`. `typed` holds the lines that will be read, in order. After the last one, the input has ended.

Only a test can make one. Elsewhere the checker says `only a test has mocks. Code is given its system.Terminal by whoever calls it`.

### Terminal.printed

```lidra
fn Terminal.printed() -> List<Text>
```

Gives every text that a mock `system.Terminal` was told to print so far, in order. The question of an `ask` is one of them. On the real terminal it gives an empty list.

### Terminal.complained

```lidra
fn Terminal.complained() -> List<Text>
```

Gives every text that a mock `system.Terminal` was told to complain so far, in order. On the real terminal it gives an empty list.

```lidra
test {
  const terminal = system.Terminal.mock(typed: ["Ann"])
  greet(terminal)
  terminal.printed() == ["Your name? ", "Hello, Ann."]
  terminal.complained() == []
}
test {
  const terminal = system.Terminal.mock()
  greet(terminal)
  terminal.complained() == ["Nobody answered."]
}
test total(system.Terminal.mock(typed: ["1", "two", "", "3"])) == 4
```

```console
$ lidra test survey.lid
OK: 1 module, 3 functions, 3 tests (3 run)
```

A test can also type into the whole program. `test typing [lines] shows [lines]` runs `main` with those lines typed, with a mock of every access, and compares what is printed in answer to each line:

```lidra
test no_debt: typing ["put 5", "take 9"] shows ["Saved: 5", "There is only 5."]
```

[Tests beside the code](../testing/short-tests.md) describes that form.

## Typed

```lidra
export type Typed native
```

What `terminal.lines()` gives. It has no functions of its own: a `for` goes through it and gets each line as a `Text`.

## When main ends

What `main` does at its end is part of how a terminal program behaves:

| `main` | The program |
| --- | --- |
| Reaches its end | Ends with exit code 0 |
| Runs `system.exit(2, saying: "...")` | Prints the words on standard error and ends with that exit code |
| Meets a bug | Prints the place and the message, and ends with exit code 101 |

```console
$ lidra run greeter.lid
Listening on http://localhost:8080
port 8080 could not be used: another program listens there.
```

That run ended with exit code 1: its `main` gives the words of the `NetworkError` to `system.exit`, and another program held the port.

## See also

- [Your first program](../start/hello.md): a first `main` with a `system.Terminal`
- [Apps: state and actions](../guide/apps.md): the app that `terminal.run` runs
- [Terminal programs](../platforms/terminal.md): building and running programs for the command line
- [Terminal views](../screens/terminal-views.md): screens drawn in the terminal
- [Clock, random, environment and the rest](system.md): the words after the command, and the other accesses
- [Stand-ins for files, clock and network](../testing/stand-ins.md): mocks in tests
