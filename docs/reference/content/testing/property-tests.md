---
title: Tests with made-up values
summary: The for any test, which checks a property for a hundred values made from a type, a range or a list, shrinks a failure to the simplest case, and tries more with --tries.
---

An ordinary test checks one case that somebody thought of. A `for any` test states a
property that must hold for every value, and lets Lidra make the values up: 100 of them
each time, awkward ones included. This is called property-based testing elsewhere.

Use it when a rule is about all inputs: the shares always add up, a slug is always safe,
the result is always between its two numbers. Rules are often worded that way, which makes
`for any` the natural proof of a rule.

## A first example

```lidra
module Bill "Split a dinner bill so that nobody argues."
  rule adds_up "The shares add up to the bill, to the cent."
  rule fair "No two people pay more than one cent apart."

error NobodyPays "A bill needs at least one person."

fn split(cents: Int, people: Int) -> List<Int> fails NobodyPays
  keeps adds_up, fair
{
  if people < 1 { fail NobodyPays }
  const each = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 1 to people {
    shares = shares.add(if person <= extra { each + 1 } else { each })
  }
  shares
}

test adds_up: for any cents in 0 to 100000, people in 1 to 12 {
  split(cents, people).sum() == cents
}

test fair: for any cents in 0 to 100000, people in 1 to 12 {
  const shares = split(cents, people)
  const most = shares.largest() else 0
  const least = shares.smallest() else 0
  shares.count == people
  most - least <= 1
}

test for any people in [0, -1, -12] {
  match split(cents: 100, people) {
    NobodyPays => true
    _ => false
  }
}

fn run(terminal: system.Terminal) fails NobodyPays {
  for share in try split(cents: 1000, people: 3) { terminal.print("{share}") }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NobodyPays as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra check bill.lid
OK: 1 module, 2 functions, 3 tests (3 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

The block after the names is an ordinary [test block](short-tests.md#a-test-of-several-lines):
every line in it that gives a `Bool` must be true, for every set of values tried.

## When a value fails

Suppose `split` gave the whole remainder to the first person:

```lidra
shares = shares.add(if person == 1 { each + extra } else { each })
```

The example test `split(cents: 1000, people: 3) == [334, 333, 333]` still passes, since
1000 leaves a remainder of 1. The property does not:

```console
$ lidra check bill.lid
bill.lid:29:3: test failed
    most - least <= 1
    ^
  with cents = 2, people = 3
  most - least <= 1 gave false
  expected true
  rule fair: No two people pay more than one cent apart.
  module Bill: Split a dinner bill so that nobody argues.
```

The line `with cents = 2, people = 3` gives the values that fail. They are not the first
values that failed. When a value fails, Lidra looks for simpler ones that still fail, and
shows those: here the smallest bill that leaves a remainder of 2. A small failing case is
one you can reason about by reading the function.

## Where the values come from

Each name after `for any` is followed by a type, or by `in` and a range or a list. Several
names are separated by commas.

| Form | Values |
| --- | --- |
| `for any title: Text` | Made up from the type |
| `for any cents in 0 to 100000` | Whole numbers from the range, its ends included |
| `for any people in [0, -1, -12]` | The items of the list |
| `for any trouble: Trouble` | The cases of a choice type |
| `for any low: Int, high: Int` | A value for each name |

Leaving both out is a mistake that the checker explains:

```console
$ lidra check slug.lid
slug.lid:35:26: expected : and a type, or in and a range, but found {
  test safe: for any title { is_safe(slug(title)) }
                           ^
  module Slug: Turn a title into a short name that is safe in a web address.
```

### Values made from a type

For a type, Lidra always includes the values that break careless code:

| Type | Always among the values |
| --- | --- |
| `Text` | The empty text |
| `Int` and other whole numbers | 0, the largest number and the smallest |
| `List`, `Map`, `Set` | An empty one |
| `Bool`, a choice type with few cases | Every case, and every combination with the other names |
| A record | Values for each field, as above |
| A named type or a record with rules | Only values that keep its rules |

The last row matters: a value is never one that the type itself would refuse. In the
example below, `Title` has a rule that it is not empty, so no `Page` with an empty title is
tried.

```lidra
module Slug "Turn a title into a short name that is safe in a web address."
  rule safe "A slug holds only small letters, digits and dashes."
  rule short "A slug is never longer than its title."

type Title: Text "The name of a page."
  rule has_words "A title is not empty." { not value.trimmed().is_empty() }

type Page {
  title: Title
  tags: List<Text>
  views: Int
}

fn slug(title: Text) -> Text
  keeps safe, short
{
  var made = ""
  for letter in title.lowercase().characters {
    if letter.is_letter() or letter.is_digit() {
      made = "{made}{letter}"
    } else if not made.ends_with("-") {
      made = "{made}-"
    }
  }
  made
}
test slug("Hello, World") == "hello-world"

fn is_safe(text: Text) -> Bool {
  text.characters.all(fn(letter) {
    letter == "-" or letter.is_digit() or letter.is_letter()
  })
}

test safe: for any title: Text { is_safe(slug(title)) }

test short: for any title: Text {
  slug(title).characters.count <= title.characters.count
}

fn address(page: Page) -> Text {
  "/{slug(page.title.value)}?views={page.views}"
}

test for any page: Page {
  not page.title.value.trimmed().is_empty()
  address(page).starts_with("/")
}

fn main(terminal: system.Terminal) { terminal.print(slug("Hello, World")) }
```

```console
$ lidra check slug.lid
OK: 1 module, 4 functions, 4 tests (4 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

Awkward values find what examples miss. If `slug` gave `"untitled"` for a title with no
letters, the `short` rule breaks for the empty text, and a check that views are never
negative breaks at once:

```console
$ lidra check slug.lid
slug.lid:38:3: test failed
    slug(title).characters.count <= title.characters.count
    ^
  with title = ""
  slug(title).characters.count <= title.characters.count gave false
  expected true
  rule short: A slug is never longer than its title.
  module Slug: Turn a title into a short name that is safe in a web address.
slug.lid:48:3: test failed
    page.views >= 0
    ^
  with page = Page(title: "a", tags: [], views: -1)
  page.views >= 0 gave false
  expected true
  module Slug: Turn a title into a short name that is safe in a web address.
```

The failing `Page` is the simplest one there is: a title of one letter, since the rule
forbids an empty one, no tags, and the negative number nearest to zero.

Only data can be made up. An access such as `system.Files` cannot:

```console
$ lidra check slug.lid
slug.lid:35:20: for any makes only data, and a Files is not data
  test safe: for any files: Files, n in "abc" { files.exists("a") and n == 1 }
                     ^
  rule safe: A slug holds only small letters, digits and dashes.
  module Slug: Turn a title into a short name that is safe in a web address.
slug.lid:35:39: for any picks from a range or a list, but this gives a Text
  test safe: for any files: Files, n in "abc" { files.exists("a") and n == 1 }
                                        ^
  ...
```

### The largest number

The classic use is a function that looks right for every number anyone would write down:

```lidra
fn middle(low: Int, high: Int) -> Int
  keeps between
{
  (low + high).quotient(2)
}
test middle(low: 2, high: 6) == 4

test between: for any low: Int, high: Int {
  const mid = middle(low, high)
  if low <= high { mid >= low and mid <= high } else { true }
}
```

```console
$ lidra check halves.lid
halves.lid:13:1: this test stopped before it finished
  test between: for any low: Int, high: Int {
  ^
  with low = -1, high = -9223372036854775808
  halves.lid:9:3: (low + high) is too big for an Int
  rule between: The middle is never outside the two numbers.
  module Halves: Find the middle of two numbers.
```

The sum does not fit an `Int`, which is a bug that ends the program (see
[Evaluation, errors and bugs](../reference/evaluation.md)). The test found it with the
smallest `Int` and shrank the other number to -1. One honest fix is to say in the
function's first line that it can fail:

```lidra
fn middle(low: Int, high: Int) -> Int fails TooBig
  keeps between
{
  (try low.plus(high)).quotient(2)
}
test middle(low: 2, high: 6) == 4

test between: for any low: Int, high: Int {
  match middle(low, high) {
    mid => low > high or (mid >= low and mid <= high)
    TooBig => true
  }
}
```

### A few fixed values

A list after `in` turns `for any` into a table of cases:

```lidra
test for any people in [0, -1, -12] {
  match split(cents: 100, people) {
    NobodyPays => true
    _ => false
  }
}
```

A choice type does the same for its cases. The standard library's `Trouble` is the most
useful one: `test paid_once: for any trouble: Trouble { ... }` runs a test against a mock
service in every kind of trouble. See [Mocks](mocks.md#trouble).

With several names of this kind, every combination is tried:

```console
$ lidra check halves.lid
halves.lid:20:39: test failed
  test for any light: Light, on: Bool { light != Amber or on }
                                        ^
  with light = Amber, on = false
  light != Amber or on gave false
  expected true
  module Halves: Find the middle of two numbers.
```

## The same values every time

A `for any` test tries the same values each time it runs. So:

- It gives one answer, like every other Lidra test, and a pass can be remembered. An
  unchanged `for any` test is not run again (see
  [which tests a command runs](overview.md#which-tests-a-command-runs)).
- A failure does not come and go. It is there until the code or the test changes.

:::why
Random values that differ between runs make a test fail on one machine and pass on the
next, which teaches people and agents to run it again until it passes. Fixed values keep
the main promise of Lidra's tests, the same result every time. New values are a separate,
deliberate act: `--tries`.
:::

## Trying more values

`lidra test file.lid --tries 20000` tries that many values for each `for any`, and other
values each time it is run. Use it on a build server or before a release, where a longer
run is acceptable.

```console
$ lidra test halves.lid --tries 20000
OK: 1 module, 2 functions, 2 tests (1 run, 1 unchanged)
```

With `--tries`, each `for any` test runs even when nothing changed, since the values are
new. The other tests are remembered as usual.

A failure found this way prints the command that repeats it, with the seed the values came
from:

```console
$ lidra test bill.lid --tries 1000
bill.lid:29:3: test failed
    most - least <= 1
    ^
  with cents = 2, people = 3
  most - least <= 1 gave false
  expected true
  repeat it: lidra test bill.lid fair --tries 1 --seed 36388703000
  rule fair: No two people pay more than one cent apart.
  module Bill: Split a dinner bill so that nobody argues.
```

Run the `repeat it` line to see the same failure again while you fix it. When a failure
shows up only under `--tries`, add its values as an ordinary test, so that every later run
checks them:

```lidra
test fair: split(cents: 2, people: 3) == [1, 1, 0]
```

## Writing a good property

- **Say what must hold, not how it is computed.** `split(cents, people).sum() == cents`
  restates the rule. A test that repeats the function's own arithmetic proves only that the
  code equals itself.
- **Narrow the values with a range or a type, not with `if`.** `for any people in 1 to 12`
  tries 100 useful values. `for any people: Int` with `if people >= 1 and people <= 12`
  wastes nearly all of them. Better still, give the parameter a named type with a rule, and
  every value made keeps it.
- **Match the errors you expect.** A test fails on an error it did not match. Where the
  function may fail for some values, as `middle` does, match on the result.
- **Keep one example test beside it.** `test slug("Hello, World") == "hello-world"` shows a
  reader what the function does. The property shows that it always does.
- **Compare lists that tasks fill as sorted lists.** A `for any` test whose block starts
  tasks also tries other orders of them: see [Race tests](race-tests.md).

## See also

- Next: [Coverage and broken lines](coverage.md)
- [Tests beside the code](short-tests.md)
- [Mocks](mocks.md#trouble), for `for any trouble: Trouble`
- [Race tests](race-tests.md), where each value gets an order of its own
- [Test declarations](../reference/tests.md)
- [lidra test](../tool/test.md), for `--tries`
