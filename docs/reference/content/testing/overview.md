---
title: Testing overview
summary: How Lidra's tests tie to rules, which forms of test there are, what stands in for the outside world, and which tests each command runs.
---

In Lidra a test is a declaration of the language, written with the keyword `test`. There is
no testing framework to install, no assertion library and no test runner to configure. The
`lidra` tool finds every test of a program, runs those that a change could affect, and
refuses to run or build a program while one of them fails.

Tests also carry intent. A test can name the rule or choice it proves, and Lidra checks the
whole chain: every rule has a test, and that test runs the code that says it `keeps` the
rule. This page gives the map. Each part has a page of its own.

## A program with its tests

A short test stands right under the code it tests. This is `bill.lid`:

```lidra
module Bill "Split a dinner bill so that nobody argues."
  rule adds_up "The shares add up to the bill, to the cent."
  rule fair "No two people pay more than one cent apart."

error NobodyPays "A bill needs at least one person."

fn split(cents: Int, people: Int) -> List<Int> fails NobodyPays
  keeps adds_up, fair
{
  if people < 1 { fail NobodyPays }
  const each = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 1 to people {
    shares = shares.add(if person <= extra { each + 1 } else { each })
  }
  shares
}
test adds_up: split(cents: 1000, people: 3).sum() == 1000
test fair: split(cents: 1000, people: 3) == [334, 333, 333]
test split(cents: 1000, people: 0) fails NobodyPays

fn shown(cents: Int) -> Text {
  const whole = cents.quotient(100)
  const part = cents.remainder(100)
  if part < 10 { "{whole}.0{part}" } else { "{whole}.{part}" }
}
test shown(334) == "3.34"
test shown(1005) == "10.05"

fn run(terminal: system.Terminal) fails NobodyPays {
  for share in try split(cents: 1000, people: 3) {
    terminal.print(shown(share))
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NobodyPays as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra check bill.lid
OK: 1 module, 4 functions, 5 tests (5 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

The first line counts what the file holds and says how many tests ran. The second line says
where the program can run, which [Where a program runs](../platforms/overview.md) explains.

Three things connect in this file:

| Line | Says |
| --- | --- |
| `rule adds_up "..."` | What must never break, in words |
| `keeps adds_up, fair` | Which code upholds the rule |
| `test adds_up: ...` | The proof, which runs that code |

A test with no name in front, such as `test shown(334) == "3.34"`, is an ordinary test. It
must pass, and it proves no rule.

## When a test fails

Change `"{whole}.0{part}"` to `"{whole},0{part}"` and check again:

```console
$ lidra check bill.lid
bill.lid:29:1: test failed
  test shown(1005) == "10.05"
  ^
  shown(1005) gave "10,05"
  expected "10.05"
  module Bill: Split a dinner bill so that nobody argues.
```

A failure gives the file, line and position, the test as written, the value the left side
gave and the value expected. It ends with the goal of the file. When the test proves a rule,
the rule's words come before the goal, so the message says what broke and not only where.
The command ends with exit status 1.

A program with a failing test does not run:

```console
$ lidra run bill.lid
bill.lid:29:1: test failed
  test shown(1005) == "10.05"
  ...
```

:::why
A failing test means that the program does not do what its own file says it does. Running
it anyway would only move the discovery further from its cause, which is costly for a
person and worse for an AI agent that does not know it broke something.
:::

## The forms of a test

| Form | Passes when | Page |
| --- | --- | --- |
| `test label(1) == "1 item"` | The condition is true | [Tests beside the code](short-tests.md) |
| `test one_item: label(1) == "1 item"` | The same, and it proves the rule or choice `one_item` | [Tests beside the code](short-tests.md#naming-the-rule-a-test-proves) |
| `test read_days("soon") fails BadLine("soon")` | The call gives back that error | [Tests beside the code](short-tests.md#expecting-an-error) |
| `test { ... }` | Every line in it that gives a `Bool` is true | [Tests beside the code](short-tests.md#a-test-of-several-lines) |
| `test after [more()] count == 1` | The condition on an app's state holds after the actions | [Tests beside the code](short-tests.md#testing-an-apps-actions-with-after) |
| `test typing ["more"] shows ["Count: 1"]` | A terminal app answers each typed line as shown | [Tests beside the code](short-tests.md#testing-a-terminal-app-with-typing) |
| `test doing [Press("More")] shows ["Count: 1"]` | The screen shows those lines after the steps | [Testing a screen](../screens/testing.md) |
| `test asking [add("Tea")] shows ["On it: Tea"]` | The program answers each call of an AI agent as shown | [Tests beside the code](short-tests.md#testing-tools-for-agents-with-asking) |
| `test for any cents: Int { ... }` | It holds for 100 made-up values | [Tests with made-up values](property-tests.md) |
| `test ... skipped "why" ...` | Never: it is checked, listed and not run | [Tests beside the code](short-tests.md#skipping-a-test) |

Long tests, with named steps, shared setup and mocks, live in a tests file beside the
program: `bill.tests.lid` for `bill.lid`. See [Tests files and long tests](tests-files.md).

The grammar and the static rules of every form are in
[Test declarations](../reference/tests.md).

## Nothing real is touched

A Lidra function reaches the world only through an access it was handed, such as `system.Files`,
`system.Clock` or `system.Network` (see [Access](../guide/access.md)). So a test hands it another one:

| To stand in for | Write | Page |
| --- | --- | --- |
| Files, clock, network, terminal, chance, settings, other programs | `system.Files.mock()`, `system.Clock.mock()` and the others | [Stand-ins](stand-ins.md) |
| A remote service | `mock Bank at "https://bank.example.com" { ... }` | [Mocks](mocks.md) |
| A library in another language | `mock Post for js "postbox" { ... }` and `swap js "postbox" with post` | [Mocks](mocks.md#a-library-in-another-language) |
| A function of your own | `swap price_today with fn() { 3.00 } "why"` | [Mocks](mocks.md#a-function-of-the-program) |
| What a real service says | `Recording(name: "bank", at: "https://...")` | [Recordings and saved results](recordings.md) |
| Plain test data | `Order.mock(id: "A-1")` | [Tests files](tests-files.md#ready-made-data) |

Because nothing real is touched, a test needs no cleanup, gives the same result every time,
and can be remembered once it has passed.

## Which tests a command runs

Lidra remembers each test that passed, under a fingerprint of the test, every function it
reaches and the version of Lidra. A test whose fingerprint is unchanged is not run again:
its result could not differ.

```console
$ lidra check bill.lid
OK: 1 module, 3 functions, 5 tests (unchanged)
native: yes. page: no, it has no Screen. wasm: yes.
```

After an edit to `shown`, only its two tests run. The three tests of `split` cannot be
affected:

```console
$ lidra check bill.lid
OK: 1 module, 3 functions, 5 tests (2 run, 3 unchanged)
native: yes. page: no, it has no Screen. wasm: yes.
```

| Command | Runs | Fails when |
| --- | --- | --- |
| `lidra check bill.lid` | The tests a change could affect | A test fails |
| `lidra test bill.lid` | The same | A test fails, a rule has no test, or no test of a rule runs the code that keeps it |
| `lidra check bill.lid --all`, `lidra test bill.lid --all` | Every test | As above |
| `lidra test bill.lid fair` | Tests of the rule or choice `fair`, or with those words on their first line | As `lidra test`, for the tests chosen |
| `lidra run bill.lid`, `lidra build bill.lid` | The tests a change could affect, then the program | A test fails |

The memory is a folder named `.lidra` beside the program. It is safe to delete: the tool
then runs the tests it cannot account for. A failing test is never remembered, so it runs
on every command until it passes. A fingerprint also covers what a test leans on: its
mocks, recordings, saved results and typings files.

```console
$ lidra test bill.lid fair
OK: 1 module, 3 functions, 5 tests (1 run, 4 left out)
```

`lidra check` reports a rule without a test, and does not fail:

```console
$ lidra check labels.lid
OK: 1 module, 2 functions, 1 test (1 run)
Not proved yet:
  rule one_item: One item is called an item, not items.
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra test labels.lid
labels.lid:2:8: rule one_item has no test
    rule one_item "One item is called an item, not items."
         ^
  module Labels: Say how many items a list holds, in words a person would use.
```

Use `check` while you write, and `test` before you say that the work is done.

## Options of lidra test

| Option | Effect | Page |
| --- | --- | --- |
| `--all` | Runs every test, also the remembered ones | This page |
| `--watch` | Runs again what each saved change affects, until stopped | Below |
| `--tries 100000` | Tries that many values for each `for any`, and other values each time | [Tests with made-up values](property-tests.md#trying-more-values) |
| `--race`, `--orders 100000`, `--order 3` | Tries more orders of a test's tasks, or one order | [Race tests](race-tests.md) |
| `--limit 60.seconds` | Lets a test run that long before it counts as stuck | [Timing code](speed.md#a-test-that-runs-too-long) |
| `--save receipt` | Writes that saved result anew | [Recordings and saved results](recordings.md#saved-results) |
| `--lines 90`, `--branches 80` | Fails when tests run less than that share of the code | [Coverage](coverage.md#a-bar-only-when-you-ask) |
| `--junit report.xml` | Writes a report that build servers read | Below |
| `--wasm` | Runs the tests as WebAssembly too, and says which differ | Below |

The full list is on the [lidra test](../tool/test.md) page.

### Watching

`lidra test bill.lid --watch` runs the tests, then waits. Each time a file in the program's
folder is saved, it runs what that change affects:

```console
$ lidra test bill.lid --watch
OK: 1 module, 3 functions, 5 tests (unchanged)
Watching for changes. Ctrl+C stops it.

bill.lid changed
bill.lid:29:1: test failed
  test shown(1005) == "10.05"
  ^
  shown(1005) gave "10,05"
  expected "10.05"
  module Bill: Split a dinner bill so that nobody argues.
Watching for changes. Ctrl+C stops it.

bill.lid changed
OK: 1 module, 3 functions, 5 tests (2 run, 3 unchanged)
Watching for changes. Ctrl+C stops it.
```

### A report for a build server

`--junit` writes the results in the JUnit XML format. Each test is a `testcase` named by its
first line, a failure holds the same message the terminal shows, and a skipped test is
marked as skipped with its reason.

```console
$ lidra test bill.lid --junit report.xml
OK: 1 module, 3 functions, 5 tests (unchanged)
```

```text
<?xml version="1.0" encoding="UTF-8"?>
<testsuites>
<testsuite name="bill.lid" tests="5" failures="0" errors="0" skipped="0">
<testcase name="test adds_up: split(cents: 1000, people: 3).sum() == 1000" classname="Bill" file="bill.lid" line="21"/>
<testcase name="test fair: split(cents: 1000, people: 3) == [334, 333, 333]" classname="Bill" file="bill.lid" line="22"/>
...
</testsuite>
</testsuites>
```

### The same tests as WebAssembly

`lidra test bill.lid --wasm` runs the tests natively first, then again as WebAssembly, and
reports each test whose result differs there with the note `this is only so as
WebAssembly: it passes in a native program`. It ends with a line that counts the tests that
gave the same result. A test that uses what WebAssembly does not have is counted on that
line and is not a failure. This needs the tools that build WebAssembly, which
[WebAssembly](../platforms/webassembly.md) lists.

## Whether the tests are enough

Passing tests say little when they check little. `lidra cover` answers three questions,
each harder than the one before:

1. Does every rule have a test? `lidra test` fails otherwise.
2. Did the tests run the code? `lidra cover bill.lid` lists what no test ran.
3. Would the tests notice if the code were wrong? `lidra cover bill.lid --break` changes one
   line at a time and lists each change that no test noticed.

See [Coverage and broken lines](coverage.md). `lidra intent bill.lid` shows the chain from
each rule to its code and its tests:

```console
$ lidra intent bill.lid
module Bill: Split a dinner bill so that nobody argues.
  rule adds_up: The shares add up to the bill, to the cent.
    kept by fn split
    proved by the test on line 19
  rule fair: No two people pay more than one cent apart.
    kept by fn split
    proved by the test on line 20
```

## See also

- Next: [Tests beside the code](short-tests.md)
- [Test declarations](../reference/tests.md), the grammar and rules of every form
- [Intent: goals, rules and choices](../guide/intent.md)
- [lidra test](../tool/test.md) and [lidra check](../tool/check.md)
- [Coverage and broken lines](coverage.md)
- [Testing a screen](../screens/testing.md)
