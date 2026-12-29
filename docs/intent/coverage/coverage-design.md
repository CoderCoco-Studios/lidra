---
prefix: COVER
---
# Coverage

Status: approved by the owner and built. That coverage is built into the tool is the owner's decision.

## Context and Design Philosophy

A percentage of lines says that code ran, not that anyone checked it. In a [trial](../../trials/coverage/README.md)
the to-do sample passed all 8 of its tests, with a test for every rule, after one changed line made pressing one task
finish all the others. So Lidra answers three questions, each harder than the one before:

| Question | Answered by | When |
|---|---|---|
| Does every rule have a test? | The links in the code | Every command ([tool](../tool/tool-design.md)) |
| Did the tests run the code? | Counting | Every time tests run |
| Would the tests notice if the code were wrong? | Breaking it on purpose | `lidra cover --break` |

The first and second meet in one check: **a rule's own tests must run the code that keeps it.** A test named `paid_once`
that never reaches a function with `keeps paid_once` proves nothing about it.

## The report

```
$ lidra cover shop.lid
Rules     1 of 1 have a test that runs the code that keeps them
Lines     50%    4 of 8
Branches  50%    2 of 4

Never run:
  shop.lid:6 fn pay
    rule paid_once: Nobody pays twice for one order.
    line 9, never true: if paid.contains(order) { return paid }
  shop.lid:13 fn total
    Nothing here gives it a reason. Test it, or remove it.
    lines 15 to 16: const cheap = cups * 2
  shop.lid:21 fn refund

Untested:
  shop.lid:26 fn loud: Only a person can hear it.
```

What was not run comes in this order: code that keeps a rule, with the rule's words; other code;
code marked `untested`. An agent reads places and reasons, so the list matters more than the number.

- **Lines.** Lidra's one layout puts one statement on a line, so a line has one meaning. Tests, types, goals and
  imports are not counted. A `match` branch counts with the line it stands on.
- **Branches.** Each way a line can go: the sides of `if`, `match`, `else`, `and` and `or`, and a `try` that passes an
  error on. An `if` without an `else` still has two.
- **Files of libraries** in other languages are not counted. The call is.

| Form | For |
|---|---|
| `lidra cover file.lid` | The report |
| `--changed` | Only lines that differ from the main branch in Git |
| `--break` | The third question. `--all` with it also breaks code that keeps nothing |
| `--page` | One HTML file beside the program, with the code and what tests did with each line |
| `--lcov file` | The common format that editors, GitHub actions and services such as Codecov read |
| `lidra test --lines 90 --branches 80` | Fails below a bar, for use before a merge |

**No bar unless asked for.** A bar on a number is easily met by tests that run code and check nothing, and an agent told to reach it
will write them. Google sets no company-wide bar either [R1].

**Code that cannot be tested** says so, `untested "why"`, on a line under the function as `keeps` is. It leaves the
percentages, and the report and `lidra intent` list it with its reason. A function that keeps a rule cannot have it.

## Breaking code on purpose

`lidra cover --break` changes one line, runs the tests that reach it, puts it back and goes on to the next.
If they still pass, nobody would have noticed:

```
todo_screen.lid:48: the tests did not notice
  if task.id == id { tasks[position] = task.copy(done: not task.done) }
  if task.id != id { tasks[position] = task.copy(done: not task.done) }     1 test still passes
  rule nothing_lost: A finished task stays on the list until it is cleared.

Broke 4 lines, one at a time. The tests noticed 3 and missed 1.
```

The change is made in memory, never in a file. Changes are small and typical of real mistakes: `==` for `!=`, `<` for `<=`, `and` for `or`, `+` for `-`,
`true` for `false`, a `not` too few or too many, a call left out, an error not given back.

Some changes make no difference to what the program does, and a report full of those is soon ignored. So it tries:

1. only lines the tests run, since the others are already listed;
2. one change to a line;
3. code that keeps a rule or choice, and changed lines. `--all` takes the rest;
4. never a look, a drawing's measures or the words on a screen;
5. never `<` for `<=` where either picks the same value, as in `if n > most { most = n }`. There it turns the comparison round.

The checker reads each change first, and one that it refuses is left out of the count. A program with 12 such lines takes three to four seconds.

Google limits it in much the same way, and there 82% of the reports that developers rated were useful [R2].
Lidra suits this: a test gives the same result every time, and the tool knows which tests reach which function.

## How it counts

The tool puts a counter at the start of each branch of its own checked tree, before any other form of the program
is written. So it counts Lidra lines, whichever way the program is then compiled, and needs nothing installed.
LLVM's own counters need a runtime library that some systems leave out.

Counting made the tests of a program that only computes 4% slower, so it is always on.

Counts are kept for each test, beside its fingerprint in `.lidra/`. A test that need not run again still counts, so a report after a small change is as quick as a check.
A built program has no counters.

A line that runs in a task that is stopped counts if it was reached. Code worked out while building, such as a `const`
outside a function, counts for each test that uses it.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Counting | Each time tests run | On request | The check that a rule's tests reach its code needs it every time |
| Counters | Lidra's own | LLVM's | They need a library that may be missing, and count what the compiler sees instead of Lidra's lines |
| A rule whose tests miss its code | Counts as not proved | A line in the report | It is as silent a gap as having no test |
| A bar | Only when asked for | 80% by default | It rewards tests that check nothing |
| Leaving code out | `untested` with a reason | A list of files in settings | The reason stands where the reader is |
| Breaking code | On request | In every check | It runs the tests many times over |

## Open Questions & Future Decisions

### Deferred
1. Coverage of a program as people use it.

## References

- R1: https://homes.cs.washington.edu/~rjust/publ/google_coverage_fse_2019.pdf
- R2: https://arxiv.org/pdf/2102.11378
