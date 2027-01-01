---
title: Doing things at once
summary: How to run work side by side with together, map_together, queues and Locked values, and why the result is the same on every run.
---

Programs do things at once for two reasons: to use every processor, and to wait for several slow things together. Lidra has one construct for it, the `together` block, and a few library functions built on the same idea. There is no `async`, no `await`, and no way to start a task and walk away from it.

A *task* is one piece of work that runs beside others. This page shows how to start tasks, what happens when one fails, how to limit time, and how tasks hand data to each other.

Two properties make tasks safe to use without much thought:

- **Data never changes**, so two tasks cannot corrupt a value that both hold.
- **A task lives only inside the block that started it**, so no task is ever lost, and no error is ever swallowed.

## Different things at once: `together`

```lidra
module Stats "Sum up a table of numbers, using every processor."
  rule same_answer "Working side by side gives the same answer as working in order."

type Summary {
  sum: Int
  top: Int
  evens: Int
}

fn summary(cells: List<Int>) -> Summary
  keeps same_answer
{
  together {
    const sum = cells.sum()
    const top = cells.largest() else 0
    const evens = cells.filter(fn(n) { n.remainder(2) == 0 }).count
  }
  Summary(sum, top, evens)
}
test same_answer: summary([3, 8, 5, 2]) == Summary(sum: 18, top: 8, evens: 2)

fn main(terminal: system.Terminal) {
  const found = summary([3, 8, 5, 2])
  terminal.print("sum {found.sum}, top {found.top}, {found.evens} even")
}
```

```console
$ lidra run stats.lid
sum 18, top 8, 2 even
```

Each line of a `together` block is a task. All of them start together, and the block ends when every one has ended. The names that its `const` lines make can be used after the block, which is how results come out.

The rules of the block follow from the fact that its lines run side by side.

**Each line is a `const`, or a call that gives nothing.** Nothing else can stand there:

```text
probe.lid:8:5: each line of a together is a const, or a call that gives nothing
      seen = cells.count
      ^
  module Probe: Sum.
```

**A line cannot use a name that another line makes.** That would mean waiting for the other line, and then the two are not side by side:

```lidra
  together {
    const sum = cells.sum()
    const share = sum / cells.count
  }
```

```text
probe.lid:6:19: sum is made by another line of this together, so it may not be there yet. Put this line after the block
      const share = sum / cells.count
                    ^
  module Probe: Sum.
```

**A line cannot change a `var` from outside the block.** It sees such a `var` as it was when the block began. Lending one with `shared` is refused too:

```text
probe.lid:9:17: seen is outside this together, and its lines cannot change it
      bump(shared seen, by: cells.count)
                  ^
  module Probe: Sum.
```

**`return`, `break` and `continue` cannot leave the block.** `fail` and `try` can, as the next sections show.

```text
probe.lid:6:38: return cannot leave a together. A line gives its value, or an error
      const top = cells.largest() else return 0
                                       ^
  module Probe: Sum.
```

:::why
A task that is started and left, as with Go's `go` statement, hides its errors and holds on to memory, and nobody knows when it ends. Tying a task to a block, called structured concurrency elsewhere, means that when the block is over, everything it started is over.
:::

## Waiting looks like any other call

A function that waits for the network or the clock is written and called like every other function. Two requests go out at once like this:

```lidra
fn load(net: system.Network, id: Int) -> Page fails NetworkError
  keeps first_error
{
  together {
    const customer = try net.get("https://shop.example/customers/{id}")
    const orders = try net.get("https://shop.example/orders/{id}")
  }
  Page(customer, orders)
}
```

:::why
`async` and `await` split functions into two kinds, and a function of one kind cannot call the other directly. In Lidra nothing has to be written twice, and adding a slow call deep inside a program changes no signature above it.
:::

## The same thing to many: `map_together`

```lidra
module Squares "Square numbers, several at a time."
  rule in_order "Results come in the order of the list."

error TooLarge(n: Int) "{n} is too large to square here."

fn square(n: Int) -> Int fails TooLarge {
  if n > 1000 { fail TooLarge(n) }
  n * n
}

fn squares(numbers: List<Int>) -> List<Int> fails TooLarge
  keeps in_order
{
  try numbers.map_together(square, limit: 2)
}
test in_order: squares([4, 1, 3]) == [16, 1, 9]
test squares([1, 5000, 2, 9000]) fails TooLarge(5000)
```

Three functions of a list run one task for each item:

| Function | Does |
| --- | --- |
| `list.map_together(work)` | Gives the list of results, in the order of the list, whichever task finished first |
| `list.each_together(work)` | The same for work that gives nothing back |
| `list.change_each_together(work)` | Gives the list with each item replaced by its result. Each task takes its own stretch of the list and changes it in place, so nothing is copied |

`map_together` and `each_together` take an optional `limit`, the number of tasks that may run at once. Use it to be gentle with a service: `addresses.map_together(fetch, limit: 8)`. Without it, Lidra picks a number that suits the machine.

The tasks of these functions follow every rule on this page, with the order of the list in place of the order of the lines.

## When one task fails

A task fails by giving back an error with `fail` or `try`. The whole block, or the whole `map_together`, then gives back one error:

- Tasks **after** the failed one in the code are stopped at once.
- Tasks **before** it carry on computing, because running in order would have reached them first. They are stopped as soon as they wait for something: a queue, the clock, the network, typed input, or a library in a helper.
- The block gives back the error of the **earliest task in the code** that failed, not of the one that happened to fail first.

The second test above shows it. Both 5000 and 9000 are too large, and the error is always `TooLarge(5000)`, whichever task ran first. In the `load` function of the previous section, if both requests fail, the error is the first line's.

A [bug](errors.md) in a task is treated in the same way, and takes effect only if its task is the earliest that failed.

This gives the rule that makes tasks predictable: **tasks that only compute give the same answer, or the same error, as running them one after the other.**

:::why
"The first error to happen" depends on which task was quicker, so the same program would fail in different ways on different runs. The earliest in the code is the error you would get without tasks, and it is the same every time.
:::

## Stopping, and limits on time

A task can be stopped at each turn of a loop, at each call, and whenever it waits. Its [`with` blocks](closing-things.md) close, and nothing else in it runs. What the task already did outside the program, such as a message it sent, stays done.

Nothing in Lidra gives up by itself. A limit on time is written out, with a function of the clock:

```lidra
fn load_soon(net: system.Network, clock: system.Clock, id: Int) -> Page
  fails NetworkError, TooSlow
  keeps never_stuck
{
  try clock.within(
    limit: 5.seconds,
    do: fn() { try load(net, id) },
  )
}
test never_stuck {
  const net = system.Network.mock(
    ["https://shop.example/customers/7": "Ann"],
    never_answers: ["https://shop.example/orders/7"],
  )
  const clock = system.Clock.mock()
  match load_soon(net, clock, id: 7) {
    _ => false
    NetworkError => false
    TooSlow => true
  }
}
```

`clock.within(limit:, do:)` runs the function it is given. If the function ends within the limit, the call gives its value or its error. If the limit passes first, the work is stopped, with every task it started, and the call fails with `TooSlow`.

The test needs no real waiting. A mock clock moves only when no task can go on without it, and then jumps to the earliest time any task waits for.

## What tasks may share

| Thing | Shared between tasks | Notes |
| --- | --- | --- |
| Data | Freely | It never changes |
| An access, such as a `system.Terminal` or `system.Files` | Yes | Each call is done whole, but the order of calls from different tasks can differ from run to run, so one task should own it |
| A `Queue` | Yes | For handing data from one task to another |
| A `Locked` value | Yes | For the rare data that several tasks must change |
| A `var` of the surrounding function | No | A task sees its value from when the block began |

## Handing data over: `Queue`

A `Queue<T>` hands items from one task to another while both run.

```lidra
module Pipeline "Count the words of many lines while they are still being read."
  rule all_counted "Every line that is read is counted exactly once."
  choice one_reader "One task reads and one counts, joined by a queue. A list of all lines lost: it would hold the whole input in memory."

fn feed(lines: List<Text>, into: Queue<Text>) {
  for line in lines { into.put(line) }
  into.finish()
}

fn count_words(from: Queue<Text>) -> Int
  keeps all_counted
{
  var words = 0
  for line in from { words += line.words().count }
  words
}

fn counted(lines: List<Text>) -> Int
  keeps one_reader
{
  const waiting: Queue<Text> = Queue(limit: 2)
  together {
    feed(lines, into: waiting)
    const words = count_words(waiting)
  }
  words
}
test all_counted: counted(["one two", "three", "four five six"]) == 6
test one_reader: counted([]) == 0
```

| Code | Does |
| --- | --- |
| `Queue(limit: 2)` | Makes a queue that holds at most two items. The type of its items comes from where it is used, here the annotation `Queue<Text>` |
| `queue.put(item)` | Adds an item. Waits while the queue is full |
| `for item in queue` | Takes items in the order they were put. Waits while the queue is empty, and ends once `finish` has been called and every item has been taken |
| `queue.finish()` | Says that nothing more will be put |
| `queue.waiting` | How many items are in it now |

The `limit` keeps a fast producer from filling memory: it waits until the consumer has caught up. A queue holds only data.

A queue with one task putting and one taking gives the same items in the same order on every run. When several tasks put into one queue, the order of their items is not fixed.

Two mistakes with queues are bugs, found while the program runs:

- **Putting after `finish`.**
- **Everyone waiting.** If every task of the program is waiting on a queue, none can ever go on. The program stops and names the lines they wait on:

```lidra
fn main(terminal: system.Terminal) {
  const lines: Queue<Text> = Queue(limit: 1)
  for line in lines { terminal.print(line) }
}
```

```console
$ lidra run probe.lid
probe.lid:5:15: every task is waiting on a queue, so none can go on
  waiting at probe.lid:5:15: lines
  module Probe: Wait for ever.
```

## Data that several tasks change: `Locked`

Most programs never need this. One task that changes its own data copies nothing, as [Memory](memory.md) explains, and `change_each_together` covers the case where each task can take its own part of a list.

What is left is several tasks changing any part of one thing. That is a `Locked` value, and it must say why it exists:

```lidra
fn tally(lines: List<Text>) -> Map<Text, Int>
  keeps nothing_missed
{
  const seen: Locked<Map<Text, Int>> = Locked(
    start: [:],
    why: "Any task may meet any word, so the tasks cannot each take a part.",
  )
  lines.each_together(fn(line) {
    for word in line.words() {
      seen.change(fn(counts) { one_more(counts, word) })
    }
  })
  seen.value
}

fn one_more(counts: Map<Text, Int>, word: Text) -> Map<Text, Int> {
  counts.joined([word: (counts[word] else 0) + 1])
}
```

| Code | Does |
| --- | --- |
| `Locked(start:, why:)` | Makes one that holds `start`. `why` is a reason in words, and cannot be empty |
| `locked.value` | The value as it was between two changes, never in the middle of one |
| `locked.change(by)` | Replaces the whole value with what the function gives for it |
| `locked.change_at(place:, by:)` | For a `Locked` list or map: changes one item, by its position or key. Tasks that change different parts do not wait for each other |

The data can be reached only through the `Locked`, so forgetting the lock is impossible. Every change is applied exactly once, each to the result of another.

The function given to `change` or `change_at` runs while the lock is held, so it must be short and sure. It cannot fail, take an access, or use a queue or another `Locked`. Tasks can therefore never block each other for ever:

```text
probe.lid:13:17: change takes a function that cannot fail, but this one can fail with Odd
      seen.change(fn(n) { try next(n) })
                  ^
  module Probe: Count.
```

A `Locked` without a reason is refused, and `lidra intent` lists each one with its line and reason, so that a reviewer sees every place where tasks share changing data:

```text
probe.lid:4:16: this Locked does not say why its data must be shared
    const seen = Locked(start: 0, why: "")
                 ^
  module Probe: Count.
```

```console
$ lidra intent tally.lid
module Tally: Count how often each word appears, with several tasks counting.
  rule nothing_missed: Every word is counted exactly once.
    kept by fn tally
    proved by the test on line 18, in every order
shared on line 7: Any task may meet any word, so the tasks cannot each take a part.
```

:::note
`Locked` and `shared` are different things. `Locked` is a value that several tasks change. `shared` lends one variable to one function for one call, and never reaches another task. See [Pools and references](pointers.md).
:::

## Unlucky orders, and how tests find them

Lidra rules out the data race, where two tasks touch one piece of memory at the same moment. It cannot rule out an unlucky order, where each step is right but another task gets in between two of them:

```lidra
fn buy(sold: Locked<List<Text>>, name: Text)
  keeps never_oversold
{
  if sold.value.count < seats {
    sold.change(fn(all) { all.add(name) })
  }
}
test never_oversold {
  const sold: Locked<List<Text>> = Locked(
    start: [],
    why: "Every buyer's task adds to the one list of sold seats.",
  )
  together {
    buy(sold, name: "Ana")
    buy(sold, name: "Ben")
  }
  sold.value.count == 1
}
```

Looking and changing are two steps here, and two buyers can both look before either changes. A test decides which task goes next, so it tries the test in many orders of its tasks, without being asked, and always the same ones:

```console
$ lidra test tickets.lid
tickets.lid:22:3: test failed in one order of its tasks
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
  module Tickets: Sell the seats of a small hall.
```

The fix is to look and change in one step, inside the function given to `change`:

```lidra
fn buy(sold: Locked<List<Text>>, name: Text)
  keeps never_oversold
{
  sold.change(fn(all) {
    if all.count < seats { all.add(name) } else { all }
  })
}
```

In a test, tasks do not run on real threads. In the first order, each task runs until it ends or must wait, and then the first task in the code that can run goes on. Other orders follow, up to 100 for each test. When a test has fewer orders than that, all are tried, and `lidra intent` says `in every order` beside the rule, as in the output for `tally.lid` above. [Race tests](../testing/race-tests.md) describes the orders and `lidra test --race`.

## What can differ between two runs

Only three things:

1. What an access brings in from outside.
2. The order in which different tasks reach one queue, one `Locked` value or one outside thing such as the terminal.
3. Whether a time limit runs out.

Everything else is the same on every run.

## Tasks and apps

An [app](apps.md) runs its actions one at a time, in the order they arrive. An action has no access and cannot wait, so it is quick. Slow work happens before the action, in the function that decides which action to run, or in a job beside the app. [Slow work: jobs](../screens/slow-work.md) covers jobs.

## How tasks run

In a native program, tasks run on the operating system's threads, taken from a pool that grows when tasks are waiting. Hundreds of waiting tasks are fine.

In a web page, tasks take turns: the browser suspends a task that waits, and another goes on. In a `.wasm` file for the command line, the tasks of a block run one after the other, in the order of the code. The answer is the same, and a time limit still works. Tasks that share a queue must take turns, so a program that makes a `Queue` is not built as such a file, and `lidra check` already says so on its last line:

```console
$ lidra build pipeline.lid --wasm
pipeline.lid:21:32: in a .wasm file for the command line, tasks run one after another, so a Queue would never be read
    const waiting: Queue<Text> = Queue(limit: 2)
                                 ^
  module Pipeline: Count the words of many lines while they are still being read.
```

[WebAssembly](../platforms/webassembly.md) has the details.

## See also

- [Tasks and shared values](../reference/concurrency.md) in the language reference, for the exact rules
- [Queue, Locked, Pool and Ref](../library/tasks.md) in the standard library
- [Race tests](../testing/race-tests.md), for orders of tasks and `--race`
- [Opening and closing with `with`](closing-things.md), for what happens to open files when a task is stopped
- [Memory](memory.md), for why changing your own data copies nothing
- [Pools and references](pointers.md), the next page of the guide
