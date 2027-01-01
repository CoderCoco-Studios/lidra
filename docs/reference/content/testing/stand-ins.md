---
title: Stand-ins for files, clock and network
summary: How a test hands code a mock Files, Clock, Network, Terminal, Random, Settings or Programs, so that it reaches nothing real and gives the same result every time.
---

Lidra code cannot open a file, read the time or call another machine by itself. It needs an
*access*: a value such as `system.Files`, `system.Clock` or `system.Network` that `main` receives from the system
and hands on (see [Access](../guide/access.md)). A test uses that to its advantage. It makes
a *stand-in*, a mock form of the access that lives in memory, and hands it to the code in
place of the real one.

A stand-in is made with `mock` on the access type: `system.Files.mock()`. This page covers the
seven that the standard library has. Stand-ins for a remote service that remembers, or for
a library in another language, are [mocks](mocks.md) that you write yourself.

## A first example

This program keeps a dated journal in a file. Its function `add` takes the two accesses it
needs:

```lidra
module Journal "Keep a dated line a day in a file, and never lose one."
  rule dated "Every line starts with the day it was written."
  rule kept "Earlier lines stay when a new one is added."
  rule says_full "When the disk is full, the person is told and nothing is half written."

error NotSaved(why: Text) "The line was not saved: {why}"

fn add(files: system.Files, clock: system.Clock, line: Text) fails NotSaved
  keeps dated, kept, says_full
{
  const before = match files.read_text("journal.txt") {
    text => text
    NoSuchFile => ""
    FileError as problem => fail NotSaved(problem.why)
  }
  const dated = "{clock.today().to_text()} {line}\n"
  match files.write_text(name: "journal.txt", text: "{before}{dated}") {
    FileError as problem => fail NotSaved(problem.why)
  }
}

test dated {
  const files = system.Files.mock()
  const clock = system.Clock.mock()
  add(files, clock, line: "Planted beans.")
  files.read_text("journal.txt") == "2000-01-01 Planted beans.\n"
}

test kept {
  const files = system.Files.mock(["journal.txt": "1999-12-31 Bought seeds.\n"])
  const clock = system.Clock.mock(now: Time.read("2027-03-04T09:00:00Z"))
  add(files, clock, line: "Planted beans.")
  files.read_text("journal.txt").lines() == [
    "1999-12-31 Bought seeds.",
    "2027-03-04 Planted beans.",
  ]
}

test says_full: add(
  files: system.Files.mock(full: true),
  clock: system.Clock.mock(),
  line: "Planted beans.",
) fails NotSaved

fn run(terminal: system.Terminal, files: system.Files, clock: system.Clock)
  fails NotSaved
{
  try add(files, clock, line: "Planted beans.")
  terminal.print("Saved.")
}

fn main(terminal: system.Terminal, files: system.Files, clock: system.Clock)
  exits 1
{
  match run(terminal, files, clock) {
    NotSaved as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra check journal.lid
OK: 1 module, 3 functions, 3 tests (3 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

The three tests show the pattern:

1. Make the stand-ins, empty or holding what the test needs.
2. Hand them to the code under test.
3. Ask the stand-in afterwards what it holds, with the same functions the program uses.

No file named `journal.txt` is written anywhere, and the tests give the same result on
every machine and every day, because the mock clock starts at a fixed moment.

:::why
Most languages reach files and the clock through global functions, so tests need a library
that patches those functions, and a mistake in the patching touches the real disk. In Lidra
the access is an ordinary parameter. A function's first line shows everything it can reach,
and a test swaps it by passing another argument.
:::

## The stand-ins

| Access | Stand-in | Starts as |
| --- | --- | --- |
| `system.Files` | `system.Files.mock(files, full:)` | No files, or those in the map of names to texts. `full: true` fails every write as a full disk does |
| `system.Clock` | `system.Clock.mock(now:, zone:)` | Noon UTC on 1 January 2000, in UTC |
| `system.Network` | `system.Network.mock(answers, never_answers:, by:, services:)` | Nothing answers anywhere |
| `system.Terminal` | `system.Terminal.mock(typed:)` | Nothing typed |
| `system.Random` | `system.Random.mock(seed:)` | Seed 1 |
| `system.Settings` | `system.Settings.mock(words:, variables:, system:)` | No command-line words, no environment variables, `Linux` |
| `system.Programs` | `system.Programs.mock(answers)` | No program can be started |

`system.Screen` and `system.Agents` have stand-ins too. A `doing` or `asking` test makes them for you:
see [Testing a screen](../screens/testing.md) and
[Tests beside the code](short-tests.md#testing-tools-for-agents-with-asking).

Every argument has a default, so `system.Files.mock()` and `system.Clock.mock()` are whole calls.

## Files

`system.Files.mock()` is an empty disk in memory. `system.Files.mock(["journal.txt": "..."])` starts with
the files in the map, each name with its text. Everything the program does through `system.Files`
works on it: reading, writing, listing and the rest of [Files](../library/files.md).

`system.Files.mock(full: true)` is a disk with no room. Every write fails with `FileError`, which
is how the `says_full` test above proves that the program reports it.

Two parts of a program that are handed the same mock see the same files. That is how a
test in a tests file closes a program and starts it again to prove that nothing was lost:
see [Running the whole program](tests-files.md#running-the-whole-program).

## Clock

A mock clock does not tick. It moves only when the code waits, and then at once:

```lidra
fn nap(clock: system.Clock) -> Duration {
  const before = clock.now()
  clock.wait(8.hours)
  clock.now() - before
}

test {
  const clock = system.Clock.mock(
    now: Time.read("2027-03-04T22:00:00Z"),
    zone: Zone.fixed(hours: 2),
  )
  nap(clock) == 8.hours
  clock.today() == Date(year: 2027, month: 3, day: 5)
}
```

This test takes a fraction of a second, not eight hours. When several tasks run, mock time
moves only once every task waits. So code with timeouts and retries behaves the same way in
every run.

`now` sets the starting moment and `zone` the zone that `clock.today()` and `clock.zone()`
use. See [Time and dates](../library/time.md).

## Network

`system.Network.mock()` answers nothing: every request fails with `NetworkError`, whose `why` is
`nothing answers there`. Its arguments say what does answer.

| Argument | Type | Effect |
| --- | --- | --- |
| first, `answers` | `Map<Text, Text>` | Each address listed answers with its text and status 200 |
| `never_answers` | `List<Text>` | A request to one of these addresses waits for ever |
| `by` | `fn(Request) -> Answer` | Answers every address that is not listed |
| `services` | `List<Service>` | Mock services and recordings, each answering under its own address: see [Mocks](mocks.md) |

This program asks a weather service, and gives up after five seconds:

```lidra
module Forecast "Tell a person whether to take an umbrella."
  rule patient "A weather service that takes more than five seconds counts as no answer."
  rule honest "With no answer, the person is told so, and never given a guess."

const service = "https://weather.example.com/today"

fn advice(net: system.Network, clock: system.Clock) -> Text
  keeps patient, honest
{
  match clock.within(limit: 5.seconds, do: fn() { try net.get(service) }) {
    "rain" => "Take an umbrella."
    _ => "Leave it at home."
    TooSlow => "The forecast took too long."
    NetworkError => "The forecast could not be reached."
  }
}

test advice(
  net: system.Network.mock([service: "rain"]),
  clock: system.Clock.mock(),
) == "Take an umbrella."
test advice(
  net: system.Network.mock([service: "sun"]),
  clock: system.Clock.mock(),
) == "Leave it at home."
test honest: advice(
  net: system.Network.mock(),
  clock: system.Clock.mock(),
) == "The forecast could not be reached."

test patient {
  const net = system.Network.mock(never_answers: [service])
  const clock = system.Clock.mock()
  const before = clock.now()
  advice(net, clock) == "The forecast took too long."
  clock.now() - before == 5.seconds
  net.asked().count == 1
}

fn main(terminal: system.Terminal, net: system.Network, clock: system.Clock) {
  terminal.print(advice(net, clock))
}
```

The `patient` test shows the network and the clock working together. The address never
answers, so the task waits, so mock time moves to the five-second limit, and
`clock.within` fails with `TooSlow`. The test proves a timeout without waiting for one.

`net.asked()` lists every `Request` the mock was sent, in order, so a test can check what
the program asked for:

```lidra
fn echo(request: Request) -> Answer {
  if request.path == "/missing" { return Answer.none() }
  Answer.text("You asked for {request.path}")
}

test {
  const net = system.Network.mock(
    ["https://a.example.com/fixed": "always this"],
    by: echo,
  )
  net.get("https://a.example.com/fixed") == "always this"
  net.get("https://b.example.com/anything") == "You asked for /anything"
  net.asked().map(fn(request) { request.address }) == [
    "https://a.example.com/fixed",
    "https://b.example.com/anything",
  ]
}

test system.Network.mock()
  .get("https://nowhere.example.com") fails NetworkError(
  address: "https://nowhere.example.com",
  status: None,
  why: "nothing answers there",
)
```

Prefer a check of what came of a request to a check of how it was made. When the other
side has state worth checking, such as a bank that must take the money once, write a
[mock service](mocks.md) and read its state.

## Terminal

`system.Terminal.mock(typed: [...])` holds the lines a person will type, which `terminal.ask`
takes in order. Afterwards `printed()` gives what went to standard
output and `complained()` what went to standard error, each as a list of lines.

```lidra
fn play(
  terminal: system.Terminal,
  random: system.Random,
  settings: system.Settings,
) {
  terminal.print(greeting(settings))
  match terminal.ask("Roll? ") {
    Some("yes") => terminal.print("You rolled {roll(random)}.")
    _ => terminal.complain("Maybe later.")
  }
}

test {
  const terminal = system.Terminal.mock(typed: ["yes"])
  play(terminal, random: system.Random.mock(), settings: system.Settings.mock())
  terminal.printed() == ["Hello, stranger.", "Roll? ", "You rolled 6."]
  terminal.complained() == []
}

test {
  const terminal = system.Terminal.mock()
  play(terminal, random: system.Random.mock(), settings: system.Settings.mock())
  terminal.complained() == ["Maybe later."]
}
```

With nothing typed, `ask` gives `None`, as it does when input has ended. A whole terminal
app is tested more directly with [`typing`](short-tests.md#testing-a-terminal-app-with-typing).

## Random

`system.Random.mock(seed: 7)` gives the same numbers in every run. Two mocks with
the same seed give the same row of numbers:

```lidra
fn roll(random: system.Random) -> Int
  keeps in_range
{
  random.whole(1 to 6)
}

test in_range {
  const random = system.Random.mock(seed: 7)
  const rolls = [roll(random), roll(random), roll(random)]
  rolls.all(fn(n) { n >= 1 and n <= 6 })
  const again = system.Random.mock(seed: 7)
  rolls == [roll(again), roll(again), roll(again)]
}
```

A test that expects one particular number depends on the seed, and its failure shows the
number that came:

```console
$ lidra check dice.lid
dice.lid:61:3: test failed
    terminal.printed() == ["Hello, stranger.", "Roll? ", "You rolled 3."]
    ^
  terminal.printed() gave ["Hello, stranger.", "Roll? ", "You rolled 6."]
  expected ["Hello, stranger.", "Roll? ", "You rolled 3."]
  module Dice: Roll for a turn, and greet the player by name.
```

To test a property of every roll and not one roll, use
[`for any`](property-tests.md).

## Settings

`system.Settings.mock(words:, variables:, system:)` stands in for the command line and the
environment:

```lidra
fn greeting(settings: system.Settings) -> Text {
  const name = settings.variable("PLAYER") else "stranger"
  match settings.words {
    ["--loud"] => "HELLO, {name.uppercase()}!"
    _ => "Hello, {name}."
  }
}

test greeting(system.Settings.mock()) == "Hello, stranger."
test greeting(system.Settings.mock(
  words: ["--loud"],
  variables: ["PLAYER": "Ann"],
)) == "HELLO, ANN!"
```

`system` takes `Linux`, `Mac`, `Windows` or `Web`, so one machine can test what the
program does on each.

## Programs

`system.Programs.mock(answers)` takes a map from a command line, the program's name and its words
joined by spaces, to the `Ran` it gives. Any other program cannot be started, which is a
`ProgramError`.

```lidra
fn version(programs: system.Programs) -> Text {
  match programs.run("git", words: ["--version"]) {
    ran => ran.printed.trimmed()
    ProgramError => "no git here"
  }
}

test {
  const programs = system.Programs.mock([
    "git --version": Ran(
      code: 0,
      printed: "git version 2.43.0\n",
      complained: "",
    ),
  ])
  version(programs) == "git version 2.43.0"
  version(system.Programs.mock()) == "no git here"
}
```

## Only tests make stand-ins

A stand-in made in ordinary code would let a program pretend to have saved a file. The
checker refuses it:

```console
$ lidra check hello.lid
hello.lid:4:17: only a test has mocks. Code is given its system.Files by whoever calls it
    const files = system.Files.mock()
                  ^
  module Hello: Greet someone.
```

Stand-ins work in every test: a short test in the program's own file, a test in a
[tests file](tests-files.md) and a `test fn`.

## The whole program on stand-ins

Three forms of test run the real `main`, and give it a stand-in for every access it asks
for:

| Form | `main` gets |
| --- | --- |
| `test typing [...] shows [...]` | A mock of every access. No files, no words, no network |
| `test doing [...] shows [...]`, `test asking [...] shows [...]` | The same, with a mock `system.Screen` or `system.Agents` |
| `main.start(files, net: ...)` in a tests file | The stand-ins you name, and an empty mock for each other access |

`main.start` is the one to use when the program must find a file or a service:
see [Tests files and long tests](tests-files.md#running-the-whole-program).

## See also

- Next: [Tests files and long tests](tests-files.md)
- [Mocks](mocks.md), for services and libraries that remember
- [Recordings and saved results](recordings.md), to hold a stand-in to the real service
- [Access: what a program can reach](../guide/access.md)
- [Files](../library/files.md), [Network](../library/network.md) and [Time and dates](../library/time.md)
- [Clock, random, environment and the rest](../library/system.md)
