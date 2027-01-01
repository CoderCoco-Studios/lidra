---
prefix: TESTLIB
---
# The rest of the testing library

Status: approved by the owner and built. The owner asked for a full standard testing library.

## Context and Design Philosophy

This holds what people expect of a testing library beyond [long tests and mocks](../testing/testing-design.md)
and [coverage](../coverage/coverage-design.md). Each thing reuses a form that Lidra already has, so there is little to learn.

## What others have, and Lidra's answer

| Elsewhere | In Lidra | |
|---|---|---|
| `assert`, matchers | A line that is true or false. `near` for `Float` | Built |
| Expecting an error | `test read("x") fails NotUnderstood` | Built |
| Many cases of one test | `test for any row in [...]` | Built |
| Random values, shrinking | `test for any order: Order` | Built |
| Steps, setup, fixtures | `step`, `test fn` | Built |
| Mocks, fake time, recorded answers | `mock`, `system.Clock.mock`, `Recording` | Built |
| Cleaning up after a test | Not needed: nothing real was touched | Built |
| Running side by side, flaky tests | Always side by side. The same result each time | Built |
| Screens without a browser | `doing`, `read()`, `main.start` | Built |
| Coverage, mutation testing | `lidra cover` | Built |
| Ready-made test data | `Order.mock(...)` | Built, below |
| Saved results (snapshots) | `saved("receipt")` | Built, below |
| Speed tests | `speed` | Built, below |
| Skipping | `skipped "why"` | Built, below |
| Running some tests, watching, reports | `lidra test` options | Built, below |

## Ready-made data

```
const order = Order.mock(id: OrderId("A-100"))
```

Any type of data has `mock`, in tests files only. Fields not given get plain values that keep the type's rules: a short text, 1, one item in a list. The same
call always gives the same value. A field that the test's result depends on should be given, so that a reader sees it.

## Saved results

```
test receipt(sample) == saved("receipt")
```

`saved("receipt")` is the text in `saved/receipt.txt`. When they differ, the message shows the lines that do.
`lidra test --save receipt` writes the new one. It names one result, never all, because an agent that accepts everything
has tested nothing. The file belongs in Git, so a change shows up in review.

## Speed

```
speed "a year of orders" { totals(year) }
```

`lidra speed shop.lid` runs each many times in a program built like the finished one, and prints the middle time and how much it varies, beside those of the
last run on this machine. It never passes or fails, since time differs between machines. No other command runs it, and `check` only
makes sure that it compiles.

## Skipping

`test paid_once skipped "The bank changes its answers on Monday." { ... }` still compiles and does not run. Its rule counts as not proved, and every `lidra test` lists it.

## Running tests

| Form | Does |
|---|---|
| `lidra test shop.lid paid_once` | Tests of that rule, or whose first line holds the words |
| `lidra test --watch` | Runs what a change affects at each save, until stopped |
| `lidra test --tries 100000` | More values for every `for any`, and other ones each time. A failure prints the line that repeats it |
| `lidra test --junit file` | The common report that build servers read |

A test that is still running after ten seconds of real time fails as stuck. `lidra test --limit 60.seconds` changes it.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Saved results | An ordinary `==` with `saved(...)` | A special check | One way to compare, and it works for any text |
| Accepting them | By name | All at once | It takes a look at each |
| Test data | `Type.mock(...)` | Builders written by hand | They repeat every field, and go stale |
| Speed | Shown, never judged | Fail over a limit | The same code would pass on one machine and fail on another |
| Running one test only | On the command line | A mark in the code, such as `only` | It gets left in, and the other tests go quiet |
| Trying a failed test again | Not offered | A number of tries | A test gives the same result each time, so a second try hides nothing useful |

## Open Questions & Future Decisions

### Deferred
1. Pictures of a screen compared dot by dot.
