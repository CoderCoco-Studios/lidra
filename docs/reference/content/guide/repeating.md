---
title: "Repeating: for and while"
summary: How to loop over lists, maps, ranges and text with for, loop on a condition with while, leave early, and write functions that call themselves.
---

Lidra has two loops. `for` runs a block once for each item of something. `while` runs a block as long as a condition holds. A third way to repeat, a function that calls itself, is allowed where the data is nested, and is marked so that it cannot happen by accident.

## for

```lidra
module Counts "Add up what a tea shop sold."

fn main(terminal: system.Terminal) {
  const names = ["Ann", "Bo", "Cy"]
  const stock = ["tea": 3, "cake": 12]
  var letters = 0
  for name in names { letters += name.characters.count }
  terminal.print("{letters}")
  for at, name in names { terminal.print("{at}: {name}") }
  for item, count in stock { terminal.print("{item} x {count}") }
  for item in stock.keys() { terminal.print(item) }
  for n in 1 to 3 { terminal.print("{n}") }
  for n in 0 until names.count { terminal.print("{n}") }
  for letter in "tea".characters { terminal.print(letter) }
  for seen in Set([2, 1, 2]) { terminal.print("{seen}") }
}
```

```console
$ lidra run counts.lid
7
0: Ann
1: Bo
2: Cy
tea x 3
cake x 12
tea
cake
1
2
3
0
1
2
t
e
a
2
1
```

`for name in collection` gives `name` each item in turn. What "each item" means depends on what you loop over:

| Looping over | One name gives | Two names give | Order |
| --- | --- | --- | --- |
| A list | Each item | The position from 0, and the item | The list's order |
| A map | Each key | The key and its value | The order keys were first added |
| A set | Each item | Not allowed | The order items were first added |
| A range, `1 to 3` or `0 until n` | Each whole number | Not allowed | From the start upward |
| A queue | Each item as it is taken | Not allowed | The order items were put |

A [`Pool`](pointers.md) can be looped over as well, and a [`Queue`](at-once.md) loop ends when the queue is finished.

Two names for something that has no second part is a problem: `a range gives one name, not two`.

The loop's names are fixed for each turn, like a `const`, and each must be used. For a loop that only counts turns, write `_`:

```text
counts.lid:4:7: n is never used
    for n in 1 to 3 { terminal.print("again") }
        ^
  try: _ in its place, or take it out
```

### Text is not a collection

A `Text` cannot be looped over directly, because it has two lengths and so two ideas of "each item". Name the one you mean:

```text
counts.lid:4:17: for cannot go through a Text. Its characters can be, with "tea".characters
    for letter in "tea" { terminal.print(letter) }
                  ^
```

### The collection is fixed when the loop starts

A loop goes through the collection as it was when the loop began. Giving the variable a new value inside the loop does not change what the loop visits:

```lidra
fn main(terminal: system.Terminal) {
  var names = ["Ann", "Bo"]
  for name in names { names = names.add("{name} again") }
  terminal.print(names.join(", "))
}
```

```console
$ lidra run counts.lid
Ann, Bo, Ann again, Bo again
```

The loop ran twice, once for each name that was there at the start. This follows from [values never changing](changing-data.md): the loop holds the list it was given, and `names` now holds another one.

### A loop gives no value

`for` and `while` are statements. They cannot stand where a value is expected:

```text
counts.lid:4:15: for gives no value, so it stands on a line of its own
    const all = for n in 1 to 3 { n * 2 }
                ^
```

To build something in a loop, change a `var`. To transform a whole list, the functions on [List](../library/lists.md) are usually shorter:

```lidra
fn main(terminal: system.Terminal) {
  const sold = [3, 5, 2]
  var total = 0
  var most = 0
  for count in sold {
    total += count
    if count > most { most = count }
  }
  const doubled = sold.map(fn(count) { count * 2 })
  const big = sold.filter(fn(count) { count > 2 })
  terminal.print("{total} {most} {doubled.sum()} {big.count}")
}
```

```console
$ lidra run counts.lid
10 5 20 2
```

The standard library has `map`, `filter`, `sum`, `any`, `all` and `find`, and it has no `reduce` or `fold`. A running result is a `for` that changes a `var`, which says the same thing with names for the parts.

### Looping over something that can fail part way

Some sources can fail between items, such as the lines of a file that is read as the loop goes. Such a loop needs `try` after `in`. When a step fails, the loop ends and the function gives back the error:

```lidra
fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, FileError
{
  try files.write_text(name: "sold.txt", text: "tea\ncake\n")
  try with source = files.open("sold.txt") {
    for position, line in try source.lines() {
      terminal.print("{position + 1}: {line}")
    }
  }
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run counts.lid
1: tea
2: cake
```

Without the `try`: `source.lines() can fail with FileError, so it needs try or match`. [Opening and closing with with](closing-things.md) covers the `with` block.

## while

`while` tests its condition before each turn, and ends when it does not hold:

```lidra
fn main(terminal: system.Terminal) {
  var total = 135
  var steps = 0
  while total > 100 {
    total -= 10
    steps += 1
  }
  terminal.print("{total} after {steps} steps")
  var rest = [3, 4, 0, 5]
  var sum = 0
  while rest is [first, ..others] and first != 0 {
    sum += first
    rest = others
  }
  terminal.print("{sum}")
}
```

```console
$ lidra run counts.lid
95 after 4 steps
7
```

The condition can use [`is`](operators.md#is-for-testing-a-pattern), and the names its pattern makes are available in the block. The second loop above takes items off the front of a list until the list is empty or an item is zero.

There is no separate endless loop and no `do ... while`. Write `while true` and leave with `break`:

```lidra
fn main(terminal: system.Terminal) {
  var n = 0
  while true {
    n += 1
    if n * n > 50 { break }
  }
  terminal.print("{n}")
}
```

## break and continue

`break` ends the nearest loop around it. `continue` starts that loop's next turn.

```lidra
fn main(terminal: system.Terminal) {
  const lines = ["tea 2", "", "cake 1", "stop", "milk 4"]
  var kept: List<Text> = []
  for line in lines {
    if line == "" { continue }
    if line == "stop" { break }
    kept = kept.add(line)
  }
  terminal.print(kept.join(", "))
}
```

```console
$ lidra run counts.lid
tea 2, cake 1
```

Both belong to a loop in the same function. Outside a loop, or inside a function value whose loop is outside it, they are a problem:

```text
counts.lid:5:3: break leaves a loop, and there is none here
    break
    ^
```

There are no labels. To leave two loops at once, move them into a function and use `return`, or carry a flag out of the inner loop.

`break` and `continue` can also stand on the right of [`else`](operators.md#else-for-a-missing-value): `const name = names[at] else break`.

### Code that can never run

A statement after one that always leaves, by `return`, `break`, `continue`, `fail` or `bug`, is a problem:

```text
counts.lid:6:5: this never runs, because return always leaves before it
      const unused = 1
      ^
```

## Functions that call themselves

A function that calls itself, directly or through other functions, must be marked `recursive` and must say where it stops:

```lidra
type Sum = Number(value: Decimal) | Both(left: Sum, right: Sum)

recursive fn worth(sum: Sum) -> Decimal
  ends "At a number, which holds no other sum."
{
  match sum {
    Number(value) => value
    Both(left, right) => worth(left) + worth(right)
  }
}

recursive fn count_down(from: Int, so_far: Int) -> Int
  ends "At zero."
{
  if from <= 0 {
    so_far
  } else {
    count_down(from: from - 1, so_far: so_far + from)
  }
}

fn main(terminal: system.Terminal) {
  const sum = Both(
    left: Number(2),
    right: Both(left: Number(3), right: Number(4)),
  )
  terminal.print("{worth(sum)}")
  terminal.print("{count_down(from: 10_000_000, so_far: 0)}")
}
```

```console
$ lidra run counts.lid
9
50000005000000
```

`worth` walks a [type that contains itself](types.md#types-that-contain-themselves), which is what recursion is for. The `ends` line is a sentence for the reader, and `lidra intent` lists every one:

```console
$ lidra intent counts.lid
module Counts: Add up what a tea shop sold.
fn worth ends: At a number, which holds no other sum.
fn count_down ends: At zero.
```

The checker enforces the marking in four ways.

An unmarked function that can lead back to itself:

```text
counts.lid:3:4: count_down calls itself. Use a loop, or mark it recursive if its data is nested
  fn count_down(from: Int) -> Int {
     ^
```

A marked function that cannot:

```text
counts.lid:3:1: double is marked recursive, but never calls itself
  recursive fn double(n: Int) -> Int
  ^
```

A recursive function with no `ends` line:

```text
counts.lid:3:14: nothing says where count_down stops calling itself. Add a line such as ends "At zero."
  recursive fn count_down(from: Int) -> Int {
               ^
```

And a function whose `ends` line cannot be true, because no path through it ends without another call:

```text
counts.lid:3:14: forever says where it ends, but every way through it calls itself again
  recursive fn forever(n: Int) -> Int
               ^
```

The checker does not prove that the sentence after `ends` is true. It checks that a way out exists, and leaves the sentence for the reader to judge.

:::why
A reader often misses an unmarked recursive call, and it may not stop. Nested data cannot be walked without recursion, so Lidra allows it, makes it visible on the function's first line, and asks for the one fact a reader most needs: where it ends.
:::

### Functions that call each other

When functions call each other in a circle, each is marked `recursive`, and at least one function of the circle has an `ends` line:

```lidra
recursive fn is_even(n: Int) -> Bool
  ends "At zero."
{
  if n == 0 { true } else { is_odd(n - 1) }
}

recursive fn is_odd(n: Int) -> Bool {
  if n == 0 { false } else { is_even(n - 1) }
}

fn main(terminal: system.Terminal) {
  terminal.print(if is_even(1_000_000) { "even" } else { "odd" })
}
```

```console
$ lidra run counts.lid
even
```

### Calls in last position become loops

When a recursive call is the last thing a function does, the program runs it as a loop and uses no more call space however often it repeats. `count_down` above calls itself ten million times, and `is_even` and `is_odd` call each other a million times, without growing the stack. The same holds when `recursive` functions call each other as their last step. A call inside an open `with` block is not in last position.

A call that is not last does use call space. In `1 + depth(n - 1)` the addition happens after the call returns. Recursion that goes too deep is reported as a bug with a clear message, not a crash:

```console
$ lidra run counts.lid
counts.lid:3:14: depth calls itself more than 10,000 calls deep. Use a loop
  module Counts: Add up what a tea shop sold.
```

For counting and for going through a flat list, use a loop. Keep recursion for data that is nested.

## See also

- Next: [Errors](errors.md)
- [Choosing: if and match](choosing.md), patterns used in `while ... is`
- [Doing things at once](at-once.md), running the turns of a loop side by side
- [List](../library/lists.md), `map`, `filter` and the other list functions
- [Statements](../reference/statements.md), the exact rules of `for`, `while`, `break` and `continue`
- [Declarations](../reference/declarations.md), `recursive` and `ends`
