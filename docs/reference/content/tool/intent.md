---
title: lidra intent
summary: Reference for lidra intent, which shows a program's goals, rules and choices with the code that keeps each and the tests that prove it.
---

## Synopsis

```console
$ lidra intent <file>.lid
```

## Description

`lidra intent` answers the question that a reader has before changing a program: why is it as it is, and what would I break? It checks the program, runs the tests that a change could affect, and prints the program's intent as an outline:

- each **module** and **app** with its goal, and the modules that are in it;
- under a module, each **rule** and **choice** with its sentence;
- under each of those, the code that says it `keeps` it, and the tests that prove it;
- under a test, what the test leans on: mocks, swapped functions and recordings.

After the modules it lists what else a reader must know before trusting the program: the app's state and actions, code marked `untested`, every `bug` and its belief, values shared between tasks, and the packages of other languages with what each may reach.

Everything in the report comes from the code and from the run of the tests. Nothing is written by hand, so the report cannot go stale. Read it before a change, and again after it.

:::why
In most languages the reason for code lives in comments, commit messages and people's heads, and none of those is checked. Lidra keeps the reason in the code and checks the links, so one command can show the whole chain from a goal to the test that proves it. See [Intent: goals, rules and choices](../guide/intent.md).
:::

### The lines of the report

| Line | Meaning |
| --- | --- |
| `module Bill: ...`, `app Counter: ...` | A module or app and its goal. A module that is in another one is indented under it. Without a goal of its own, only its name is shown |
| `rule adds_up: ...` | A rule of that module, and its sentence |
| `choice whole_files: ...` | A choice of that module: what was decided, and what lost |
| `kept by fn split` | A function, action, view or type that lists the rule or choice after `keeps` |
| `no code says it keeps this` | No `keeps` names it |
| `proved by the test on line 22` | A test named for it. Several lines are listed together, and a test in another file is named with its file |
| `proved by the test on line 20, in every order` | The test starts tasks, and Lidra could try every order of them. See [Race tests](../testing/race-tests.md#what-passing-does-not-show) |
| `not proved yet` | No test is named for it, or none of its tests runs the code that keeps it |
| `with mock Maker at https://maker.example.com, from memory` | A test leans on a mock service that is held to no recording |
| `with the recording bank of 2026-12-30` | A test leans on a recording, made on that day |
| `with price_today swapped: ...` | A test swaps a function, for the reason given |
| `app Counter`, `state count: Int`, `action less() keeps not_below_zero` | The app, what it remembers, and what can change it |
| `view Front` and its `state` lines | A view that has state of its own |
| `fn beep untested: ...` | Code that no test can run, and why |
| `bug on line 6: ...` | A place the author believes is never reached, and the belief |
| `shared on line 17: ...` | A `Locked` value that tasks share, and the reason given for it |
| `packages` and the lines under it | Each package of another language, its version, the goal it is for, and what the libraries of each language may reach |

A skipped test proves nothing, so it is not listed as a proof.

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | A file of the program. Required. The report covers that file and every file it imports |

## Options

`lidra intent` has no options.

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| `recordings/<name>.json` | For the date of each recording | Never |
| `.lidra/<file>.passed` | Yes | The tests that passed |

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | The report was printed. Rules that are not proved do not change this |
| 1 | A problem in the program, or a failing test. No report is printed |
| 2 | The file is missing, an option was given, or the tool could not do its work |

To fail on a rule that is not proved, use [`lidra test`](test.md).

## Examples

### Rules, code and tests

```console
$ lidra intent bill.lid
module Bill: Split a dinner bill so that nobody argues.
  rule adds_up: The shares add up to the bill, to the cent.
    kept by fn split
    proved by the tests on lines 19 and 22
  rule fair: No two people pay more than one cent apart.
    kept by fn split
    proved by the test on line 20
```

### A rule that nothing keeps or proves

```console
$ lidra intent old_bill.lid
module OldBill: Split a restaurant bill fairly.
  rule adds_up: The shares always add up to the whole bill.
    kept by fn split
    proved by the test on line 19
  rule no_one_free: Nobody pays nothing while another pays more than a cent.
    no code says it keeps this
    not proved yet
```

### A choice, and tasks

```console
$ lidra intent word_count.lid
module WordCount: Show which words a set of files uses most.
  rule any_case: Capital letters make no difference: The and the are one word.
    kept by fn count
    proved by the test on line 19
  rule first_problem: When several files cannot be read, the first one named is reported.
    kept by fn report
    proved by the test on line 50, in every order
  choice whole_files: Reads each file at once. Line by line lost: books fit in memory easily.
    kept by fn report
    not proved yet
```

### A shared value

```console
$ lidra intent tickets.lid
module Tickets: Sell the seats of a show, and never one seat twice.
  rule never_oversold: No more tickets are sold than there are seats.
    kept by fn buy
    proved by the test on line 18, in every order
shared on line 15: Every buyer reaches it.
```

### An app

```console
$ lidra intent counter.lid
app Counter: Count things, one press at a time.
  rule not_below_zero: The count never goes below zero.
    kept by action less
    proved by the test on line 31
app Counter
  state count: Int
  action more()
  action less() keeps not_below_zero
```

### A recording

```console
$ lidra intent wallet.lid
module Wallet: Show what is in the bank, and pay from it.
  rule tells_truth: The balance shown is the one the bank gives.
    kept by fn balance
    proved by the test on line 3 of wallet.tests.lid
      with the recording bank of 2026-12-30
```

### A package of another language

```console
$ lidra intent blog.lid
module Blog: Turn the title of a post into its web address.
packages
  js slugify 1.6.9 for Blog
  js together may reach: nothing outside themselves
```

## See also

- [Intent: goals, rules and choices](../guide/intent.md)
- [Intent declarations](../reference/intent.md)
- [lidra test](test.md)
- [lidra cover](cover.md)
- [Mocks](../testing/mocks.md#what-is-listed)
- [What a package can do](../packages/security.md)
