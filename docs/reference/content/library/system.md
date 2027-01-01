---
title: Clock, random, environment and the rest
summary: What is in system, with the Clock, Random, Settings and Programs accesses and system.exit, Dice for repeatable chance, and the remaining names of the standard library.
---

This page covers the accesses that `main` can ask for besides the terminal, files and the network: the clock, chance, the program's settings and other programs. It also lists the few names of the standard library that belong to no other page.

An access is a value that lets code touch something outside the program. `main` asks for each one as an input and hands it on to the functions that need it, as [Access](../guide/access.md) describes. Code that was given no `system.Clock` cannot learn the time, and code that was given no `system.Random` gives the same answer every time. Every access has a mock form for tests, made with `Type.mock(...)`.

## What system holds

`system` is Lidra's own name for what lies outside a program. It needs no import. It holds the nine kinds of access and [`system.exit`](#systemexit), and `lidra guide system` lists them all. They are always written with `system.` before them, in every function (`ACCESS-001`).

`main` may take any of the nine as inputs, each at most once, in any order, and nothing else:

| Access | For | Described in |
| --- | --- | --- |
| `system.Terminal` | Printing and reading lines | [Terminal](terminal.md) |
| `system.Files` | Reading and saving files | [Files](files.md) |
| `system.Network` | Requests, lines and serving | [Network](network.md) |
| [`system.Clock`](#clock) | The time, zones, waiting and limits | This page |
| [`system.Random`](#random) | Chance | This page |
| [`system.Settings`](#settings) | Words after the command, environment variables, the system | This page |
| [`system.Programs`](#programs) | Starting other programs | This page |
| `system.Screen` | Views, buttons and pages | [Screens overview](../screens/overview.md) |
| `system.Agents` | Letting an AI app use this program | [Tools in your own app](../agents/app-tools.md) |

A value of another type, and the same access twice, are refused:

```text
two_mains.lid:3:43: main asks for what the program may touch, and an Int is not that
twice.lid:5:10: main already asks for a system.Terminal
```

Code that uses an access it was not given does not check, because the name is not there:

```console
$ lidra check no_access.lid
no_access.lid:3:22: nothing here is called clock
  fn stamp() -> Text { clock.now().to_text() }
                       ^
  module NoAccess: Show code that reaches for a clock it was not given.
```

## system.exit

```lidra
system.exit(code: Int, saying: Text = "")
```

Ends the whole program at once with an exit code from 0 to 125. The words of `saying` go to standard error first. Nothing after it runs, so it can stand where a value of any type is expected.

Any function can call it, and lists the code on its first line after `exits`. So does each function that calls that one, up to `main`:

```lidra
module Config "Read the settings of an app."

fn read_config(files: system.Files) -> Text exits 2 {
  match files.read_text("app.txt") {
    text => text
    NoSuchFile | FileError => {
      system.exit(2, saying: "There are no settings.")
    }
  }
}
test read_config(system.Files.mock(["app.txt": "dark"])) == "dark"
test read_config(system.Files.mock([:])) exits 2

fn main(terminal: system.Terminal, files: system.Files) exits 2 {
  terminal.print(read_config(files))
}
```

```console
$ lidra run config.lid
There are no settings.
$ echo $?
2
```

[The exits clause](../reference/declarations.md#the-exits-clause) has the rules of the list.

## How to read the signatures

Signatures and headings are shown as the library declares them in `core.lid`, where a kind of access has its bare name. In your code it is always `system.Clock`. `fn Clock.now() -> Time` is a method: with `clock: system.Clock` you write `clock.now()`. A signature without parentheses, such as `fn Settings.words -> List<Text>`, is read without them. The mock functions are declared with names such as `mock_clock` and are called as `system.Clock.mock(...)`. Only a test can call them:

```console
$ lidra check mock_outside.lid
mock_outside.lid:4:17: only a test has mocks. Code is given its system.Clock by whoever calls it
    const clock = system.Clock.mock()
                  ^
  module MockOutside: Show a mock outside a test.
```

## Summary

| Name | Kind | Does |
| --- | --- | --- |
| [`system.Clock`](#clock) | Access | `now`, `today`, `zone`, `zone_of`, `wait`, `within`, `system.Clock.mock` |
| [`TooSlow`](#tooslow), [`NoSuchZone`](time.md#nosuchzone) | Errors | From `within` and `zone_of` |
| [`system.Random`](#random) | Access | `whole`, `pick`, `shuffled`, `bytes`, `id`, `system.Random.mock` |
| [`Dice`](#dice), [`Roll`](#roll) | Types | Repeatable chance as plain data |
| [`system.Settings`](#settings) | Access | `words`, `variable`, `system`, `system.Settings.mock` |
| [`System`](#system) | Type | `Linux`, `Mac`, `Windows` or `Web` |
| [`system.Programs`](#programs) | Access | `run`, `start`, `only`, `system.Programs.mock` |
| [`Ran`](#ran), [`Running`](#running), [`Printed`](#printed) | Types | What a program gave, and a running one |
| [`ProgramError`](#programerror) | Error | A program could not be started |
| [The rest](#the-rest) | | `Any`, `WrongKind`, errors of other languages, and names for tests |

## Where it runs

| Access | Native | Web page | `.wasm` for the command line | Phone |
| --- | --- | --- | --- | --- |
| `system.Clock` | Yes | Yes | Yes | Yes |
| `system.Random` | Yes | Yes | Yes | Yes |
| `system.Settings` | Yes | Yes, with `system` being `Web` | Yes | Yes |
| `system.Programs` | Yes | No | No | No |

A program whose `main` takes a `system.Programs` is not built for a page, a `.wasm` file or a phone, and `lidra check` says so:

```console
$ lidra check setup.lid
OK: 1 module, 5 functions, 7 tests (7 run)
native: yes. page: no, it starts other programs (setup.lid:87) and 1 more. wasm: no, it starts other programs (setup.lid:87).
```

The examples are fragments of the programs `clocks.lid`, `chance.lid` and `setup.lid`.

## Clock

```lidra
export type Clock native
```

The access to time: the moment now, the person's zone, the rules of named zones, waiting, and limits on how long work may take. The types of time themselves, such as `Time`, `Date` and `Duration`, are plain data and are described in [Time and dates](time.md).

:::why
A function that is given only data must give the same answer every time. So the time now, and the rules of a time zone, which governments change, come only from a `system.Clock`.
:::

### Clock.now

```lidra
fn Clock.now() -> Time
```

Gives the moment now, a [`Time`](time.md#time).

### Clock.zone

```lidra
fn Clock.zone() -> Zone
```

Gives the [`Zone`](time.md#zone) of the person who runs the program, by the system's settings.

```lidra
fn greeting(clock: system.Clock) -> Text {
  const hour = clock.now().at(clock.zone()).time.hour
  if hour < 12 { "Good morning" } else { "Good afternoon" }
}
test greeting(system.Clock.mock()) == "Good afternoon"
test {
  const early = Time.read("2027-01-05T06:00:00Z")
  greeting(system.Clock.mock(now: early)) == "Good morning"
}
```

### Clock.today

```lidra
fn Clock.today() -> Date
```

Gives today's [`Date`](time.md#date) where the person is: `clock.now().at(clock.zone()).date`.

### Clock.zone_of

```lidra
fn Clock.zone_of(name: Text) -> Zone fails NoSuchZone
```

Gives the zone with that IANA name, such as `Europe/Paris`, with the system's current rules for it.

The rules are the system's own, which its updates keep right: the `zoneinfo` files on Linux and macOS, the system's ICU library on Windows, and the browser's own in a web page. They are read once, into the `Zone`.

Fails: `NoSuchZone(name)` when the system has no zone of that name.

```lidra
const paris = try clock.zone_of("Europe/Paris")
terminal.print(paris.name)
```

```text
Europe/Paris
```

### Clock.wait

```lidra
fn Clock.wait(time: Duration)
```

Waits for that long, then returns. Other tasks go on meanwhile. A task that is stopped while it waits ends its wait at once.

```lidra
const before = clock.now()
clock.wait(250.milliseconds)
const took = clock.now() - before
if took >= 250.milliseconds {
  terminal.print("Waited at least a quarter of a second.")
}
```

```text
Waited at least a quarter of a second.
```

With a mock clock nobody waits: the mock's time jumps ahead.

```lidra
fn slept(clock: system.Clock) -> Duration {
  const start = clock.now()
  clock.wait(3.hours)
  clock.now() - start
}
test slept(system.Clock.mock()) == 3.hours
```

### Clock.within

```lidra
fn Clock.within<R, E>(limit: Duration, do: fn() -> R fails E) -> R fails TooSlow, E
```

Runs a function with a limit on its time, and gives what the function gives.

When the function ends within the limit, `within` gives its value or gives back its error. When the limit runs out first, the function is stopped at its next turn of a loop, its next call or its next wait, its `with` blocks close, and `within` fails with `TooSlow`. What the function already did outside the program, such as sending a message, stays done.

Nothing in the library gives up by itself, so this is how every limit is written: around a network call, a program, or a computation.

Fails: `TooSlow`, and whatever the function can fail with.

```lidra
fn slow_answer(clock: system.Clock) -> Text {
  clock.wait(1.minutes)
  "done"
}

fn patient(clock: system.Clock, limit: Duration) -> Text {
  match clock.within(
    limit,
    do: fn() { slow_answer(clock) },
  ) {
    answer => answer
    TooSlow as problem => problem.message
  }
}
test patient(clock: system.Clock.mock(), limit: 2.minutes) == "done"
test patient(
  clock: system.Clock.mock(),
  limit: 5.seconds,
) == "It took longer than its limit."
```

In the real program, with a limit of a tenth of a second:

```lidra
terminal.print(patient(clock, limit: 100.milliseconds))
```

```text
It took longer than its limit.
```

### Clock.mock

```lidra
fn mock_clock(now: Time = Time(946728000), zone: Zone = Zone.utc) -> system.Clock
```

Gives a `system.Clock` for tests, called as `system.Clock.mock(...)`. It starts at the moment `now`, or at noon UTC on 1 January 2000, in the zone given, or in UTC. Its time moves only when every task waits, and then to the earliest time that any of them waits for (`TIME-032`, `TOG-041`). So a test of an hour's wait runs in no time and gives the same result on every run.

```lidra
test system.Clock.mock().now().to_text() == "2000-01-01T12:00:00Z"
test system.Clock.mock().today() == Date(year: 2000, month: 1, day: 1)
test system.Clock.mock().zone().name == "UTC"
test {
  const early = Time.read("2027-01-05T06:00:00Z")
  greeting(system.Clock.mock(
    now: early,
    zone: Zone.fixed(hours: 8),
  )) == "Good afternoon"
}
```

```console
$ lidra test clocks.lid
OK: 1 module, 6 functions, 9 tests (9 run)
```

### TooSlow

```lidra
export error TooSlow "It took longer than its limit."
```

Given by [`clock.within`](#clockwithin) when the limit runs out.

## Random

```lidra
export type Random native
```

The access to chance. All of it comes from the system's secure source, and every outcome is equally likely, so the same call is right for a game and for a secret key (`OUT-031`).

:::why
There is one kind of chance, the secure one. Where a language offers a quick kind and a secure kind, the quick one ends up guarding passwords.
:::

### Random.whole

```lidra
fn Random.whole(range: Range) -> Int
```

Gives a whole number from a range. `1 to 6` includes 6, and `0 until 6` does not. A range that holds nothing is a bug.

### Random.pick

```lidra
fn Random.pick<T>(from: List<T>) -> Option<T>
```

Gives one item of a list, and `None` for an empty list.

### Random.shuffled

```lidra
fn Random.shuffled<T>(list: List<T>) -> List<T>
```

Gives the list in a random order. The list itself does not change.

### Random.bytes

```lidra
fn Random.bytes(count: Int) -> Bytes
```

Gives that many random [`Bytes`](bytes.md), for a key or a token. A count below 0 is a bug.

### Random.id

```lidra
fn Random.id() -> Text
```

Gives a name that nobody else will make: a UUID of the random kind (version 4), 36 characters.

```console
$ lidra run new_id.lid
ad299b23-de85-42f8-95d5-e76d4b6e4a53
```

```lidra
fn main(terminal: system.Terminal, random: system.Random) {
  const roll = random.whole(1 to 6)
  if roll >= 1 and roll <= 6 { terminal.print("A roll from 1 to 6.") }
  terminal.print("{random.bytes(16).count} bytes")
  terminal.print("{random.id().characters.count} characters in an id")
  terminal.print("{random.shuffled([1, 2, 3, 4]).count} cards")
```

```text
A roll from 1 to 6.
16 bytes
36 characters in an id
4 cards
```

### Random.mock

```lidra
fn mock_random(seed: Int = 1) -> system.Random
```

Gives a `system.Random` for tests, called as `system.Random.mock(...)`. It gives the same numbers in every run, and other numbers for another seed.

```lidra
fn winner(random: system.Random, names: List<Text>) -> Text {
  random.pick(from: names) else "nobody"
}
test winner(random: system.Random.mock(), names: []) == "nobody"
test {
  const names = ["Ann", "Bo", "Cy"]
  winner(random: system.Random.mock(seed: 7), names) == winner(
    random: system.Random.mock(seed: 7),
    names,
  )
}
test system.Random.mock().shuffled([1, 2, 3]).sorted() == [1, 2, 3]
test system.Random.mock().bytes(16).count == 16
```

## Dice

```lidra
export type Dice { seed: Int }
```

Repeatable chance as plain data. A `Dice` needs no access: `Dice(seed: 7)` makes one, and the same seed gives the same numbers on every system (`OUT-032`).

It exists for code that cannot take an access. An [action](../guide/apps.md) of an app cannot, so a game that wants chance keeps a `Dice` in its state, or is given one number by the function that chooses the action. A `Dice` is not secure: whoever knows the seed knows every roll.

### Dice.rolled

```lidra
fn Dice.rolled(range: Range) -> Roll
```

Gives a [`Roll`](#roll): a number from the range, and the dice to use next. A `Dice` never changes, so rolling the same one again gives the same number. Use `roll.dice` for the next roll.

```lidra
fn rolls(dice: Dice, count: Int) -> List<Int> {
  var left = dice
  var made: List<Int> = []
  for _ in 0 until count {
    const roll = left.rolled(1 to 6)
    made = made.add(roll.number)
    left = roll.dice
  }
  made
}
```

```lidra
terminal.print(rolls(dice: Dice(seed: 7), count: 5).map(fn(n) { n.to_text() })
  .join(" "))
terminal.print("{Dice(seed: 7).rolled(1 to 6).dice.seed}")
```

```text
4 1 1 4 5
-7046029254386353124
```

### Roll

```lidra
export type Roll {
  number: Int
  dice: Dice
}
```

What `rolled` gives: the number, and the next dice.

## Settings

```lidra
export type Settings native
```

The access to what the program was started with: the words after its name, the environment variables, and the system it runs on.

### Settings.words

```lidra
fn Settings.words -> List<Text>
```

Gives the command-line words that follow the program's name, in order. Read without parentheses. With `lidra run file.lid one two`, the words are `one` and `two`. A word in quotes on the command line is one item.

### Settings.variable

```lidra
fn Settings.variable(name: Text) -> Option<Text>
```

Gives the text of an environment variable, and `None` when it is not set.

### Settings.system

```lidra
fn Settings.system -> System
```

Gives the [`System`](#system) that the program runs on. Read without parentheses. Lidra programs give the same results on every system, so this is for the few things that differ on purpose.

```lidra
fn greeting(settings: system.Settings) -> Text {
  const name = settings.words.first() else settings.variable(
    "USER_NAME",
  ) else "you"
  "Hello, {name}."
}
test greeting(system.Settings.mock(words: ["Ann"])) == "Hello, Ann."
test greeting(system.Settings.mock(variables: [
  "USER_NAME": "Bo",
])) == "Hello, Bo."
test greeting(system.Settings.mock()) == "Hello, you."
```

```lidra
terminal.print(greeting(settings))
terminal.print("{settings.words.count} words")
if settings.variable("NO_SUCH_VARIABLE") is None {
  terminal.print("NO_SUCH_VARIABLE is not set")
}
if settings.system is Linux { terminal.print("on Linux") }
```

```console
$ USER_NAME=Cy lidra run setup.lid
Hello, Cy.
0 words
NO_SUCH_VARIABLE is not set
on Linux
...
$ lidra run setup.lid Ann "two words"
Hello, Ann.
2 words
...
```

### Settings.mock

```lidra
fn mock_settings(words: List<Text> = [], variables: Map<Text, Text> = [:], system: System = Linux) -> system.Settings
```

Gives a `system.Settings` for tests, called as `system.Settings.mock(...)`, with the words, variables and system given.

```lidra
fn line_end(settings: system.Settings) -> Text {
  match settings.system {
    Windows => "\r\n"
    Linux | Mac | Web => "\n"
  }
}
test line_end(system.Settings.mock(system: Windows)) == "\r\n"
test line_end(system.Settings.mock()) == "\n"
```

### System

```lidra
export type System = Linux | Mac | Windows | Web
```

The system a program runs on. `Web` is a program in a browser.

## Programs

```lidra
export type Programs native
```

The access to other programs on the machine.

A program is started with its name and its words. The words go to the program one by one, and no shell reads them, so a file named `; rm` is only a name. On Windows, where a program receives one line of text, Lidra quotes it so that each word arrives as given.

Runs on: native programs only.

:::why
A line for a shell would give a file's name the power to run things. A name and a list of words cannot.
:::

### Programs.run

```lidra
fn Programs.run(name: Text, words: List<Text> = [], typed: Text = "") -> Ran fails ProgramError
```

Runs a program to its end and gives a [`Ran`](#ran): its exit code, what it printed, and what it wrote to standard error. `typed` is given to the program as its input.

A program that ends with another code than 0 is not an error, since many programs use the code as an answer. Look at `ran.code`.

Fails: `ProgramError(name, why)` when the program cannot be started, or when its output is not text (`OUT-040`).

```lidra
const said = try programs.run(name: "echo", words: ["a b", "; ls"])
terminal.print(said.printed.trimmed())
const counted = try programs.run(
  name: "wc",
  words: ["-w"],
  typed: "one two three",
)
terminal.print(counted.printed.trimmed())
const failed = try programs.run(name: "ls", words: ["/no/such/folder"])
terminal.print("{failed.code}")
terminal.print(failed.complained.trimmed())
match programs.run("no-such-program") {
  ran => terminal.print("{ran.code}")
  ProgramError as problem => terminal.print(problem.message)
}
```

```text
a b ; ls
3
2
ls: cannot access '/no/such/folder': No such file or directory
no-such-program could not be run: there is no such program.
```

### Programs.start

```lidra
fn system.Programs.start(name: Text, words: List<Text> = []) -> Running fails ProgramError
```

Starts a program and gives a [`Running`](#running) one, whose lines can be read as they come. A running program must be ended, so only a `with` can name it, and the `with` ends the program when its block is left (`OUT-041`).

Fails: `ProgramError(name, why)` when the program cannot be started.

```lidra
try with running = programs.start(
  name: "sh",
  words: ["-c", "echo one; sleep 1; echo two"],
) {
  for line in try running.lines() { terminal.print("it printed {line}") }
}
```

```text
it printed one
it printed two
```

### Programs.only

```lidra
fn Programs.only(name: Text) -> system.Programs
```

Gives the same access for one program alone. Starting any other program with it fails with `ProgramError` (`OUT-042`).

```lidra
const only_echo = programs.only("echo")
match only_echo.run("ls") {
  ran => terminal.print(ran.printed)
  ProgramError as problem => terminal.print(problem.message)
}
```

```text
ls could not be run: only echo may be run here.
```

### Programs.mock

```lidra
fn mock_programs(answers: Map<Text, Ran> = [:]) -> system.Programs
```

Gives a `system.Programs` for tests, called as `system.Programs.mock(...)`, that starts nothing. `answers` maps a command, written as the name and its words with a space between, to the `Ran` it gives. A command that is not listed fails with `ProgramError`.

```lidra
fn branch(programs: system.Programs) -> Text fails ProgramError {
  const ran = try programs.run(name: "git", words: ["branch", "--show-current"])
  if ran.code == 0 { ran.printed.trimmed() } else { ran.complained.trimmed() }
}
test {
  const programs = system.Programs.mock([
    "git branch --show-current": Ran(
      code: 0,
      printed: "main\n",
      complained: "",
    ),
  ])
  branch(programs) == "main"
}
test branch(system.Programs.mock()) fails ProgramError(
  name: "git",
  why: "this mock Programs has no answer for git branch --show-current",
)
```

### Ran

```lidra
export type Ran {
  code: Int
  printed: Text
  complained: Text
}
```

What a program gave when it ended: its exit code, its standard output and its standard error. It is plain data.

### Running

```lidra
export type Running native
```

A program that is running, from [`programs.start`](#programsstart). The `with` that started it ends it.

### Running.lines

```lidra
fn Running.lines() -> Printed
```

Gives the lines that the program prints, as they come, for a `for` to go through. The loop ends when the program ends its output. Going through them can fail with `ProgramError`, so the `for` says `try`.

### Printed

```lidra
export type Printed native
```

What `running.lines()` gives. It has no functions of its own: a `for` goes through it and gets each line as a `Text`.

### ProgramError

```lidra
export error ProgramError(name: Text, why: Text) "{name} could not be run: {why}."
```

A program could not be started, was not allowed here, or printed what is not text.

## The rest

These exported names of `core.lid` belong to other parts of Lidra. Each is listed with its declaration and the page that describes its use.

### Any and WrongKind

```lidra
export type Any { it: Held }
fn Any..read<T: Data>(value: Any) -> T fails WrongKind
export error WrongKind(at: Text, why: Text) "{at}: {why}"
```

An `Any` is a value from a library of another language whose type its typings could not say. `Any.read(value)` reads it into the type that the place asks for, and fails with `WrongKind` when the value is not of that kind, with `at` and `why` as in [`BadJson`](json.md#badjson). See [How types cross over](../interop/types.md).

### Errors of other languages

```lidra
export error PythonError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error JavaError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error JSError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error RustError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error GoError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error CError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
```

What a call into a library of another language fails with when the library throws or gives back an error. `library` is the library's name, `name` and `code` the error's own name and code where it has them, `said` its message, and `trace` where it came from in that language. See [Access, crashes and unsafe](../interop/access-and-safety.md).

### Names for tests

```lidra
export type Trouble = Fine | Slow(by: Duration) | Broken | Down | Silent | AnswerLost
export type Recording { it: Service }
export type Program native
export fn saved(name: Text) -> Text
```

| Name | Is | Described in |
| --- | --- | --- |
| `Trouble` | How a mock service behaves: well, slowly, broken, down, silent, or with its answer lost | [Mocks](../testing/mocks.md) |
| `Recording` | What a real service said, kept in a file and played back | [Recordings and saved results](../testing/recordings.md) |
| `Program` | The whole program started by `main.start(...)` in a tests file, with `do`, `shows`, `read`, `ask`, `ended` and `close` | [Tests files and long tests](../testing/tests-files.md) |
| `saved(name)` | A long result kept in a file, for `receipt(order) == saved("receipt")` | [Recordings and saved results](../testing/recordings.md) |

## See also

- [Access: what a program can reach](../guide/access.md): how `main` hands each access on
- [Time and dates](time.md): the values that a `system.Clock` gives
- [Queue, Locked, Pool and Ref](tasks.md): the library types for tasks
- [Doing things at once](../guide/at-once.md): tasks, which `wait` and `within` work with
- [Stand-ins for files, clock and network](../testing/stand-ins.md): mocks in tests
- [Where a program runs](../platforms/overview.md): what each place offers
