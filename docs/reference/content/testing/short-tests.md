---
title: Tests beside the code
summary: The one-line and short forms of test that stand in a program's own file, how each passes and fails, and how to skip a test or mark code untested.
---

A short test is a `test` declaration in the program's own file, usually on the line under
the function it tests. It needs no setup, no import and no name. This page covers every
form that can stand there. Tests with steps, mocks and shared setup go in a
[tests file](tests-files.md).

## A condition that must be true

The simplest test is the word `test` and a condition:

```lidra
module Labels "Say how many items a list holds, in words a person would use."
  rule one_item "One item is called an item, not items."

fn label(count: Int) -> Text
  keeps one_item
{
  if count == 1 { "1 item" } else { "{count} items" }
}
test label(0) == "0 items"
test one_item: label(1) == "1 item"

fn main(terminal: system.Terminal) { terminal.print(label(3)) }
```

```console
$ lidra check labels.lid
OK: 1 module, 2 functions, 2 tests (2 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

When the condition is a comparison, a failure shows both sides. With `"1 items"` in place
of `"1 item"` in the function:

```console
$ lidra check labels.lid
labels.lid:10:1: test failed
  test one_item: label(1) == "1 item"
  ^
  label(1) gave "1 items"
  expected "1 item"
  rule one_item: One item is called an item, not items.
  module Labels: Say how many items a list holds, in words a person would use.
```

The condition must give a `Bool`. The checker refuses anything else:

```console
$ lidra check labels.lid
labels.lid:10:6: a test needs something that holds or not, but this gives a Text
  test label(2)
       ^
  module Labels: Say how many items a list holds.
```

A test may call a function that can fail without `try`. An error the test did not expect
fails the test.

For a `Float`, compare with `near`, since two floating-point results are rarely equal to
the last digit:

```lidra
fn share(days: Float, of: Float) -> Float { days / of }
test share(days: 1, of: 3).near(other: 0.333, within: 0.001)
```

:::why
There is no `assert` and no matcher library such as `expect(x).to_be(y)`. A line that is
true or false already says what is claimed, so a second vocabulary would only be more to
learn and more to get wrong.
:::

## Naming the rule a test proves

A name and a colon after `test` say which rule or choice of the file the test
proves: `test one_item: label(1) == "1 item"`. The name must be a rule or choice that
exists:

```console
$ lidra check labels.lid
labels.lid:11:6: there is no rule or choice called plural
  test plural: label(2) == "2 items"
       ^
  module Labels: Say how many items a list holds.
```

Naming matters in three ways.

1. `lidra test` fails while a rule has no test.
2. A rule counts as proved only when one of its tests runs the code that `keeps` it. A
   test named for a rule that never reaches that code proves nothing, and `lidra test` says
   so. See [Coverage](coverage.md#a-rules-tests-must-run-its-code).
3. When the test fails, the message gives the rule's words, as in the failure above.

With the `one_item` test taken out:

```console
$ lidra test labels.lid
labels.lid:2:8: rule one_item has no test
    rule one_item "One item is called an item, not items."
         ^
  module Labels: Say how many items a list holds, in words a person would use.
```

Several tests may prove one rule. `lidra check` lists rules without a test under `Not
proved yet` and does not fail. `lidra run` warns and runs the program.

Rules and choices themselves are described in
[Intent: goals, rules and choices](../guide/intent.md).

## Expecting an error

`test call fails Error` passes when the call gives back that error. Write the error with
its values to require those too:

```lidra
module Days "Read how long a task takes, as a person types it."
  rule says_what "A line that is not understood is given back, so the person sees what was wrong."

error BadLine(line: Text) "Not a number of days: {line}"
error TooLong "A task takes at most 365 days."

fn read_days(line: Text) -> Int fails BadLine, TooLong
  keeps says_what
{
  const days = match Int(line.trimmed()) {
    n => n
    NotANumber => fail BadLine(line)
  }
  if days > 365 { fail TooLong }
  days
}
test read_days(" 12 ") == 12
test says_what: read_days("soon") fails BadLine("soon")
test read_days("400") fails TooLong

fn run(terminal: system.Terminal) fails BadLine, TooLong {
  const days = try read_days("12")
  terminal.print("{days} days")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadLine | TooLong as problem => system.exit(1, saying: problem.message)
  }
}
```

A failure says what happened in place of the error expected:

```console
$ lidra check days.lid
days.lid:18:1: test failed
  test says_what: read_days("soon") fails BadLine("later")
  ^
  read_days("soon") failed with BadLine("soon")
  expected BadLine("later")
  rule says_what: A line that is not understood is given back, so the person sees what was wrong.
  module Days: Read how long a task takes, as a person types it.
days.lid:19:1: test failed
  test read_days("40") fails TooLong
  ^
  read_days("40") gave 40
  expected it to fail with TooLong
  module Days: Read how long a task takes, as a person types it.
```

The checker knows which errors a call lists after `fails`, and refuses a test of an error
the call can never give:

```console
$ lidra check days.lid
days.lid:17:34: share(days: 1, of: 3) cannot fail with TooLong
  test share(days: 1, of: 3) fails TooLong
                                   ^
  module Days: Read how long a task takes, as a person types it.
```

`fails` belongs to a test of one line. Inside a test of several lines, match on the result
instead (an example is in [Mocks](mocks.md#trouble)):

```console
$ lidra check days.lid
days.lid:20:20: fails stands only in a test of one line
    read_days("400") fails TooLong
                     ^
  try: test read_days("400") fails TooLong
  module Days: Read how long a task takes, as a person types it.
```

## A test of several lines

`test { ... }` holds ordinary statements. Every line in it that gives a `Bool` is a check
and must be true. The first check that fails ends the test.

```lidra
test {
  const start = Tally(count: 5)
  show(start) == "Count: 5"
  show(Tally()) == "Count: 0"
}
```

The message points at the check that failed:

```console
$ lidra check tally.lid
tally.lid:42:3: test failed
    show(start) == "Count: 6"
    ^
  show(start) gave "Count: 5"
  expected "Count: 6"
  app Tally: Count things in the terminal, one line at a time.
```

A block test that proves a rule is written `test never_negative { ... }`, with no colon. A
test needs at least one check, and its last line must be one:

```console
$ lidra check labels.lid
labels.lid:14:1: nothing in this test holds or not, so it proves nothing
  test { const two = label(2) }
  ^
  module Labels: Say how many items a list holds.
labels.lid:15:8: the last line of a test holds or not, but this gives a Text
  test { label(2) }
         ^
  module Labels: Say how many items a list holds.
```

A block test in the program's own file may make stand-ins such as `system.Files.mock()`: see
[Stand-ins for files, clock and network](stand-ins.md). Steps, mocks of services, swaps and
`main.start` are for [tests files](tests-files.md).

## Testing an app's actions with after

An [app](../guide/apps.md) holds state that only its actions change. `test after [actions]
condition` runs the actions in order from the starting state, then checks a condition that
may use any state by its name.

The next four sections use this terminal app, `tally.lid`:

```lidra
app Tally "Count things in the terminal, one line at a time."
  rule never_negative "The count never goes below zero."
  rule says_so "A line that is not understood gets a message, and the count stays."
  state count: Int = 0

error NotUnderstood "Type: more, less or reset."

action more() { count += 1 }

action less()
  keeps never_negative
{
  if count > 0 { count -= 1 }
}

action reset() { count = 0 }

fn read(line: Text) -> Action fails NotUnderstood
  keeps says_so
{
  match line {
    "more" => more()
    "less" => less()
    "reset" => reset()
    _ => fail NotUnderstood
  }
}

fn show(tally: Tally) -> Text { "Count: {tally.count}" }

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test after [more(), more()] count == 2
test never_negative: after [more(), less(), less()] count == 0
test typing ["more", "more", "less"] shows ["Count: 1", "Count: 2", "Count: 1"]
test says_so: typing ["more", "fewer"] shows [
  "Count: 1",
  "Type: more, less or reset.",
]
test {
  const start = Tally(count: 5)
  show(start) == "Count: 5"
  show(Tally()) == "Count: 0"
}
```

```console
$ lidra check tally.lid
OK: 1 app, 3 functions, 3 actions, 5 tests (5 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

A failing `after` test shows the value the state had:

```console
$ lidra check tally.lid
tally.lid:34:1: test failed
  test never_negative: after [more(), less(), less()] count == 1
  ^
  after [more(), less(), less()] count gave 0
  expected 1
  rule never_negative: The count never goes below zero.
  app Tally: Count things in the terminal, one line at a time.
```

`after` needs a file that declares an `app`. In a file with a `module` the checker says
`after needs an app, and this file has a module`.

## Testing a terminal app with typing

`test typing [lines] shows [answers]` runs the program's real `main`, types each line, and
compares what the program shows after each one. The two lists have the same length: one
answer for each line.

```lidra
test typing ["more", "more", "less"] shows ["Count: 1", "Count: 2", "Count: 1"]
```

```console
$ lidra check tally.lid
tally.lid:35:1: test failed
  test typing ["more", "more", "less"] shows ["Count: 1", "Count: 2", "Count: 0"]
  ^
  after "less" it showed "Count: 1"
  expected "Count: 0"
  app Tally: Count things in the terminal, one line at a time.
```

An error that the app answers with is compared by its words, as in the `says_so` test
above. Lists of unequal length are refused before anything runs:

```console
$ lidra check tally.lid
tally.lid:35:1: typing has 3 lines, but shows has 2
  test typing ["more", "more", "less"] shows ["Count: 1", "Count: 2"]
  ^
  app Tally: Count things in the terminal, one line at a time.
```

In a `typing` test, `main` is given a mock of every access it asks for: no files, no
command-line words, no other machines, and a clock that moves only when every task waits.
So the test reaches nothing real. To give `main` a file to find or a service to call, start
it from a tests file with [`main.start`](tests-files.md#running-the-whole-program).

`typing` needs a `main` in the file. Without one the checker says `typing needs a main to
run`.

## Testing a screen with doing

`test doing [steps] shows [lines]` runs `main` with a mock screen, does each step as a
person would, and then looks for each line on the screen:

```lidra
app Clicker "Count presses on a screen."
  rule starts_empty "A fresh screen shows zero."
  state count: Int = 0

action more() { count += 1 }

view Front(clicker: Clicker)
  keeps starts_empty
{
  Page(title: "Clicker") {
    Words("Count: {clicker.count}")
    Button(label: "More", press: more())
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test starts_empty: doing [] shows ["Count: 0"]
test doing [Press("More"), Press("More")] shows ["Count: 2"]
```

A failure lists what the screen did show:

```console
$ lidra check clicker.lid
clicker.lid:19:1: test failed
  test doing [Press("More"), Press("More")] shows ["Count: 3"]
  ^
  Count: 3 is not on the screen
  it shows: "Clicker", "Count: 2", "More"
  app Clicker: Count presses on a screen.
```

`doing` needs a `main` that asks for a `system.Screen`. The steps (`Press`, `Type`, `Enter`,
`Back` and more) and everything else about screens are on
[Testing a screen](../screens/testing.md).

## Testing tools for agents with asking

A program can offer its actions and functions as tools to an AI agent (see
[Tools in your own app](../agents/app-tools.md)). `test asking [calls] shows [answers]` runs
`main`, sends each call as an agent would, and compares the words of each answer.

```lidra
app Pantry "Keep a shopping list that a person's AI app can add to."
  rule once "A thing is on the list once."
  state things: List<Text> = []

error AlreadyThere(name: Text) "{name} is on the list already."

action add(name: Text) fails AlreadyThere
  keeps once
{
  if things.contains(name) { fail AlreadyThere(name) }
  things = things.add(name)
}

fn show(pantry: Pantry) -> Text {
  const all = pantry.things.join(", ")
  "On it: {all}"
}

fn main(agents: system.Agents) {
  agents.run(
    tools: [Tool(do: add, why: "Put a thing on the shopping list.")],
    show,
  )
}

test once: asking [add("Tea"), add("Tea"), add("Milk")] shows [
  "On it: Tea",
  "Tea is on the list already.",
  "On it: Tea, Milk",
]
```

```console
$ lidra check pantry.lid
pantry.lid:26:1: test failed
  test once: asking [add("Tea"), add("Tea"), add("Milk")] shows [
  ^
  after "add(\"Milk\")" it showed "On it: Tea, Milk"
  expected "On it: Milk, Tea"
  rule once: A thing is on the list once.
  app Pantry: Keep a shopping list that a person's AI app can add to.
```

`asking` needs a `main` that asks for `system.Agents`. A call of something that is not offered as
a tool is answered as an agent would be answered, with a message that names the tools there
are, so a test can prove that a tool is absent.

## Made-up values with for any

`test for any name: Type { ... }` runs its block for 100 values that Lidra makes up from
the type, awkward ones included. `in` takes the values from a range or a list instead.

```lidra
test adds_up: for any cents in 0 to 100000, people in 1 to 12 {
  split(cents, people).sum() == cents
}
```

This form has a page of its own: [Tests with made-up values](property-tests.md).

## Skipping a test

`skipped "why"` after `test`, or after the rule's name, keeps a test in the file without
running it. The reason is required.

```lidra
test after [more(), more()] count == 2
test never_negative skipped "The floor moves to -10 next week.": after [
  less(),
] count == 0
test skipped "Waits for the new wording." { show(Tally()) == "Nothing yet" }
```

A skipped test is still checked, so it cannot rot. Every run lists it with its reason, and
its rule counts as having no test:

```console
$ lidra check tally.lid
OK: 1 app, 3 functions, 2 actions, 3 tests (1 run, 2 skipped)
Skipped:
  tally.lid:27  The floor moves to -10 next week.
  tally.lid:30  Waits for the new wording.
Not proved yet:
  rule never_negative: The count never goes below zero.
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra test tally.lid
tally.lid:2:8: rule never_negative has no test
    rule never_negative "The count never goes below zero."
         ^
  app Tally: Count things in the terminal, one line at a time.
```

:::why
A skipped test proves nothing, so Lidra does not let it stand in for proof. It is listed on
every run so that it is not forgotten. There is no mark that runs one test alone, such as
`only`: it gets left in, and the other tests go quiet. Choose tests on the command line
instead: `lidra test tally.lid never_negative`.
:::

## Code that no test can run

Some code cannot be tested: it rings a bell, or talks to a device. Say so with `untested
"why"` on a line under the function's first line, where `keeps` goes:

```lidra
fn chime(terminal: system.Terminal)
  untested "Only a person can hear the bell."
{
  terminal.print("\u{7}")
}
```

Such code leaves the coverage percentages, and `lidra cover` and `lidra intent` list it
with its reason:

```console
$ lidra cover tally.lid
...
Untested:
  tally.lid:13 fn chime: Only a person can hear the bell.
```

A function that keeps a rule cannot be `untested`, since the rule needs a test that runs
it:

```console
$ lidra check tickets.lid
tickets.lid:15:12: price keeps the rule cheaper_young, so a test has to run it
    untested "Too dull to test."
             ^
  rule cheaper_young: A child pays half, rounded down to a whole cent.
  module Tickets: Sell seats for one evening, and never more than there are.
```

`untested` comes last among the clauses of a function, and its reason cannot be empty.

## Where short tests stand

- A test is a declaration at the top level of a file, never inside a function. By
  convention it stands directly under the function it tests, and tests of the whole app
  (`after`, `typing`, `doing`, `asking`) stand at the end of the file.
- A test can use every name of its file, exported or not, and every name the file imports.
- A built program contains no tests and runs none.
- `lidra check` puts the file in Lidra's one layout as it checks, tests included. A long
  one-line test is wrapped, as the `says_so` test above shows.

## See also

- Next: [Stand-ins for files, clock and network](stand-ins.md)
- [Test declarations](../reference/tests.md), the grammar of every form
- [Tests files and long tests](tests-files.md)
- [Tests with made-up values](property-tests.md)
- [Testing a screen](../screens/testing.md)
- [Intent: goals, rules and choices](../guide/intent.md)
