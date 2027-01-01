---
title: lidra test
summary: Reference for lidra test, which runs a program's tests, fails when a rule has no test, and takes the options that choose, repeat and report tests.
---

## Synopsis

```console
$ lidra test <file>.lid [<words>...] [--all] [--watch] [--race] [--orders <n>] [--order <n>]
             [--tries <n>] [--seed <n>] [--limit <time>] [--save <name>] [--junit <file>]
             [--lines <share>] [--branches <share>] [--wasm]
```

## Description

`lidra test` checks the program as [`lidra check`](check.md) does, runs the tests that a change could affect, and then asks one more question: is every rule proved? It fails when:

- a test fails;
- a rule has no test named for it;
- a rule has tests, and none of them runs the code that says it `keeps` the rule.

A choice without a test is listed and does not fail the command. `lidra test` does not rewrite files and does not print the line that says where the program can run.

This is the command to finish with. The pages under [Testing](../testing/overview.md) teach how to write tests and what each option is for. This page is the reference for the command itself.

### Which tests run

Lidra remembers each test that passed, in the `.lidra` folder, under a fingerprint of the test and of everything it reaches. A test whose fingerprint is unchanged is counted as passed and is not run. The summary says how many ran:

| In brackets | Meaning |
| --- | --- |
| `(6 run)` | Every test ran |
| `(unchanged)` | No test ran: all are remembered |
| `(2 run, 4 unchanged)` | Two were affected by the change |
| `(1 run, 5 left out)` | Words after the file chose one test |

A failing test is never remembered. See [Which tests a command runs](../testing/overview.md#which-tests-a-command-runs).

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | A file of the program. Required. The file of tests beside it, `<file>.tests.lid`, is read with it and is never named itself |
| `<words>...` | Runs only the tests of the rule or choice with that name, or the tests with those words on their first line. Several words are joined with one space. With words, a rule without a test is not a failure |

The file's name comes before or after the options. The first word that is not an option and not an option's value is the file, and the others are the words.

## Options

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--all` | None | Off | Runs every test, also the remembered ones |
| `--watch` | None | Off | Runs the tests, then runs again what each saved change affects, until stopped with Ctrl+C. It watches every file in the program's folder and below, apart from hidden files and `node_modules`. See [Watching](../testing/overview.md#watching) |
| `--tries` | A number | 100 | Tries that many values for each `for any`, and other values each time. See [Trying more values](../testing/property-tests.md#trying-more-values) |
| `--seed` | A number | Fixed | Starts the made-up values of each `for any` from this number. A failing `for any` prints the seed that repeats it. See [The same values every time](../testing/property-tests.md#the-same-values-every-time) |
| `--race` | None | Off | Tries 10,000 new orders of each test's tasks, and watches libraries for data races. See [More orders with --race](../testing/race-tests.md#more-orders-with---race) |
| `--orders` | A number | 100, or 10,000 with `--race` | How many orders of a test's tasks to try |
| `--order` | A number | All | Tries only that order of a test's tasks. A test that fails in one order prints the number that repeats it. See [Repeating one order](../testing/race-tests.md#repeating-one-order) |
| `--limit` | A time: `60.seconds`, `2.minutes`, or a number of seconds | `10.seconds` | Lets a test run that long before it counts as stuck. From 1 second to 1 day. See [A test that runs too long](../testing/speed.md#a-test-that-runs-too-long) |
| `--save` | The name of a saved result | None | Writes `saved/<name>.txt` anew from the tests that compare with `saved("<name>")`, and runs no other test. See [Saved results](../testing/recordings.md#saved-results) |
| `--junit` | A file name | None | Writes the results in the JUnit XML format, which build servers read. See [A report for a build server](../testing/overview.md#a-report-for-a-build-server) |
| `--lines` | A share from 0 to 100, with or without `%` | None | Fails if the tests run less than that share of the lines. See [A bar only when you ask](../testing/coverage.md#a-bar-only-when-you-ask) |
| `--branches` | A share from 0 to 100, with or without `%` | None | The same for branches: each way that a line can go |
| `--wasm` | None | Off | Runs the tests as WebAssembly too, and says which give another result there. See [The same tests as WebAssembly](../testing/overview.md#the-same-tests-as-webassembly) |

A number may be written with `_` between its digits: `--tries 100_000`.

Some options do not go together:

- `--lines` and `--branches` ask about all tests, so no words may stand beside them.
- `--save` makes the command write the saved result and end. Nothing else is tested in that run.

`--seed` is not in the list that `lidra` prints, and works as described here.

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| `<file>.lid`, the files it imports, and each `<name>.tests.lid` | Yes | Never |
| The project file, `packages.lock`, `typings/*.types.lid` | Yes | Never |
| `recordings/<name>.json` | By tests that make that `Recording` | Never. Only [`lidra record`](speed-record.md) writes it |
| `saved/<name>.txt` | By tests that call `saved("<name>")` | With `--save <name>` |
| The file named after `--junit` | No | Yes, also when tests fail |
| `.lidra/<file>.passed` | Yes | The tests that passed |
| `.lidra/saw` | No | What the tests saw libraries give back, when the program imports libraries. [`lidra typings`](other-commands.md#lidra-typings) reads it |

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | No problem, every test that ran passed, and every rule is proved |
| 1 | A problem in the program, a failing test, a rule that is not proved, or less of the code run than `--lines` or `--branches` asks for |
| 2 | An option or its value is wrong, no test fits the words, the file is missing, or a tool that the run needs is not installed |

## Examples

The examples use `bill.lid`, which has two rules, `adds_up` and `fair`, and six tests.

### Run the tests

```console
$ lidra test bill.lid
OK: 1 module, 4 functions, 6 tests (6 run)
$ lidra test bill.lid
OK: 1 module, 4 functions, 6 tests (unchanged)
$ lidra test bill.lid --all
OK: 1 module, 4 functions, 6 tests (6 run)
```

### A failing test

Each failing test is reported with the value it gave and the value expected. The lines `rule` and `module` say what the tested code is for:

```console
$ lidra test bill.lid
bill.lid:19:1: test failed
  test adds_up: split(cents: 1000, people: 3).sum() == 1000
  ^
  split(cents: 1000, people: 3).sum() gave 999
  expected 1000
  rule adds_up: The shares add up to the bill, to the cent.
  module Bill: Split a dinner bill so that nobody argues.
bill.lid:20:1: test failed
  test fair: split(cents: 1000, people: 3) == [334, 333, 333]
  ^
  split(cents: 1000, people: 3) gave [333, 333, 333]
  expected [334, 333, 333]
  rule fair: No two people pay more than one cent apart.
  module Bill: Split a dinner bill so that nobody argues.
bill.lid:23:3: test failed
    split(cents, people).sum() == cents
    ^
  with cents = 1, people = 2
  split(cents, people).sum() gave 0
  expected 1
  rule adds_up: The shares add up to the bill, to the cent.
  module Bill: Split a dinner bill so that nobody argues.
```

### A rule without a test

```console
$ lidra test bill.lid
bill.lid:3:8: rule no_one_free has no test
    rule no_one_free "Nobody pays nothing while another pays more than a cent."
         ^
  module Bill: Split a restaurant bill fairly.
```

### Only some tests

Words after the file choose the tests of a rule, or tests by their first line:

```console
$ lidra test bill.lid fair
OK: 1 module, 4 functions, 6 tests (1 run, 5 left out)
$ lidra test bill.lid adds_up
OK: 1 module, 4 functions, 6 tests (2 run, 4 left out)
$ lidra test bill.lid shown
OK: 1 module, 4 functions, 6 tests (2 run, 4 left out)
$ lidra test bill.lid nothing here
no test of bill.lid is of a rule called nothing here, or has that on its first line.
```

`shown` is no rule. It chooses the two tests whose first line holds the word, such as `test shown(334) == "3.34"`.

### More values, and the same values

```console
$ lidra test bill.lid --tries 20000
OK: 1 module, 4 functions, 6 tests (1 run, 5 unchanged)
$ lidra test bill.lid --tries 2000 --seed 7
OK: 1 module, 4 functions, 6 tests (1 run, 5 unchanged)
```

Only the test with `for any` runs: the option changes nothing about the others.

### More orders of a test's tasks

```console
$ lidra test tickets.lid --race
OK: 1 module, 3 functions, 1 test (1 run)
$ lidra test tickets.lid --race --orders 500
OK: 1 module, 3 functions, 1 test (1 run)
```

A test that fails in one order prints the steps of that order and the command that repeats it:

```console
$ lidra test tickets.lid never_oversold --order 2
tickets.lid:24:3: test failed in one order of its tasks
    sold.value.count == 1
    ^
  sold.value.count gave 2
  expected 1
  1  buy(sold, name: "Ana")  line 9  looks at sold
  2  buy(sold, name: "Ben")  line 9  looks at sold
  3  buy(sold, name: "Ben")  line 10  changes sold
  4  buy(sold, name: "Ana")  line 10  changes sold
  repeat it: lidra test tickets.lid never_oversold --order 2
  rule never_oversold: No more tickets are sold than there are seats.
  module Tickets: Sell the seats of a show, and never one seat twice.
```

### A longer limit

```console
$ lidra test bill.lid --limit 2.minutes
OK: 1 module, 4 functions, 6 tests (unchanged)
$ lidra test bill.lid --limit 2.hours
--limit takes a time such as 60.seconds, and this is 2.hours.
```

### A saved result

```console
$ lidra test receipt.lid --save receipt
Saved 4 lines in saved/receipt.txt
$ lidra test receipt.lid --save nothing
no test of receipt.lid uses a saved result called nothing.
```

### A report for a build server

```console
$ lidra test bill.lid --junit report.xml
OK: 1 module, 4 functions, 6 tests (unchanged)
```

```text
<?xml version="1.0" encoding="UTF-8"?>
<testsuites>
<testsuite name="bill.lid" tests="6" failures="0" errors="0" skipped="0">
<testcase name="test adds_up: split(cents: 1000, people: 3).sum() == 1000" classname="Bill" file="bill.lid" line="19"/>
<testcase name="test fair: split(cents: 1000, people: 3) == [334, 333, 333]" classname="Bill" file="bill.lid" line="20"/>
...
</testsuite>
</testsuites>
```

The report lists every test, also those that were not run again because they are remembered.

### A bar on coverage

```console
$ lidra test bill.lid --lines 90 --branches 100
Tests run 71% of the lines (10 of 14), and 90% was asked for.
Tests run 66% of the branches (6 of 9), and 100% was asked for.

Never run:
  bill.lid:34 fn run
    Nothing here gives it a reason. Test it, or remove it.
  bill.lid:40 fn main
```

That run ends with exit status 1.

### Watching

```console
$ lidra test bill.lid --watch
OK: 1 module, 3 functions, 6 tests (unchanged)
Watching for changes. Ctrl+C stops it.
```

### Wrong options

```console
$ lidra test bill.lid --tries
--tries takes a number.
$ lidra test bill.lid --tries many
--tries takes a number, and this is many.
$ lidra test bill.lid --lines 101
--lines takes a share from 0 to 100, and this is 101.
$ lidra test bill.lid fair --lines 90
--lines and --branches ask about all tests, so name no test beside them.
```

Each ends with exit status 2. An option that `lidra test` does not have prints the list of commands.

## See also

- [Testing overview](../testing/overview.md)
- [lidra check](check.md)
- [lidra cover](cover.md)
- [Test declarations](../reference/tests.md)
- [Race tests](../testing/race-tests.md)
- [Tests with made-up values](../testing/property-tests.md)
