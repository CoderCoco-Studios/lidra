---
title: Timing code
summary: The speed declaration and lidra speed, which time a piece of code and compare it with the last run, and the time limit after which a test counts as stuck.
---

Tests answer whether code is right. A `speed` answers how long it takes. It is a
declaration beside the tests: a few words and a block. `lidra speed` runs each one many
times in a program built the way a finished one is, and prints the time beside the time of
the last run on the same machine.

A speed is a question, never a claim. It cannot pass or fail, and no other command runs it.

The last section of this page is about the other way time meets tests: the limit after
which a running test counts as stuck.

## A first speed

```lidra
goal Totals "Add up a year of orders."
  rule adds_all "Every order is counted once."

module Totals for Totals

type Order {
  day: Int
  cents: Int
}

fn year() -> List<Order> {
  var orders: List<Order> = []
  for day in 1 to 365 {
    for nth in 1 to 20 { orders = orders.add(Order(day, cents: day * nth)) }
  }
  orders
}

fn total(orders: List<Order>) -> Int
  keeps adds_all
{
  orders.map(fn(order) { order.cents }).sum()
}
test adds_all: total([Order(day: 1, cents: 5), Order(day: 2, cents: 7)]) == 12

fn by_day(orders: List<Order>) -> Map<Int, Int> {
  var days: Map<Int, Int> = [:]
  for order in orders {
    days[order.day] = (days[order.day] else 0) + order.cents
  }
  days
}
test by_day([Order(day: 1, cents: 5), Order(day: 1, cents: 7)]) == [1: 12]

speed "a year of orders, added up" { total(year()) }

speed "a year of orders, by day" { by_day(year()) }

fn main(terminal: Terminal) { terminal.print("{total(year())}") }
```

```console
$ lidra speed totals.lid
a year of orders, added up  25.1 µs ± 0.7 µs
a year of orders, by day    82.5 µs ± 1.0 µs
```

Each line gives the words of a speed, the middle time of its runs (the median), and how
much the runs vary. Times are shown in the unit that keeps them short: `ns`, `µs`, `ms` or
`s`.

Run it again, and each line also shows the last time on this machine:

```console
$ lidra speed totals.lid
a year of orders, added up  26.2 µs ± 0.4 µs  (last time 25.1 µs ± 0.7 µs)
a year of orders, by day    83.8 µs ± 1.0 µs  (last time 82.5 µs ± 1.0 µs)
```

That comparison is the point. Change the code, run `lidra speed`, and read whether the
change is larger than the spread after `±`. A difference inside the spread, as here, is
noise.

## The speed declaration

```lidra
speed "a year of orders, added up" { total(year()) }
```

- `speed` is followed by words in quotes that say what is timed, and a block.
- The words are plain text. They name the speed in the output and in the file of last
  times, so they cannot hold a value in braces.
- The block is ordinary code. Its last line may give any value, or none.
- A speed stands at the top level of the program's file or of its
  [tests file](tests-files.md). It names no rule and cannot be skipped.

```console
$ lidra check sums.lid
sums.lid:13:7: what is timed is said in plain words, without { }
  speed "adding up to {most}" { sum_to(most) }
        ^
  goal Sums: Add numbers.
```

Everything in the block is timed. The two speeds above time the making of the year as well
as the adding. To time the adding alone, make the data outside the block, in a `const` of
the tests file, which is worked out before any speed runs:

```lidra
tests for Totals

const whole_year = year()

speed "adding up, with the year made beforehand" { total(whole_year) }

test total(whole_year) == 14026950
```

```console
$ lidra speed totals.lid
a year of orders, added up                25.5 µs ± 0.3 µs  (last time 26.2 µs ± 0.4 µs)
a year of orders, by day                  85.9 µs ± 0.9 µs  (last time 83.8 µs ± 1.0 µs)
adding up, with the year made beforehand  12.1 µs ± 0.1 µs
```

A speed can make [stand-ins](stand-ins.md) as a test can, so code that reads files or asks
a service is timed with nothing real behind it:

```lidra
fn count(files: Files) -> Int fails NoSuchFile, FileError {
  (try files.read_text("notes.txt")).lines().count
}

speed "counting three lines" { count(Files.mock(["notes.txt": "a\nb\nc"])) }
```

```console
$ lidra speed notes.lid
counting three lines  288 ns ± 1 ns
```

## How lidra speed measures

1. It checks the program. It does not run the tests.
2. It builds the speeds as a finished program is built, with the optimizer on. Tests
   themselves run in a build that is quicker to make and less optimized, so the time a test
   takes says little about the program.
3. It runs each speed again and again until its middle time settles, or ten seconds have
   passed.
4. It prints the middle time and its spread, beside those of the last run, and keeps the
   new ones in the program's `.lidra` folder.

The last times are kept per machine, in a folder that is not for version control. They
compare this machine with itself. A time from another machine means little.

## What other commands do with a speed

| Command | Does with a `speed` |
| --- | --- |
| `lidra check`, `lidra test`, `lidra run`, `lidra build` | Checks that it compiles, and never runs it |
| `lidra speed` | Runs it |

A file with no speed gets a hint:

```console
$ lidra speed hello.lid
hello.lid has no speed to run.
  try: speed "what is timed" { ... }, in the file or its tests file
```

A speed whose block gives back an error cannot be timed, and `lidra speed` ends with exit
status 1:

```console
$ lidra speed sums.lid
sums.lid:13:1: this cannot be timed
  speed "dividing by nothing" { sum_to(most).quotient(sum_to(0)) }
  ^
   gave back DivideByZero: Can't divide by 0.
  goal Sums: Add numbers.
```

:::why
A speed is shown and never judged. A test that fails when code takes longer than a limit
passes on a fast machine and fails on a busy build server, for the same code. That teaches
people to ignore it or to raise the limit until it means nothing. A number beside the last
number on the same machine is what a person or an agent needs to decide whether a change
made things slower.
:::

## A test that runs too long

Time has one hard edge in testing. A test that is still running after ten seconds of real
time fails as stuck:

```lidra
goal Wait "Count up to a number, however long it takes."

module Wait for Wait

fn count_to(most: Int) -> Int {
  var n = 0
  while n < most { n += 1 }
  n
}
test count_to(60000000000) == 60000000000

fn main(terminal: Terminal) { terminal.print("{count_to(10)}") }
```

```console
$ lidra check wait.lid
wait.lid:10:1: this test is stuck: it was still running after 10 seconds
  test count_to(60000000000) == 60000000000
  ^
  if it only needs longer: lidra test wait.lid --limit 60.seconds
  goal Wait: Count up to a number, however long it takes.
```

`--limit` gives tests another limit. It takes a number of seconds, written as `60` or as
`60.seconds`:

```console
$ lidra test wait.lid --limit 2.seconds
wait.lid:10:1: this test is stuck: it was still running after 2 seconds
  test count_to(60000000000) == 60000000000
  ^
  if it only needs longer: lidra test wait.lid --limit 12.seconds
  goal Wait: Count up to a number, however long it takes.
```

The limit is on real time. Waiting on a [mock clock](stand-ins.md#clock) takes none: a test
that waits eight hours with `clock.wait` finishes at once. So a test that hits the limit is
nearly always computing too much or looping for ever, and the fix is in the code or in the
size of the test's data, not in `--limit`.

Two other limits follow from this one. A test with tasks starts no new order of them after
ten seconds (see [Race tests](race-tests.md#every-test-tries-orders)), and with `--wasm`
each test has six times the limit, since WebAssembly runs more slowly.

## See also

- [Testing overview](overview.md)
- [lidra speed and lidra record](../tool/speed-record.md)
- [lidra test](../tool/test.md), for `--limit`
- [Tests files and long tests](tests-files.md)
- [How code becomes a program](../platforms/compilation.md)
