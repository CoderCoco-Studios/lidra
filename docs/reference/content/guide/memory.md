---
title: Memory
summary: How Lidra frees memory without a garbage collector or ownership rules, when values are copied, and what happens when calls nest too deep.
---

Lidra code says nothing about memory. There is nothing to free, no pointer, no ownership or borrowing to declare, and no pause while a collector runs. You can write Lidra for a long time without reading this page.

It is here for the questions that come up later: when is a value copied, why does "every change gives a new value" not make programs slow, what does a deep recursion do, and what does all this cost.

## The short answers

| Question | Answer |
| --- | --- |
| Who frees memory? | The program itself, right after the last use of each value |
| Are there pauses for collection? | No |
| When is data copied? | Only when somebody could notice the difference |
| Can circular data leak? | No. Lidra's own data cannot form a circle |
| What if calls nest too deep, or memory runs out? | A bug with a clear message, never a crash |

## How memory is freed

Every text, list, map, record and function value that is too big to pass directly carries a count of how many places hold it. The compiler works out where each value is used for the last time and lowers the count there. When the count reaches zero, the memory is freed at once, before the next statement runs. This is reference counting, placed by the compiler.

`Bool` values and numbers carry no count and are copied directly. A list of numbers holds them side by side.

Two consequences:

- **Memory use is steady.** A loop whose turns each let go of what they made does not grow, however many turns it runs. A terminal app's memory does not grow with the number of lines typed.
- **Freeing a long chain takes no call space.** A value nested a million deep is freed without a deep recursion inside the runtime.

```lidra
type Chain = End | Link(value: Int, rest: Chain)

fn chain(length: Int) -> Chain {
  var made = End
  for n in 1 to length { made = Link(value: n, rest: made) }
  made
}

fn main(terminal: system.Terminal) {
  const long = chain(1000000)
  terminal.print("The chain starts with {head(long)}.")
}
```

```console
$ lidra run tree.lid
The chain starts with 1000000.
```

The chain of a million links is built, used, and freed when `main` ends.

## Why nothing is left behind

Counting has one well-known weakness: things that point at each other in a circle never reach zero. Lidra's data cannot form a circle, because a value is built only from values that already exist, and never changes afterwards. Each construct that might break this is closed:

| Construct | Why it cannot close a circle |
| --- | --- |
| Record, case, list, map | Built from finished values, and fixed from then on |
| `var` and `state` | A place that holds a value, not a value. Nothing can point at it |
| Changing in place | Done only when nothing else holds the value, so it cannot be put inside itself |
| Function value | Keeps copies of fixed values only. It cannot use a `var`, and it cannot use its own name |
| `Queue`, `Locked` | They change, but hold only data, and neither of them is data |
| `Pool` and `Ref` | A `Ref` is a position and a number, and holds nothing in memory |

The rule for function values is the one you will meet in practice. A function value cannot use a `var` of the function that made it:

```lidra
export fn counter() -> fn() -> Int {
  var count = 0
  count += 1
  fn() { count }
}
```

```text
probe.lid:6:10: count is a var, so a function value cannot use it. Give its value to a const first
    fn() { count }
           ^
  module Probe: Count calls.
```

Write `const now = count` and use `now`. The function value then keeps a copy of a fixed value. In the same way, a function value cannot call itself:

```text
self.lid:5:28: step cannot use itself. Make it a recursive fn with a name
      if k <= 0 { 0 } else { step(k - 1) }
                             ^
  module Self: A function value that names itself.
```

A named `fn` is code, not a counted value, so a `recursive fn` is fine.

:::why
A `var` that a function value could hold would be a changing place that values can point at. That is how both circles and data races begin. Ruling it out costs a `const` line now and then, and removes the need for a cycle collector and for weak references.
:::

Things that really must point at each other go in a [`Pool`](pointers.md), where the links are plain data.

One case stays open: a function given to another language's library, which that library keeps, can hold a handle to something that holds the function. Both then stay until the helper ends or the library lets go. See [Classes and callbacks](../interop/classes-and-callbacks.md).

## Why values are not slow

"Every change gives a new value" sounds like copying a whole list to add one item. The count prevents that. When a value's only holder is about to let it go, nobody could notice it changing, so it is changed in place.

| Code | What happens |
| --- | --- |
| `basket = basket.add(line)` | Changed in place |
| `order.note = None`, where nothing else holds `order` | Changed in place |
| `const before = basket`, then `basket = basket.add(line)` | One copy, since `before` must stay as it was. The next change is in place again |
| Passing a list to a function | No copy. The count goes up |
| Starting an [action](apps.md) | No copy. The state is copied only where the action changes it |
| Lending with [`shared`](pointers.md) | No copy, unless the function can fail after its first change |

```lidra
fn grown(start: List<Int>, more: Int) -> List<Int> {
  var list = start
  for n in 1 to more { list = list.add(n) }
  list
}
test before_stays {
  const before = [0]
  const after = grown(start: before, more: 3)
  before == [0] and after == [0, 1, 2, 3]
}

fn main(terminal: system.Terminal) {
  const big = grown(start: [], more: 1000000)
  terminal.print("{big.count} items, the last is {big.last() else 0}")
}
```

```console
$ lidra run grow.lid
1000000 items, the last is 1000000
```

The loop adds a million items to one list in place. In the test, `before` also holds the starting list, so the first `add` copies it once, and `before` stays `[0]`.

This means that you write the plain form, `list = list.add(n)`, and do not look for a "mutable" variant of a collection. There is none.

The method is the one published as Perceus and used by the Koka language.

## Between tasks

A count is normally changed by one thread, which is quick. When a value is given to another [task](at-once.md), it is marked as shared between tasks, and from then on its count changes in a way that is safe between threads. Only that value pays the higher cost. It is freed exactly once, after the last task lets it go, and it is still changed in place when one task alone holds it.

## Calls that nest too deep

Lidra counts how deep calls are nested. A depth past 10,000 calls is a bug, with a message that suggests a loop:

```lidra
recursive fn sum_to(n: Int) -> Int
  ends "At zero."
{
  if n <= 0 { 0 } else { n + sum_to(n - 1) }
}

recursive fn sum_from(n: Int, so_far: Int) -> Int
  ends "At zero."
{
  if n <= 0 { so_far } else { sum_from(n: n - 1, so_far: so_far + n) }
}
```

```console
$ lidra run deep.lid 5000
last step: 12502500
not last step: 12502500
$ lidra run deep.lid 1000000
last step: 500000500000
deep.lid:4:14: sum_to calls itself more than 10,000 calls deep. Use a loop
  module Deep: Add up the numbers from 1 to n in two ways.
```

`sum_from` calls itself as its last step, so it is compiled as a loop and adds nothing to the depth. It handles a million. `sum_to` still has an addition to do after each call returns, so each call nests, and it stops at the limit. The same holds for `recursive` functions that call each other as their last step.

The limit is a number of calls, not an amount of stack space. It is the same on every system and in WebAssembly, so a program cannot work on one machine and stop on another. Each task has its own count.

Running out of memory is a bug too. Neither is ever a crash: a bug in an app's action cancels the action and the app goes on, as [Errors](errors.md) describes.

:::why
The space a system gives for calls differs from one system to the next. With a limit in bytes, the same program would stop at different depths on Linux, Windows and in a browser.
:::

## Things outside memory

Files and connections are not closed by counting. They are closed by [`with`](closing-things.md), because closing can fail and somebody should hear of it.

A handle to a value that lives in another language's library is different: it lets go of that value when its count reaches zero, with nothing to write.

## What it costs

Nothing here is free, and the costs are these:

- Counting takes some time at each use that the compiler cannot prove away.
- A value held in two places is copied on its first change.
- Freeing a very large structure happens all at once, where its last use is.
- Work that is cut short, by a bug in an action or by stopping a task, does not give back the memory it held at that moment. Its files and connections are closed.
- Every call that could nest without limit pays for the depth count.

:::why
A collector that pauses uses more memory and would have to be built for native code and WebAssembly alike. Ownership and borrowing, as in Rust, is the quickest, but every function must state it, and agents and people both struggle with it. Freeing by hand is the largest source of security holes in C. Counting placed by the compiler asks nothing of the author, and the rule that values never change removes its one weakness.
:::

## See also

- [Pools and references](pointers.md), for things that point at each other
- [Changing data](changing-data.md), for how a changed value is written
- [Opening and closing with `with`](closing-things.md), the next page of the guide
- [Doing things at once](at-once.md), for tasks
- [Evaluation, errors and bugs](../reference/evaluation.md) in the language reference, for what a bug does
- [How code becomes a program](../platforms/compilation.md), for what the compiler produces
