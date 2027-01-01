---
title: "Access: what a program can reach"
summary: How Lidra code reaches the terminal, files, network, clock and chance only through values that main was given and handed on.
---

A Lidra program touches the world outside itself only through an *access*: a value such as a `system.Terminal`, a `system.Files` or a `system.Network`. There is no global `print`, no function that opens a file by itself, and no way to read the clock from the middle of a calculation. The function `main` asks for the accesses the program needs, and hands each one on to the code that uses it. This style is called capability passing elsewhere.

The result is that a function's parameters say what it can do. This page shows how access reaches a function, how to hand on less than you were given, and how tests replace it.

## Main asks for access

```lidra
module Greet "Greet whoever is named on the command line."

fn greeting(name: Text) -> Text { "Hello, {name}." }
test greeting("Ann") == "Hello, Ann."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const name = settings.words.first() else "you"
  terminal.print(greeting(name))
}
```

```console
$ lidra run greet.lid Ann
Hello, Ann.
$ lidra run greet.lid
Hello, you.
```

`main` lists two accesses. `system.Terminal` lets it print, and `system.Settings` holds the words after the program's name. Its first line therefore says everything the program can reach through Lidra: this program can never read a file or call a server, because nothing in it holds a `system.Files` or a `system.Network`.

`greeting` has only a `Text` parameter. It cannot print, and it does not need to.

## The kinds of access

| Access | For | Narrowed with |
| --- | --- | --- |
| `system.Terminal` | Printing lines, reading typed lines, running a terminal app | |
| `system.Screen` | Showing views and taking presses | |
| `system.Files` | Reading and writing files and folders | `files.inside(folder)`, `files.of_app(name)` |
| `system.Network` | Asking other machines, and answering them | `net.only(host)` |
| `system.Clock` | The time, time zones, and waiting | |
| `system.Random` | Numbers that nobody can predict | |
| `system.Settings` | Command-line words, environment variables, the system's name | |
| `system.Programs` | Starting other programs | `programs.only(name)` |
| `system.Agents` | Letting an AI application call this program's tools | |

The standard library chapters describe what each one offers: [Terminal](../library/terminal.md), [Files](../library/files.md), [Network](../library/network.md), [Time and dates](../library/time.md), and [Clock, random, environment and the rest](../library/system.md). `system.Screen` is the subject of [Screens overview](../screens/overview.md) and `system.Agents` of [Tools in your own app](../agents/app-tools.md).

Each is written with `system.` before it, in `main` and in every other function, so a reader sees where it comes from. `system` needs no import, and `lidra guide system` lists what is in it.

## The rules for main

`main` is where a program starts, and it is the only function that receives access from nowhere. The checker holds it to four rules.

**Every parameter of `main` is an access.** Words from the command line come through `system.Settings`, not as a parameter.

```lidra
fn main(terminal: system.Terminal, name: Text) { terminal.print(name) }
```

```text
probe.lid:3:42: main asks for what the program may touch, and a Text is not that
  fn main(terminal: system.Terminal, name: Text) { terminal.print(name) }
                                           ^
  system has Terminal, Screen, Files, Network, Clock, Random, Settings, Programs and Agents
  module Probe: Greet.
```

**Each access is asked for once.** A second `system.Terminal` gives `main already asks for a system.Terminal`.

**`main` gives nothing back.** A result type gives `main gives nothing back. system.exit(2) ends the program with an exit code`.

**A program has one `main`.** A second one in another file of the program is refused, and the message names the file that already holds it.

### main handles every error

`main` lists no errors after `fails`, since nobody is above it to handle them. It handles each one with `match`. Where the program cannot go on, `system.exit(1, saying: problem.message)` prints the words to standard error and ends the program with that exit code. A `main` that reaches its end ends with exit code 0. The `notes` example below shows both.

Any function can end the program this way, and says so on its first line: `exits 1`. See [Ending the program](errors.md#ending-the-program).

## Handing access on

Access travels as an ordinary argument. A function that needs files takes a `system.Files` parameter, and its caller passes one.

```lidra
module Notes "Keep short notes in one folder, and never touch anything else."
  rule stays_inside "A note is never read or written outside the notes folder."

error NoNote(name: Text) "There is no note called {name}."

fn save(files: system.Files, name: Text, text: Text) fails FileError {
  try files.write_text(name: "{name}.txt", text)
}

fn load(files: system.Files, name: Text) -> Text fails NoNote, FileError {
  match files.read_text("{name}.txt") {
    text => text
    NoSuchFile => fail NoNote(name)
    FileError as problem => fail problem
  }
}

fn run(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  fails NoNote, FileError
{
  const notes = files.inside("notes")
  match settings.words {
    [name] => terminal.print(try load(files: notes, name))
    [name, ..words] => try save(files: notes, name, text: words.join(" "))
    _ => terminal.print("Give a name, and words to save under it.")
  }
}

fn main(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  exits 1
{
  match run(terminal, files, settings) {
    NoNote | FileError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run notes.lid milk Buy milk today
$ ls notes
milk.txt
$ lidra run notes.lid milk
Buy milk today
$ lidra run notes.lid eggs
There is no note called eggs.
$ echo $?
1
```

`save` and `load` can touch files and nothing else. Neither can print, since neither was given the terminal. `main` does the printing.

A parameter that is never used is an error in Lidra, and that holds for an access too. A function cannot quietly collect access that it has no use for:

```text
probe.lid:3:13: files is never used
  fn greeting(files: system.Files, name: Text) -> Text { "Hello, {name}." }
              ^
  try: _ in its place, or take it out
  module Probe: Greet.
```

## Handing on less

Code should get the least it needs. Three accesses can be narrowed, and the narrowed value has the same type as the whole one, so the function that receives it is written no differently.

| Call | Gives |
| --- | --- |
| `files.inside("reports")` | A `system.Files` that reaches only that folder and what is in it |
| `files.of_app("Todo")` | A `system.Files` for the folder where the system keeps what an app of that name saves for this person |
| `net.only("api.example.com")` | A `system.Network` that reaches only that host |
| `programs.only("git")` | A `system.Programs` that starts only that program |

In `notes.lid`, `main` narrows its `system.Files` to the folder `notes` before handing it on. Names given to the narrowed access are relative to that folder, which is why `milk` was written to `notes/milk.txt`. A name that leads out of the folder fails:

```console
$ lidra run notes.lid ../greet
../greet.txt could not be used: it is outside the folder notes.
```

A link inside the folder that leads outside it is not followed either. A `system.Network` made by `only` fails in the same way for any other host, and also when an answer redirects to one:

```text
https://other.example/x could not be used: only api.example.com may be reached here.
```

A narrowed access can be narrowed again and can never be widened.

:::why
A function that uploads a report needs one host, and a function that saves notes needs one folder. Narrowing puts that limit in the code where a reader sees it, and makes a mistake in the callee, such as a path built from user input, fail safely.
:::

## What a signature tells you

A function whose parameters are all data cannot tell the time, roll dice, read a file or print. For the same arguments it gives the same result, every time. Lidra uses this: `lidra check` does not run again the tests of functions that nothing has changed, and its summary line says how many were `unchanged`.

A function that is given an access can do whatever that access can. So can a function that is given a function value or a record of functions, because a function value keeps the access it was made with:

```lidra
fn by_email(net: system.Network) -> fn(Text) -> Text fails NetworkError {
  fn(body) { try net.post(address: "https://mail.example.com/send", body) }
}

fn deliver(send: fn(Text) -> Text fails NetworkError, order: Order) -> Text
  keeps by_function
{
  match send("{order.item} is on its way to {order.buyer}.") {
    _ => "Told {order.buyer}."
    NetworkError => "Could not reach {order.buyer}."
  }
}

fn main(terminal: system.Terminal, net: system.Network) {
  const send = by_email(net.only("mail.example.com"))
  terminal.print(deliver(send, order: Order(buyer: "Ann", item: "Tea")))
}
```

`deliver` has no `system.Network` parameter, yet calling `send` reaches the network. Its signature still tells the truth: it takes a function, and a function can do anything its maker allowed. The type of a function value does not show which access it holds.

:::why
If the type showed the access, a plain function could not stand in for the real one in a test. Here `deliver` is tested with `fn(_) { "ok" }`, which reaches nothing, and with the real `by_email` over a mock network.
:::

Two things lie outside what a signature promises: a library imported from another language, which is covered in [Access, crashes and unsafe](../interop/access-and-safety.md), and a `Queue` shared between tasks, covered in [Doing things at once](at-once.md).

## Access in tests

A test never touches the real world. Each access has a *mock* form that a test makes for itself:

```lidra
test {
  const files = system.Files.mock(["milk.txt": "Buy milk"])
  load(files, name: "milk") == "Buy milk"
}
test load(files: system.Files.mock([:]), name: "eggs") fails NoNote("eggs")
```

| Mock | Behaves as |
| --- | --- |
| `system.Terminal.mock(typed: ["2"])` | A terminal with those lines typed. `terminal.printed()` lists what was printed |
| `system.Files.mock(["a.txt": "hello"])` | A disk with those files. `full: true` makes every write fail |
| `system.Network.mock(["https://a.example": "hello"])` | A network where those addresses answer with that text and every other fails. `net.asked()` lists the requests |
| `system.Clock.mock()` | A clock that starts at noon on 1 January 2000, UTC, and moves only when the code waits |
| `system.Random.mock(seed: 1)` | The same numbers on every run |
| `system.Settings.mock(words: ["a"])` | Those command-line words and variables |
| `system.Programs.mock([...])` | Programs that give the listed results |

A mock is narrowed like the real thing. This test proves the rule of `notes.lid`:

```lidra
test stays_inside {
  const files = system.Files.mock([
    "secret.txt": "1234",
    "notes/milk.txt": "Buy milk",
  ])
  const notes = files.inside("notes")
  match notes.read_text("../secret.txt") {
    _ => false
    NoSuchFile => false
    FileError(why) => why == "it is outside the folder notes"
  }
}
```

Chance and time become repeatable:

```lidra
fn roll(random: system.Random) -> Int
  keeps fair
{
  random.whole(1 to 6) + random.whole(1 to 6)
}
test fair: for any seed in 1 to 50 {
  const sum = roll(system.Random.mock(seed))
  sum >= 2 and sum <= 12
}

fn line(random: system.Random, clock: system.Clock) -> Text {
  "Rolled {roll(random)} on {clock.today().to_text()}."
}
test line(
  random: system.Random.mock(seed: 1),
  clock: system.Clock.mock(),
) == "Rolled 8 on 2000-01-01."
```

```console
$ lidra run dice.lid
Rolled 2 on 2026-12-30.
```

A `typing` test runs `main` itself, and gives it a mock of every access it asks for: no files, no command-line words, a network that reaches no machine, and a fixed clock.

### Mocks exist only in tests

Code outside a test cannot make an access. This keeps the first line of `main` honest.

```lidra
fn run(terminal: system.Terminal) fails NoSuchFile, FileError {
  const files = system.Files.mock(["secret.txt": "1234"])
  terminal.print(try files.read_text("secret.txt"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
```

```text
probe.lid:4:17: only a test has mocks. Code is given its system.Files by whoever calls it
    const files = system.Files.mock(["secret.txt": "1234"])
                  ^
  module Probe: Read a secret.
```

[Stand-ins for files, clock and network](../testing/stand-ins.md) describes every mock in full.

## Access and actions

An [action](apps.md) of an app takes only data, so it cannot hold an access. Whatever an action needs from outside is fetched first, by the function that chooses the action, and passed in as a value: `done(number: n, on: clock.today())`. An action can then be replayed and undone, because it depends on nothing but its values and the state.

Saving an app's state needs `system.Files`, so it is done where the app is run, with the `save` argument of `terminal.run` or `screen.run`.

## What access does not cover

Access governs Lidra code. A library imported from another language is held to the access its import lists only when it runs sealed inside the program. A library in a helper process is trusted code. [What a package can do](../packages/security.md) explains the difference.

`lidra check` also prints where the program can run, which follows from what it reaches:

```text
native: yes. page: no, it has no Screen. wasm: no, it reaches the network.
```

[Where a program runs](../platforms/overview.md) explains that line.

:::why
In most languages any function, including one deep inside a dependency, can open a file or a socket. An agent reading a call cannot know what it might do without reading everything below it. With access handed over, the parameters answer that question, and tests need no special framework to keep code away from the real disk.
:::

## See also

- [Files, modules and imports](files-and-modules.md), the next page of the guide
- [Apps: state and actions](apps.md), for why actions take only data
- [Stand-ins for files, clock and network](../testing/stand-ins.md), for every mock form
- [Files](../library/files.md) and [Network](../library/network.md) in the standard library
- [What a package can do](../packages/security.md), for the access of imported libraries
- [Declarations](../reference/declarations.md), for the exact rules of `main`
