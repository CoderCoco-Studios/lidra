---
title: Tasks and shared values
summary: How the tasks of a together block start, run, stop and fail, and how Queue and Locked carry values between them.
---

A Lidra program does several things at once only through tasks. A task is one statement
of a `together` block, or one call of the function given to `map_together`,
`each_together` or `change_each_together`. There is no other way to start work that runs
beside the work that started it, and no value that stands for work still going on.

This page specifies how tasks run. The grammar of the block is in
[Expressions](../reference/expressions.md#together).

## Tasks

```grammar
TogetherExpr = "together" Block .
```

When a `together` block runs, each statement of its block starts as a task, and the
program goes on past the block only when every task has ended (`TOG-001`). A task never
outlives the block that started it. A function that returns has no task of its own still
running.

The static rules of the block are these.

| Rule | Message when it is broken | Spec |
|---|---|---|
| Each statement is a `const`, or a call that gives nothing. | `each line of a together is a const, or a call that gives nothing` | `TOG-003` |
| A call statement gives no value. | `this gives an Int that nothing uses` | `TOG-003` |
| A statement does not use a name that another statement of the block makes. | `sum is made by another line of this together, so it may not be there yet. Put this line after the block` | `TOG-004` |
| A statement does not give a new value to a `var` from outside the block, and does not lend one as a `shared` argument. | `total is outside this together, and its lines cannot change it` | `TOG-005`, `PTR-007` |
| `return`, `break` and `continue` do not leave the block. | `break cannot leave a together. A line gives its value, or an error` | `TOG-006` |

A name made by a `const` statement of the block is in scope after the block (`TOG-002`).
A statement that reads a `var` from outside the block sees the value it had when the
block began (`TOG-005`).

```lidra
fn twice() -> Int {
  var total = 5
  together {
    const one = total + 1
    const two = total + 2
  }
  total = one + two
  total
}

test twice() == 13
```

A function value is held to the same rule as a task: it reads the names around it and
does not change them.

```lidra
fn sums(cells: List<Int>) -> Int {
  var total = 0
  cells.each_together(fn(cell) { total += cell })
  total
}
```

```text
x.lid:7:34: total is outside this function value, which cannot change it
    cells.each_together(fn(cell) { total += cell })
                                   ^
```

Because no task can change a name that another task reads, two tasks share a changing
value only through a [`Locked`](#locked-values) or a [`Queue`](#queues).

:::why
The length of a task's life is the block, so a reader sees where work starts and where it
has ended without following a handle through the program. A value that every task can
change would make the result depend on timing, so the checker leaves only two doors open,
and each of them is visible in the code.
:::

## Tasks over a list

Three functions of `List<T>` start one task for each item.

| Call | Gives | Spec |
|---|---|---|
| `list.map_together(do, limit:)` | The results, in the order of the list. | `TOG-007` |
| `list.each_together(do, limit:)` | Nothing. | `TOG-008` |
| `list.change_each_together(work)` | The list with each item replaced. A list that nothing else holds is changed in place, and no item is copied. | `TOG-043` |

Where `limit` is given, at most that many of the tasks run at once (`TOG-008`). The call
ends when every task has ended, as a block does. If the function given can fail, the call
can fail with the same errors, and you write `try` before it.

[Queue, Locked, Pool and Ref](../library/tasks.md) lists the full signatures.

## When tasks run

In a native program outside tests, each task runs on a thread of its own, so a task that
waits does not hold up another (`TOG-050`). The order in which two tasks reach a given
point is not defined, and it can differ from one run to the next.

Where no task of a block waits for anything, the block gives the same values, or gives
back the same error, as running its tasks one after the other in the order of the code
(`TOG-014`). Timing decides a result only through a wait, a `Locked`, a `Queue`, or
something outside the program.

When several tasks use one `Terminal`, `Files`, `Reader` or `Writer` at once, each call
is done whole, as if one came after another (`TOG-045`). Two lines printed by two tasks
never mix, though either may come first.

An app runs its actions one at a time, in the order they arrive (`TOG-042`). An action
never sees the state halfway through another action. See
[Apps, actions and views](../reference/apps-and-views.md).

### In a test

A test first runs its tasks one at a time: each until it ends or must wait, and then the
first task in the order of the code that can run (`TOG-040`). Where two tasks of a test
can go on at one time, the tool then runs the test in up to 99 other orders, the same
ones each time (`RACE-001`). In those orders another task can go first before each use
of a `Locked`, a queue, access or a library, and where a task waits, and nowhere else
(`RACE-002`).

Mock time moves only when no task can go on until it does, and then to the earliest time
that any task waits for (`TOG-041`).

This test passes in the first order and fails in the second.

```lidra
goal Names "Show a test that depends on the order of tasks."

module Names for Names

fn names() -> List<Text> {
  const seen: Locked<List<Text>> = Locked(start: [], why: "Both tasks write down their name.")
  together {
    seen.change(fn(all) { all.add("first") })
    seen.change(fn(all) { all.add("second") })
  }
  seen.value
}

test names() == ["first", "second"]
```

```console
$ lidra test names.lid
names.lid:14:1: test failed
  test names() == ["first", "second"]
  ^
  names() gave ["second", "first"]
  expected ["first", "second"]
  goal Names: Show a test that depends on the order of tasks.
$ lidra test names.lid --order 1
OK: 1 goal, 1 function, 1 test (1 run)
```

`--order 2` gives the first message again.

`--order n` runs the tests in that one order (`RACE-006`). Where a test has 100 orders
or fewer, every one is tried, and `lidra intent` says `in every order` beside the rule
that the test proves (`RACE-004`). [Race tests](../testing/race-tests.md) describes
`lidra test --race`, which tries many more.

### In a .wasm file

In a program built with `--wasm`, the tasks of a block run one after the other in the
order of the code (`TOG-051`). A task there would wait for ever on a queue that a later
task fills, so the tool refuses to build such a program if it makes a `Queue`
(`TOG-052`).

```console
$ lidra build stuck.lid --wasm
stuck.lid:6:28: in a .wasm file for the command line, tasks run one after another, so a Queue would never be read
```

See [WebAssembly](../platforms/webassembly.md).

## When a task fails

A statement of a block that can fail is written with `try`, and the function around the
block lists the error. When a task gives back an error:

1. Every task of the same block that comes after it in the code is stopped. For
   `map_together` and `each_together`, "after" means later in the list (`TOG-010`).
2. Every task that comes before it carries on. Such a task is stopped when it next waits
   for a queue, the clock, the network, typed input or a library in a helper, or at once
   if it is waiting for one then (`TOG-011`).
3. When every task has ended, the block gives back the error of the failing task that
   comes first in the code (`TOG-012`).

The error that a block gives back therefore does not depend on which task failed first
by the clock.

```lidra
goal Race "Show which error a together block gives back."

module Race for Race

error Failed(who: Text) "{who} failed."

fn slow(terminal: Terminal) -> Int fails Failed {
  var sum = 0
  for n in 1 to 30_000_000 { sum += n.remainder(7) }
  terminal.print("first fails, after a long sum of {sum}")
  fail Failed("first")
}

fn quick(terminal: Terminal) -> Int fails Failed {
  terminal.print("second fails at once")
  fail Failed("second")
}

fn waiting(terminal: Terminal, clock: Clock) -> Int {
  clock.wait(2.seconds)
  terminal.print("third is never printed")
  3
}

fn all(terminal: Terminal, clock: Clock) -> Int fails Failed {
  together {
    const first = try slow(terminal)
    const second = try quick(terminal)
    const third = waiting(terminal, clock)
  }
  first + second + third
}

fn main(terminal: Terminal, clock: Clock) {
  match all(terminal, clock) {
    sum => terminal.print("{sum}")
    Failed as problem => terminal.print("The block gave back: {problem.message}")
  }
}
```

```console
$ lidra run race.lid
second fails at once
first fails, after a long sum of 89999997
The block gave back: first failed.
```

The second task fails first by the clock. The third comes after it in the code and is
waiting, so it is stopped at once. The first comes before it, so it carries on to its own
end, and its error is the one that the block gives back.

### A bug in a task

A bug in a task is treated as an error is: later tasks are stopped, earlier ones carry
on, and the program acts on the bug only if its task comes first among those that failed
(`TOG-013`). [Evaluation, errors and bugs](../reference/evaluation.md#bugs) says what
acting on a bug means.

```lidra
goal Halves "Show a bug in one task of a block."

module Halves for Halves

fn left(terminal: Terminal, pieces: Int, eaten: Int) -> Int {
  terminal.print("eating {eaten} of {pieces}")
  if eaten > pieces { bug "Nobody eats more than there is." }
  pieces - eaten
}

fn main(terminal: Terminal) {
  together {
    const first = left(terminal, pieces: 8, eaten: 2)
    const second = left(terminal, pieces: 8, eaten: 9)
    const third = left(terminal, pieces: 9, eaten: 3)
  }
  terminal.print("{first} {second} {third}")
}
```

```console
$ lidra run halves.lid
eating 3 of 9
eating 2 of 8
eating 9 of 8
halves.lid:7:23: Nobody eats more than there is.
  goal Halves: Show a bug in one task of a block.
```

The three `eating` lines can come in any order. The last two lines go to the error
stream, and the program ends with status 1.

## How a task is stopped

A task that is to be stopped stops at its next turn of a loop, its next call, or its
next wait, whichever comes first (`TOG-020`). It is never stopped between those points,
so a run of plain arithmetic is done whole.

When a task is stopped:

- What its open `with` blocks named is closed, and nothing else of the task runs
  (`TOG-021`).
- Every task of the blocks that the task itself started is stopped in the same way
  (`TOG-026`).
- A `change` or `change_at` that it is inside is finished first (`TOG-039`).
- A call to a library in a helper is abandoned, and the helper is replaced (`TOG-022`).
- A call to an `unsafe` library cannot be abandoned, so the block waits for that call to
  return (`TOG-023`). See [Access, crashes and unsafe](../interop/access-and-safety.md).

A stopped task gives no value and no error. The names its `const` would have made are
never read, because the block gives back an error and the statements after the block do
not run.

## A time limit

`clock.within(limit:, do:)` runs a function with a time limit. When the work ends within
the limit, the call gives its value or gives back its error (`TOG-024`). When the limit
passes first, the work is stopped as a task is, and the call fails with `TooSlow`
(`TOG-025`).

```lidra
goal Patience "Show work that is given a time limit."

module Patience for Patience

fn answer(clock: Clock, takes: Duration) -> Text {
  const work = fn() {
    clock.wait(takes)
    "done"
  }
  match clock.within(limit: 1.seconds, do: work) {
    text => text
    TooSlow => "gave up"
  }
}

test answer(clock: Clock.mock(), takes: 200.milliseconds) == "done"
test answer(clock: Clock.mock(), takes: 5.seconds) == "gave up"
```

With a mock clock neither test takes any real time (`TOG-041`). In a WebAssembly
program, the limit is tested at every point where a task can be stopped (`TOG-053`).

## Queues

A `Queue<T>` carries items from the tasks that put them to the tasks that take them.
`T` is a type that keeps `Data`, so a queue of functions is refused:

```text
x.lid:6:39: make_queue needs data, and a function is not data
    const line: Queue<fn(Int) -> Int> = Queue(limit: 2)
                                        ^
```

| Operation | Behavior | Spec |
|---|---|---|
| `Queue(limit: n)` | Makes an empty queue that holds at most `n` items. | |
| `queue.put(item)` | Adds the item at the end. Waits while the queue holds as many items as its limit. | `TOG-030` |
| `for item in queue` | Takes items in the order they were put. Waits while the queue is empty. Ends once `finish` has been called and every item has been taken. | `TOG-031` |
| `queue.finish()` | Says that no more items come. | `TOG-031` |
| `queue.waiting` | How many items the queue holds. | |

Where one task puts into a queue and one task takes from it, and neither waits for
anything else, the taking task gets the same items in the same order on every run
(`TOG-034`).

Two mistakes with a queue are bugs.

A `put` after `finish` (`TOG-032`):

```lidra
goal Finished "Show a put after finish."

module Finished for Finished

fn main(terminal: Terminal) {
  const line: Queue<Int> = Queue(limit: 2)
  line.put(1)
  line.finish()
  line.put(2)
  terminal.print("{line.waiting}")
}
```

```console
$ lidra run finished.lid
finished.lid:9:3: line.put(2) comes after this queue was finished
```

Every task of the program waiting on a queue, with no block holding a task that gave
back an error (`TOG-033`). The message names the line that each task waits on:

```lidra
goal Stuck "Show a program whose tasks all wait."

module Stuck for Stuck

fn main(terminal: Terminal) {
  const line: Queue<Int> = Queue(limit: 1)
  var sum = 0
  for number in line { sum += number }
  terminal.print("{sum}")
}
```

```console
$ lidra run stuck.lid
stuck.lid:8:17: every task is waiting on a queue, so none can go on
  waiting at stuck.lid:8:17: line
```

Both end the program with status 1.

## Locked values

A `Locked<T>` holds one value that several tasks may read and change. `T` keeps `Data`.
A `Locked` is the only value in the language that two tasks can both change, so each one
says why it exists.

| Operation | Behavior | Spec |
|---|---|---|
| `Locked(start:, why:)` | Makes one that holds `start`. `why` is a text that is not empty. | `TOG-035` |
| `locked.value` | The value as it was between two changes, never in the middle of one. | `TOG-044` |
| `locked.change(by)` | Replaces the value with what `by` gives for it. | `TOG-036` |
| `locked.change_at(place, by)` | For a `Locked` list or map: changes one part. Two tasks changing parts held apart from each other do not wait for one another. | `TOG-037` |

When several tasks change one `Locked` at once, every change is applied exactly once,
each to the result of another or to the start (`TOG-036`). No change is lost, and no
change sees half of another.

The static rules:

- A `Locked` made without a reason, or with an empty one, is refused (`TOG-035`).
  `lidra intent` lists each `Locked` of a file with its line and reason.
- The function given to `change` or `change_at` only computes. One that can fail, takes
  access, or uses a queue or another `Locked` is refused (`TOG-038`).

```text
x.lid:6:16: this Locked does not say why its data must be shared
    const seen = Locked(start: 0, why: "")
                 ^
```

```text
x.lid:7:15: change takes a function that cannot fail, but this one can fail with DivideByZero
    seen.change(fn(n) { try n.quotient(parts) })
                ^
```

```text
x.lid:8:15: a change only computes, and this one uses other, a Locked<Int>
    seen.change(fn(n) { n + other.value })
                ^
```

```text
x.lid:7:15: a change only computes, and this one uses terminal, a Terminal
    seen.change(fn(n) {
                ^
```

:::why
A change that only computes cannot wait for anything, so two tasks that each hold a
`Locked` can never wait for one another. That rules out the deadlock of two locks taken
in opposite orders, at the price of doing the slow work outside the change.
:::

## Example

The file below uses each of the forms on this page. Its six tests pass.

```lidra
goal Tasks "Show tasks, queues and locked values."
  rule in_order "Results stand in the order of the list, whichever task ends first."
  rule every_count "No count is lost when many tasks count at once."

module Tasks for Tasks

error TooLong(word: Text) "\"{word}\" is too long."

fn length(word: Text) -> Int fails TooLong {
  const size = word.characters.count
  if size > 5 { fail TooLong(word) }
  size
}

fn lengths(words: List<Text>) -> List<Int> fails TooLong
  keeps in_order
{
  try words.map_together(length, limit: 2)
}

fn both(left: Text, right: Text) -> Int fails TooLong {
  together {
    const first = try length(left)
    const second = try length(right)
  }
  first + second
}

fn counted(words: List<Text>) -> Int
  keeps every_count
{
  const seen = Locked(start: 0, why: "Every task adds the words it saw.")
  words.each_together(fn(word) {
    seen.change(fn(count) { count + word.characters.count })
  })
  seen.value
}

fn relayed(words: List<Text>) -> List<Text> {
  const line: Queue<Text> = Queue(limit: 2)
  const send = fn() {
    for word in words { line.put(word.uppercase()) }
    line.finish()
  }
  together {
    send()
    const heard = taken(line)
  }
  heard
}

fn taken(line: Queue<Text>) -> List<Text> {
  var all: List<Text> = []
  for word in line { all = all.add(word) }
  all
}

test in_order: lengths(["tea", "milk", "a"]) == [3, 4, 1]
test lengths(["tea", "marmalade", "porridge"]) fails TooLong("marmalade")
test both(left: "tea", right: "milk") == 7
test both(left: "marmalade", right: "porridge") fails TooLong("marmalade")
test every_count: counted(["tea", "milk", "cake", "jam"]) == 14
test relayed(["tea", "milk", "jam"]) == ["TEA", "MILK", "JAM"]
```

```console
$ lidra intent tasks.lid
goal Tasks: Show tasks, queues and locked values.
  rule in_order: Results stand in the order of the list, whichever task ends first.
    kept by fn lengths
    proved by the test on line 58, in every order
  rule every_count: No count is lost when many tasks count at once.
    kept by fn counted
    proved by the test on line 62
shared on line 32: Every task adds the words it saw.
```

## See also

- [Doing things at once](../guide/at-once.md)
- [Queue, Locked, Pool and Ref](../library/tasks.md)
- [Race tests](../testing/race-tests.md)
- [Expressions](../reference/expressions.md)
- [Evaluation, errors and bugs](../reference/evaluation.md)
- [WebAssembly](../platforms/webassembly.md)
