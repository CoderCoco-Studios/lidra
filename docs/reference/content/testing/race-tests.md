---
title: Race tests
summary: How every test with tasks tries other orders of them, how to read and repeat a failing order, and what lidra test --race adds, including watching libraries for data races.
---

When a program does several things at once, its result can depend on which of them gets
there first. A test that always runs its tasks in one order never sees the other outcomes.
So Lidra runs each test that has tasks again in other orders, without being asked, and
when one of them fails it shows that order step by step and how to repeat it.

Tasks, `together` and `Locked` themselves are described in
[Doing things at once](../guide/at-once.md).

## Two mistakes called a race

| Kind | What goes wrong | In Lidra |
| --- | --- | --- |
| Data race | Two tasks touch one piece of memory at the same moment, and one of them writes | Cannot be written in Lidra code: data never changes in place, and a `Locked` always locks. A library in another language can have one |
| Unlucky order | Each step is right, but another task gets in between two of them | Can happen, and a test in one fixed order does not see it |

The second kind is the one most Lidra programs can have, and it is what every test looks
for. The first kind is looked for in libraries, with `--race`.

## An unlucky order

This program sells the one seat of a small show. `buy` looks at how many are sold, and
then sells:

```lidra
module Tickets "Sell the seats of a show, and never one seat twice."
  rule never_oversold "No more tickets are sold than there are seats."

const seats = 1

fn buy(sold: Locked<List<Text>>, name: Text)
  keeps never_oversold
{
  if sold.value.count < seats {
    sold.change(fn(all) { all.add(name) })
  }
}

fn none_sold() -> Locked<List<Text>> {
  Locked(start: [], why: "Every buyer reaches it.")
}

test never_oversold {
  const sold = none_sold()
  together {
    buy(sold, name: "Ana")
    buy(sold, name: "Ben")
  }
  sold.value.count == 1
}

fn main(terminal: system.Terminal) {
  const sold = none_sold()
  together {
    buy(sold, name: "Ana")
    buy(sold, name: "Ben")
  }
  const names = sold.value.join(" and ")
  terminal.print("Sold to {names}.")
}
```

Each use of `sold` is safe by itself. The mistake is between them: Ana and Ben can both
see a free seat before either takes it. In the usual order, with Ana's whole purchase
first, the test passes. `lidra check` finds the order in which it does not:

```console
$ lidra check tickets.lid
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

## Reading a failing order

The numbered lines are the order that failed. Each gives the task, as the line of the
`together` block that started it, the line of the program it was on, and what it did there
to something that tasks share.

Read it as a story: Ana looks, Ben looks, Ben sells, Ana sells. Two lines of the same task
with another task's line between them is the place where the mistake is.

The order shown is not the first one that failed. Lidra looks for an order that fails with
fewer changes of task, and shows that, so the story is as short as it can be.

### Repeating one order

Each order has a number, and the usual order is 1. The `repeat it` line runs the test in
the failing order alone:

```console
$ lidra test tickets.lid never_oversold --order 2
tickets.lid:24:3: test failed in one order of its tasks
    sold.value.count == 1
    ^
  sold.value.count gave 2
  expected 1
  ...
```

`--order` runs only that one order, so `--order 1` passes here. It is a tool for working on
one failure. The other commands still try every order: a program whose test fails in some
order does not run.

### The fix

Look and change in one step. `change` holds the lock while its function runs, so nothing
can come between:

```lidra
fn buy(sold: Locked<List<Text>>, name: Text)
  keeps never_oversold
{
  sold.change(fn(all) {
    if all.count < seats { all.add(name) } else { all }
  })
}
```

```console
$ lidra check tickets.lid
OK: 1 module, 3 functions, 1 test (1 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

## Every test tries orders

A test in which two tasks can go on at one time tries up to 100 orders each time it runs.
You do not ask for it, and there is no option that turns it on.

:::why
On real threads, the seat in the example was sold twice about 30 times in 20,000 runs, so
the program could run for weeks before anyone noticed. And a person or an agent who has
written a race does not know it, so they would not think to ask for a race test. The only
check that helps is one that runs every time.
:::

How the orders are chosen:

- **Always the same ones.** A test still gives one answer each time it runs, so a pass can
  be remembered and a failure does not come and go.
- **Few changes of task first.** Many real mistakes need only one or two switches at the
  right place. Half the orders are those with the fewest changes of task, and half are
  picked by chance from a fixed seed.
- **All of them, when there are 100 or fewer.** The test then proves the rule for every
  order, and `lidra intent` says `in every order` beside it.
- **A `for any` test** gives each of its values an order of its own.
- **A slow test** starts no new order after ten seconds, unless `--race` or `--orders`
  asks for more.

The fixed program has few enough orders to try them all:

```console
$ lidra intent tickets.lid
module Tickets: Sell the seats of a show, and never one seat twice.
  rule never_oversold: No more tickets are sold than there are seats.
    kept by fn buy
    proved by the test on line 18, in every order
shared on line 15: Every buyer reaches it.
```

### Where another task can go first

Tasks cannot notice each other everywhere. Another task can go first only:

- before each use of a `Locked`, a queue, an access or a library;
- wherever a task waits.

Between those points a task's code runs as if alone, because Lidra data never changes
under it. That is why the number of orders stays small enough to try, and often small
enough to try them all.

The jobs of a screen are tasks too, so a test of a screen tries the orders in which their
answers can arrive. See [Slow work: jobs](../screens/slow-work.md).

### A list that tasks fill

When several tasks add to one list, the order of the list is the order of the tasks. A
test that compares such a list as it stands fails in some order, and the message says why:

```console
$ lidra check guests.lid
guests.lid:13:3: test failed in one order of its tasks
    came.value == ["Ana", "Ben"]
    ^
  came.value gave ["Ben", "Ana"]
  expected ["Ana", "Ben"]
  1  came.change(fn(all) { all.add("Ben") })  line 11  changes came
  2  came.change(fn(all) { all.add("Ana") })  line 10  changes came
  The order of the tasks decides the order of this list. Compare it sorted.
  repeat it: lidra test guests.lid 'test {' --order 2
  module Guests: Write down who came in, whoever came first.
```

If the order does not matter to the program, compare the list sorted:

```lidra
test {
  const came = door()
  together {
    came.change(fn(all) { all.add("Ana") })
    came.change(fn(all) { all.add("Ben") })
  }
  came.value.sorted() == ["Ana", "Ben"]
}
```

If the order does matter, the program has a mistake, and the test found it.

## More orders with --race

`lidra test file.lid --race` is for a build server, or before a release. It does two
things.

1. It tries 10,000 orders for each test with tasks, and new ones each time it is run.
   `--orders 100000` sets another number.
2. It watches libraries in other languages for data races.

```console
$ lidra test tickets.lid --race
OK: 1 module, 3 functions, 1 test (1 run)
$ lidra test tickets.lid --race --orders 100000
OK: 1 module, 3 functions, 1 test (1 run)
```

With `--race` or `--orders`, tests run even when nothing changed, since other orders may
fail where the usual ones do not. A failure is reported as above, with its `repeat it`
line.

| Command | Orders for each test with tasks |
| --- | --- |
| `lidra check`, `lidra test`, `lidra run` | Up to 100, always the same |
| `lidra test --orders 500` | That many |
| `lidra test --race` | 10,000, new ones each time, and libraries are watched |
| `lidra test --race --orders 100000` | That many, new ones each time, and libraries are watched |
| `lidra test file.lid words --order 2` | That one order, for the tests chosen |

## Data races in libraries

Lidra code cannot have a data race, and a library written in C, Rust or Go can. Whether one
needs watching depends on how it runs (see
[Where a library runs](../interop/where-libraries-run.md)):

| Library | Can it have a data race? | With `--race` |
| --- | --- | --- |
| Sealed | No. It has one thread and runs one call at a time | Nothing to do |
| JavaScript | No. It has one thread | Nothing to do |
| C from source, in a helper or `unsafe` | Yes | Built again with ThreadSanitizer. A data race fails the test. Not on Windows, which has no ThreadSanitizer |
| Rust in a helper or `unsafe`, and any ready-built `.so` | Yes | Run under Valgrind, on Linux. A data race reported is a warning |

This program calls a small C library from two tasks. Its import says `together`, which
lets several tasks call the library at one moment:

```c
static int total;
int bump(int by) { total += by; return total; }
```

```lidra
module Visits "Count visits with a small C library."

import bump from c "counter.c"
  together

test {
  together {
    const a = try bump(by: 1)
    const b = try bump(by: 1)
  }
  a > 0 and b > 0
}

fn run(terminal: system.Terminal) fails CError {
  const now = try bump(by: 1)
  terminal.print("{now}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
```

An ordinary check passes, because the two calls happen not to collide:

```console
$ lidra check visits.lid
OK: 1 module, 2 functions, 1 test (1 run)
counter.c runs in a helper, since its import says together, and a sealed library makes one call at a time
native: yes. page: no, it has no Screen and 1 more. wasm: no, counter.c cannot be sealed (visits.lid:3).
```

With `--race`, each test runs ten more times with its libraries watched, and the calls
that several tasks are about to make run at one moment:

```console
$ lidra test visits.lid --race
visits.lid:6:1: test failed: counter.c has a data race
  test {
  ^
  counter.c:2  bump reads total
  counter.c:2  bump writes total, on another thread at the same time
  try: have its import make one call at a time, without the line together
  module Visits: Count visits with a small C library.
```

There are two fixes. Take `together` away from the import, so that Lidra makes one call at
a time, or make the library safe, here with a lock around `total`. After the second:

```console
$ lidra test visits.lid --race
OK: 1 module, 2 functions, 1 test (1 run)
counter.c runs in a helper, since its import says together, and a sealed library makes one call at a time
counter.c was watched for data races
```

At the end, `--race` lists each imported library as watched, as needing no watching, or as
not watched with the reason. A missing tool never fails a test. The list names the package
to install.

A few facts about watching:

- What ThreadSanitizer finds fails the test. What Valgrind finds is a warning, one for
  each library, because Valgrind does not understand every way that threads hand data over
  and sometimes reports a race that is not one.
- A `.dll` or `.dylib` without source is not watched.
- A mocked library is not watched, since it does not run.
- The helper's threads are real, so unlike everything else on this page a report from a
  watched library can come in one run and not in the next.

:::planned
Go libraries built from source are not watched in Lidra 0.2.0. The design builds them again
with Go's `-race`.
:::

## What passing does not show

- That no order fails, unless `lidra intent` says `in every order`. Up to 100 orders, or
  10,000 with `--race`, is a search and not a proof.
- Races with something outside the program, such as two programs that write one file,
  unless a mock stands in for it.

## See also

- Next: [Timing code](speed.md)
- [Doing things at once](../guide/at-once.md)
- [Tasks and shared values](../reference/concurrency.md)
- [Queue, Locked, Pool and Ref](../library/tasks.md)
- [Where a library runs](../interop/where-libraries-run.md)
- [lidra test](../tool/test.md), for `--race`, `--orders` and `--order`
