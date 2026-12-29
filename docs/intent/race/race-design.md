---
prefix: RACE
---
# Races

Status: approved by the owner, to run in every test, and built, except for Go libraries.

## Context and Design Philosophy

Two different mistakes are called a race.

| | What goes wrong | In Lidra |
|---|---|---|
| **Data race** | Two tasks touch one piece of memory at the same moment, and one writes | Cannot be written. Data never changes, and `Locked` always locks. Libraries of other languages can have them |
| **Unlucky order** | Each step is right, but another task gets in between two of them | Can happen, and a test in one fixed order does not see it |

Go's `-race` finds the first kind, and only when it happens during a run [R1]. Lidra needs mostly the second, and can go
further: a test decides which task goes next, so it can try many orders, and repeat any of them exactly.

## An unlucky order

```
fn buy(sold: Locked<List<Text>>, name: Text) keeps never_oversold {
  if sold.value.count < seats {
    sold.change(fn(all) { all.add(name) })
  }
}
```

Two buyers can both see a free seat before either takes it. The test passes today. On real threads the last seat was sold
twice about 30 times in 20,000, and in a trial 16 of 40 orders showed it. [R2]

## What a failure says

```
tickets.lid:26:3: test failed in one order of its tasks
    sold.value.count == 1
    ^
  sold.value.count gave 2
  expected 1
  1  buy(sold, name: "Ana")  line 11  looks at sold
  2  buy(sold, name: "Ben")  line 11  looks at sold
  3  buy(sold, name: "Ben")  line 12  changes sold
  4  buy(sold, name: "Ana")  line 12  changes sold
  repeat it: lidra test tickets.lid never_oversold --order 2
  rule never_oversold: No more tickets are sold than there are seats.
```

The order shown is the one with the fewest changes of task that still fails.

## Every test tries orders

A test in which two tasks can go on tries up to 100 orders each time it runs, without being asked. An agent
does not know when it has written a race, so it would not ask.

- **The orders are always the same ones**, so a test still gives one answer and can be remembered.
- **Few changes of task come first**, since many real mistakes need only one or two at the right place [R3]. Half
  are those, and half are picked by chance from a fixed seed.
- **When there are fewer than 100**, it tries them all, and `lidra intent` says `every order` beside the rule.
- **Another task can go first** before each use of a `Locked`, a queue, access or a library, and wherever a
  task waits. Tasks cannot notice each other anywhere else.
- **Jobs of a screen** are tasks too, so their answers arrive in different orders.
- **Each order has a number**, which `--order` takes. The usual order is 1.
- **A `for any` test** gives each of its values an order of its own.
- **A slow test** starts no new order after ten seconds, unless `--race` or `--orders` asks for them.

A test whose result may depend on the order, such as a list filled by several tasks, should compare
it sorted. The failure says so when only the order of a list differs.

## `lidra test --race`

This is for a build server, or before a release.

- It tries 10,000 orders for each such test, and new ones each time. `--orders 100000` sets another number.
- It watches libraries of other languages for data races.

## Libraries of other languages

Most need no watching:

| Runs | Can it have a data race? | With `--race` |
|---|---|---|
| Sealed | No. It has one thread and runs one call at a time | Nothing to do |
| JavaScript | No, it has one thread | Nothing to do |
| C from source, in a helper or `unsafe` | Yes | Built again with ThreadSanitizer, except on Windows, which has none |
| Go from source, in a helper or `unsafe` | Yes | Built again with `-race`, once Go can be imported |
| Rust in a helper or `unsafe`, and any ready-built `.so` | Yes | Run under Valgrind, on Linux |

Lidra owns the process, so Valgrind can watch each use of memory even in a library without source. It does not
understand every way that threads hand data over, and reported a race in C that was right. So what it finds is a warning, and
what the first two find is a failure. A `.dll` or `.dylib` without source is not watched.

Each test then runs ten more times with its libraries watched. A watched library always runs in a helper, also an
`unsafe` one, so the program itself is built as usual. Where the import says `together`, the calls that several tasks are
about to make wait for each other and run at one moment. Calls that follow each other are no race. The helper's threads
are real, so a report can come and go. A mocked library is not watched, since it does not run.

At the end, `--race` lists each library as watched, needing no watching, or not watched and why.
A missing tool never fails the test. The list says how to install it. Valgrind gives one warning for each library.

## What this does not show

- That no order fails, unless it says `every order`.
- Races with something outside, such as two programs writing one file, unless a mock stands for it.

## What this changes in other designs

- [Doing things at once](../together/together-design.md): "In a test" describes the first order tried, and others follow.
- [The testing library](../testlib/testlib-design.md): orders are no longer left for later.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| When orders are tried | In every test | Only with `--race` | A race would pass until someone thought to ask |
| | | Real threads, many times | 30 failures in 20,000, and none that can be repeated |
| Data races in Lidra code | Ruled out by the language | A detector for it too | There is nothing for it to find |
| The word | `--race` | `--orders` alone | People and agents know it from Go |
| Ready-built libraries | Valgrind, as a warning | Leave them out | It found the race in a library without source |
| | | As a failure | It also reported one that was not there |
| Reading a library's memory between calls | Not done | | It shows values, not which thread touched them or when |

## Open Questions & Future Decisions

### Deferred
1. Rust with its own detector, once its stable compiler has one.
2. Two calls at once into a Go library. Its detector saw races between goroutines, and not between two calls from outside.
3. macOS, which is not tried, and a detector for Windows, which ThreadSanitizer does not list. [R4]

## References

- R1: https://go.dev/doc/articles/race_detector
- R2: [docs/trials/race](../../trials/race/README.md)
- R3: Burckhardt and others, "A Randomized Scheduler with Probabilistic Guarantees of Finding Bugs", 2010
- R4: https://clang.llvm.org/docs/ThreadSanitizer.html
