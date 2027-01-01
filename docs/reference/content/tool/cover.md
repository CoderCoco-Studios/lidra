---
title: lidra cover
summary: Reference for lidra cover, which runs the tests and lists the code they never run, and for --break, which finds lines whose mistakes no test notices.
---

## Synopsis

```console
$ lidra cover <file>.lid [--changed] [--page] [--lcov <file>]
$ lidra cover <file>.lid --break [--all] [--changed]
```

## Description

`lidra cover` checks the program, runs its tests, and then reports what the tests did with the code. It has two forms.

**The report.** Without `--break`, the command prints how many rules have a test that runs the code that keeps them, the share of lines and of branches that tests run, and then the places that no test runs. Code that keeps a rule or a choice comes first, with the words of what it keeps. Code marked `untested` is listed last, with its reason.

**Breaking lines.** With `--break`, the command changes one line at a time in a copy of the program in memory, runs the tests that reach that line, and lists each change that no test notices. This is called mutation testing elsewhere. Your files are never written.

Coverage needs no setup: lines and branches are counted whenever tests run. [Coverage and broken lines](../testing/coverage.md) teaches how to read both reports and how to answer them. This page is the reference for the command.

`lidra cover` never fails because of a number. To hold a program to a share of lines or branches, give `--lines` or `--branches` to [`lidra test`](test.md).

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | A file of the program. Required |

## Options

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--changed` | None | Off | Reports only lines that differ from the main branch in Git, committed or not. With `--break`, breaks only those lines |
| `--page` | None | Off | Also writes the report as one HTML file, `<file>.cover.html`, beside the program, with the code and what the tests did with each line |
| `--lcov` | A file name | None | Also writes the lines and branches in the LCOV format, which editors, build servers and coverage services read |
| `--break` | None | Off | Breaks one line at a time and lists the breaks that no test notices |
| `--all` | None | Off | Only with `--break`: breaks any line that a test runs, not only lines that keep a rule or choice, or that changed |

### Which lines `--break` breaks

| Options | Lines broken |
| --- | --- |
| `--break` | Lines of code that keeps a rule or a choice, and lines that differ from the main branch when the folder is in a Git repository |
| `--break --changed` | Only lines that differ from the main branch |
| `--break --all` | Every line that a test runs and that can be broken |

A line that no test runs is never broken: the report without `--break` already lists it. With `--break`, the options `--page` and `--lcov` are accepted and write nothing.

### The main branch

`--changed` asks Git. The main branch is the one that `origin/HEAD` points to, or else the first of `main`, `origin/main`, `master` and `origin/master` that exists. Lines are compared with the commit where your branch left it. A file that Git does not track counts as changed in every line. A line with no letter or digit in it, such as a closing brace, never counts.

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| `<file>.cover.html` | No | With `--page` |
| The file named after `--lcov` | No | With `--lcov` |
| `.lidra/<file>.passed` | Yes | The tests that passed |
| The Git repository of the folder | With `--changed`, and with `--break` alone | Never |

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | The report was made. The numbers in it, and the breaks that no test noticed, do not change this |
| 1 | A problem in the program, or a failing test. No report is made |
| 2 | An option is unknown or lacks its value, `--all` stands without `--break`, `--changed` is used outside a Git repository, or the tool could not do its work |

## Examples

### The report

```console
$ lidra cover bill.lid
Rules     2 of 2 have a test that runs the code that keeps them
Lines     71%    10 of 14
Branches  66%    6 of 9

Never run:
  bill.lid:34 fn run
    Nothing here gives it a reason. Test it, or remove it.
  bill.lid:40 fn main
```

### Breaking lines

```console
$ lidra cover bill.lid --break
Broke 2 lines, one at a time. The tests noticed 2.
$ lidra cover bill.lid --break --all
bill.lid:29: the tests did not notice
  if part < 10 { "{whole}.0{part}" } else { "{whole}.{part}" }
  if part <= 10 { "{whole}.0{part}" } else { "{whole}.{part}" }     2 tests still pass

Broke 3 lines, one at a time. The tests noticed 2 and missed 1.
```

Each entry shows the line as it is, the line as it was broken, and how many tests still pass. A line that keeps a rule or choice is followed by the words of what it keeps. Here `shown` keeps no rule, so only `--all` reaches it, and it finds that no test has a value of exactly ten cents.

### A page and a file for other tools

```console
$ lidra cover bill.lid --page
Rules     2 of 2 have a test that runs the code that keeps them
Lines     71%    10 of 14
Branches  66%    6 of 9

Never run:
  bill.lid:34 fn run
    Nothing here gives it a reason. Test it, or remove it.
  bill.lid:40 fn main

Wrote bill.cover.html
$ lidra cover bill.lid --lcov bill.lcov
...
```

The LCOV file starts:

```text
TN:
SF:bill.lid
FN:9,bill_split
FN:28,bill_shown
FN:36,bill_main
FNDA:4,bill_split
FNDA:2,bill_shown
FNDA:0,bill_main
FNF:3
FNH:2
BRDA:12,0,0,1
BRDA:12,0,1,3
...
```

### Outside a Git repository

```console
$ lidra cover bill.lid --changed
--changed needs Git, and this folder is in no Git repository.
```

### A failing test

A program whose tests fail gets no report. The failures are printed as [`lidra test`](test.md) prints them, and the exit status is 1:

```console
$ lidra cover bill.lid
bill.lid:19:1: test failed
  test adds_up: split(cents: 1000, people: 3).sum() == 1000
  ^
  split(cents: 1000, people: 3).sum() gave 999
  expected 1000
  rule adds_up: The shares add up to the bill, to the cent.
...
```

### A missing value

```console
$ lidra cover bill.lid --lcov
--lcov takes the name of a file to write.
```

## See also

- [Coverage and broken lines](../testing/coverage.md)
- [lidra test](test.md)
- [lidra intent](intent.md)
- [Testing overview](../testing/overview.md)
