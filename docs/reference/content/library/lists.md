---
title: List
summary: The List type: making, looking up and changing lists, ranges, and every List function with its exact signature, errors and examples.
---

A `List<T>` holds any number of values of one type, in order. Positions start at 0. A list is a value like any other in Lidra: giving it to a function or to another name never links the two, and no function changes the list it is called on. Each gives a new list, which costs no copy when nothing else holds the old one.

`List` is a basic name: a program cannot declare a type called `List`, and nothing on this page needs an import.

A line that starts with `test` on this page states a fact that `lidra test` proved. [Standard library overview](index.md#how-to-read-these-pages) explains the two forms of example.

## Summary

| To | Use |
| --- | --- |
| Make a list | [`[1, 2, 3]`](#making-a-list), `[]` with a type |
| Look at one item | [`list[0]`](#looking-up-an-item), [`first`](#first), [`last`](#last), [`find`](#find), [`place_of`](#place_of) |
| Ask about a list | [`count`](#count), [`is_empty`](#is_empty), [`contains`](#contains), [`any`](#any), [`all`](#all) |
| Add and take away | [`add`](#add), [`insert`](#insert), [`remove`](#remove), [`replace`](#replace), [`joined`](#joined), [`list[0] = x`](#changing-a-list) |
| Cut | [`take`](#take), [`drop`](#drop), [`pieces`](#pieces) |
| Change every item, keep some | [`map`](#map), [`filter`](#filter) |
| Reorder | [`reversed`](#reversed), [`sorted`](#sorted), [`sorted_by`](#sorted_by), [`sorted_by_each`](#sorted_by_each), [`arranged`](#arranged) |
| Group and combine | [`grouped_by`](#grouped_by), [`without_repeats`](#without_repeats), [`paired`](#paired), [`flat`](#flat) |
| Boil down to one value | [`sum`](#sum), [`largest`](#largest), [`smallest`](#smallest), [`join`](#join) |
| Go through each item | [`for`](#going-through-a-list), [ranges](#ranges) |
| Do the work at once | [`map_together`](#map_together), [`each_together`](#each_together), [`change_each_together`](#change_each_together) |
| Related names | [`Pair`](#pair), [`NoSuchItem`](#nosuchitem) |

## Making a list

```lidra
export type List<T> native
```

A list is written as its items between square brackets, separated by commas. All items have one type, and the list's type follows from them: `[1, 2, 3]` is a `List<Int>`, and `[[1, 2], [3]]` is a `List<List<Int>>`. A long list may put each item on its own line, with a comma after the last.

An empty list is written `[]`. It does not say what it holds, so its place must: a type on the name, a parameter's type, or a field's type (`EXPR-005`).

```console
$ lidra check wrong_empty.lid
wrong_empty.lid:6:15: nothing here says what this list holds. Give the name a type, such as const names: List<Text> = []
    var names = []
                ^
  goal WrongEmpty: Show a mistake that the checker refuses.
```

A list cannot mix types. Where items differ in kind, declare a choice type whose cases are the kinds, and make a list of that.

```console
$ lidra check wrong_mixed.lid
wrong_mixed.lid:6:22: this list holds an Int, but this gives a Text
    const things = [1, "two"]
                       ^
  goal WrongMixed: Show a mistake that the checker refuses.
```

A list of a small number type, such as `List<UInt8>`, keeps each item at exactly that type's size with no gaps (`TYPE-013`).

## Looking up an item

`list[n]` gives an `Option<T>`: `Some(item)` for a position from 0 up to one less than the count, and `None` for any other, a negative one included (`DATA-023`). There is no way to read past the end of a list, and so no error for it. [`else`](bool-and-option.md#else) says what to use when there is nothing.

```lidra
test [3, 1, 2][0] == Some(3)
test [3, 1, 2][2] == Some(2)
test [3, 1, 2][3] == None
test [3, 1, 2][-1] == None
test [[1, 2], [3]][1] == Some([3])
```

## Changing a list

Nothing in a list ever changes. A `var` is given a new list:

```lidra
goal Basket "Show that a list is a value, changed by giving its name a new one."

module Basket for Basket

fn main(terminal: Terminal) {
  var basket = ["tea", "milk"]
  const before = basket
  basket = basket.add("jam")
  basket[0] = "green tea"
  const basket_now = basket.join(", ")
  const basket_before = before.join(", ")
  terminal.print("basket: {basket.count} items: {basket_now}")
  terminal.print("before: {before.count} items: {basket_before}")
  const fourth = basket[3] else "nothing"
  terminal.print("At position 3: {fourth}")
}
```

```console
$ lidra run basket.lid
basket: 3 items: green tea, milk, jam
before: 2 items: tea, milk
At position 3: nothing
```

`before` kept the list it was given. The two names were never linked.

`basket[0] = "green tea"` is short for giving `basket` a whole new list with one position different. It works on a `var` and on an app's state, and through several steps at once: `grid[1][0] = 5` (`DATA-020`). On a `const` it is refused: `basket is a const, so it never changes`.

Writing to a position that the list does not have is a bug, which ends the program (`DATA-022`):

```console
$ lidra run table.lid
table.lid:8:3: scores[place] has nothing to change, because the list has 3 items
  goal Table: Show the bug of writing to a list position that does not exist.
```

Where the position comes from input and may be wrong, use [`replace`](#replace), which fails with `NoSuchItem` instead, an error the code can handle.

Because every function gives a new list, calling one without keeping its result does nothing, and the checker refuses it:

```console
$ lidra check wrong_lost.lid
wrong_lost.lid:7:3: basket.add("milk") gives a new List<Text>, and nothing keeps it
    basket.add("milk")
    ^
  goal WrongLost: Show a mistake that the checker refuses.
```

:::why
In languages where some functions change a list and others give a new one, forgetting which is a silent mistake. One rule for all data, with an error when a result is lost, removes it. [Memory](../guide/memory.md) explains why this does not copy the list each time.
:::

## Going through a list

`for` takes one name for each item, or two names for the position and the item.

```lidra
goal Counting "Show the ways to go through a list and a range."

module Counting for Counting

fn main(terminal: Terminal) {
  const names = ["Ann", "Bo", "Mira"]
  for name in names { terminal.print(name) }
  for place, name in names { terminal.print("{place}: {name}") }
  var sum = 0
  for n in 1 to 4 { sum += n }
  terminal.print("1 to 4 adds up to {sum}")
  var squares: List<Int> = []
  for n in 0 until 4 { squares = squares.add(n * n) }
  const shown = squares.map(fn(n) { "{n}" }).join(" ")
  terminal.print("0 until 4, squared: {shown}")
  for place in 0 until names.count {
    if names[place] is Some(name) {
      terminal.print("{place + 1} of {names.count}: {name}")
    }
  }
}
```

```console
$ lidra run counting.lid
Ann
Bo
Mira
0: Ann
1: Bo
2: Mira
1 to 4 adds up to 10
0 until 4, squared: 0 1 4 9
1 of 3: Ann
2 of 3: Bo
3 of 3: Mira
```

Lidra has no `fold` or `reduce`. A `for` that changes a `var` says the same thing in words every reader knows, as `sum` and `squares` above show. [Repeating: for and while](../guide/repeating.md) covers `for` in full.

## Ranges

A range holds whole numbers in order. It is written with one of two operators (`EXPR-006`):

| Written | Holds |
| --- | --- |
| `a to b` | Every whole number from `a` up to and including `b` |
| `a until b` | Every whole number from `a` up to but not including `b` |

Both ends are `Int` values. A range whose start is above its end holds nothing: a `for` over it runs no turns. Ranges only count up.

```lidra
fn listed(from: Int, last: Int) -> List<Int> {
  var all: List<Int> = []
  for n in from to last { all = all.add(n) }
  all
}
test listed(from: 1, last: 3) == [1, 2, 3]
test listed(from: 3, last: 3) == [3]
test listed(from: 5, last: 1).is_empty()
test listed(from: -1, last: 1) == [-1, 0, 1]

fn before(from: Int, end: Int) -> List<Int> {
  var all: List<Int> = []
  for n in from until end { all = all.add(n) }
  all
}
test before(from: 0, end: 3) == [0, 1, 2]
test before(from: 3, end: 3).is_empty()
```

A range is for two things: a `for` goes through it, and a few library functions take one, such as `random.whole(1 to 6)`. It is not a list and has no functions. `0 until list.count` is the range of a list's positions.

A range can be kept in a `const` inside a function. It is not data, so it cannot be an app's state or a record's field, and a program cannot name its type: there is no `Range` to write in a parameter. To hold a span, hold its two ends.

Asking a range for a list function is refused, with the way to do it:

```console
$ lidra check wrong_range.lid
wrong_range.lid:6:19: a range cannot map
    const numbers = (1 to 5).map(fn(n) { n * 2 })
                    ^
  try: a for over the range, which adds to a var
  goal WrongRange: Show a mistake that the checker refuses.
```

Two range operators do not follow one another: `1 to 2 to 3` is refused with `a range has one start and one end`. A range between anything but whole numbers is refused with `a range goes between whole numbers, but this gives a Decimal`.

## Functions that take a function

`map`, `filter`, `find`, `any`, `all`, `grouped_by` and `sorted_by` take a function. Write it in place as a function value, `fn(n) { n * 2 }`, whose parameter type the checker works out from the list, or give the name of a declared function.

Their signatures name the errors of the given function with `E`: `fn List<T>.map<R, E>(do: fn(T) -> R fails E) -> List<R> fails E`. `E` stands for whatever errors that function lists, perhaps none. So `numbers.map(double)` needs no `try`, and mapping with a function that can fail can fail with exactly its errors (`DATA-041`). A `try` inside a function value counts toward that value's errors, and the call around it then needs its own `try` or `match`:

```lidra
goal Parsed "Pass on the error of a function given to map."

module Parsed for Parsed

fn numbers(typed: List<Text>) -> List<Int> fails NotANumber {
  try typed.map(fn(text) { try Int(text) })
}
test numbers(["1", "2"]) == [1, 2]
test numbers(["1", "x", "y"]) fails NotANumber("x")

fn main(terminal: Terminal) {
  for typed in [["4", "5"], ["4", "five"]] {
    const line = match numbers(typed) {
      all => "{all.sum()}"
      NotANumber as problem => problem.message
    }
    terminal.print(line)
  }
}
```

```console
$ lidra run parsed.lid
9
"five" is not a number.
```

These functions go through the list in order and stop at the first error.

A larger example, using several of them together:

```lidra
goal Sales "Report the sales of a day by product."

module Sales for Sales

type Sale {
  product: Text
  cups: Int
  price: Decimal
}

fn total(sales: List<Sale>) -> Decimal {
  sales.map(fn(sale) { sale.cups * sale.price }).sum()
}
test total([Sale(product: "tea", cups: 2, price: 2.5)]) == 5

fn main(terminal: Terminal) {
  const sales = [
    Sale(product: "tea", cups: 2, price: 2.5),
    Sale(product: "coffee", cups: 1, price: 3),
    Sale(product: "tea", cups: 3, price: 2.5),
    Sale(product: "cocoa", cups: 1, price: 3.2),
  ]
  const large = sales.filter(fn(sale) { sale.cups > 1 })
  terminal.print("{sales.count} sales, {large.count} of more than one cup.")
  terminal.print("Total: {total(sales).to_text(places: 2)}")
  for product, its in sales.grouped_by(fn(sale) { sale.product }) {
    const cups = its.map(fn(sale) { sale.cups }).sum()
    terminal.print("{product}: {cups} cups, {total(its).to_text(places: 2)}")
  }
  const names = sales.map(fn(sale) { sale.product })
    .without_repeats()
    .sorted()
    .join(", ")
  terminal.print("Sold: {names}")
  if sales.find(fn(sale) { sale.price > 3 }) is Some(dear) {
    terminal.print("First above 3.00: {dear.product}")
  }
}
```

```console
$ lidra run sales.lid
4 sales, 2 of more than one cup.
Total: 18.70
tea: 5 cups, 12.50
coffee: 1 cups, 3.00
cocoa: 1 cups, 3.20
Sold: cocoa, coffee, tea
First above 3.00: cocoa
```

## Functions

### count

```lidra
fn List<T>.count -> Int
```

Gives the number of items. It is read, without parentheses: `names.count`.

```lidra
test [3, 1, 2].count == 3
test {
  const none: List<Int> = []
  none.count == 0
}
```

### is_empty

```lidra
fn List<T>.is_empty() -> Bool
```

Gives `true` when the list has no items.

```lidra
test not [3, 1, 2].is_empty()
test {
  const none: List<Text> = []
  none.is_empty()
}
```

### first

```lidra
fn List<T>.first() -> Option<T>
```

Gives the item at position 0, or `None` for an empty list.

```lidra
test [3, 1, 2].first() == Some(3)
```

### last

```lidra
fn List<T>.last() -> Option<T>
```

Gives the item at the last position, or `None` for an empty list.

```lidra
test [3, 1, 2].last() == Some(2)
test {
  const none: List<Int> = []
  none.first() == None and none.last() == None
}
```

### add

```lidra
fn List<T>.add(item: T) -> List<T>
```

Gives the list with one more item at its end.

To add at another position use [`insert`](#insert), and to add every item of another list use [`joined`](#joined). On a list of lists, `add` adds the given list as one item.

```lidra
test [1, 2].add(3) == [1, 2, 3]
test [[1]].add([2, 3]) == [[1], [2, 3]]
```

### take

```lidra
fn List<T>.take(most: Int) -> List<T>
```

Gives the first `most` items, or the whole list when it has fewer.

A `most` of 0 or below gives an empty list. `take` never fails.

```lidra
test [3, 1, 2].take(2) == [3, 1]
test [3, 1, 2].take(9) == [3, 1, 2]
test [3, 1, 2].take(0).is_empty()
test [3, 1, 2].take(-1).is_empty()
```

### drop

```lidra
fn List<T>.drop(few: Int) -> List<T>
```

Gives the list without its first `few` items, or an empty list when it has no more than that.

A `few` of 0 or below gives the whole list. `drop` and `take` together cut any stretch out of a list, which other languages call a slice.

```lidra
test [3, 1, 2].drop(1) == [1, 2]
test [3, 1, 2].drop(9).is_empty()
test [3, 1, 2].drop(-1) == [3, 1, 2]
test [5, 6, 7, 8, 9].drop(1).take(3) == [6, 7, 8]
```

### reversed

```lidra
fn List<T>.reversed() -> List<T>
```

Gives the items in the opposite order.

```lidra
test [3, 1, 2].reversed() == [2, 1, 3]
```

### joined

```lidra
fn List<T>.joined(other: List<T>) -> List<T>
```

Gives a list of this list's items followed by the other's.

```lidra
test [1, 2].joined([3, 4]) == [1, 2, 3, 4]
test [1, 2].joined([]) == [1, 2]
```

### insert

```lidra
fn List<T>.insert(at: Int, item: T) -> List<T> fails NoSuchItem
```

Gives the list with the item put in at position `at`. The items from there on move one position up.

`at` may be any position of the list, or the count, which adds at the end.

Fails: `NoSuchItem(at)` when `at` is below 0 or above the count (`VAL-030`).

```lidra
test [1, 3].insert(at: 1, item: 2) == [1, 2, 3]
test [1, 2].insert(at: 0, item: 0) == [0, 1, 2]
test [1, 2].insert(at: 2, item: 3) == [1, 2, 3]
test [1, 2].insert(at: 3, item: 9) fails NoSuchItem(3)
test [1, 2].insert(at: -1, item: 9) fails NoSuchItem(-1)
```

### remove

```lidra
fn List<T>.remove(at: Int) -> List<T> fails NoSuchItem
```

Gives the list without the item at position `at`.

To take out items by what they are, use [`filter`](#filter): `names.filter(fn(name) { name != "Bo" })`.

Fails: `NoSuchItem(at)` when the list has no such position.

```lidra
test [3, 1, 2].remove(0) == [1, 2]
test [3, 1, 2].remove(3) fails NoSuchItem(3)
```

### replace

```lidra
fn List<T>.replace(at: Int, by: T) -> List<T> fails NoSuchItem
```

Gives the list with the item at position `at` changed to `by`.

This is the form of `list[at] = by` that fails where the other is a bug. Use it when the position comes from input.

Fails: `NoSuchItem(at)` when the list has no such position.

```lidra
test [3, 1, 2].replace(at: 1, by: 7) == [3, 7, 2]
test [3, 1, 2].replace(at: 3, by: 7) fails NoSuchItem(3)
```

### find

```lidra
fn List<T>.find<E>(accept: fn(T) -> Bool fails E) -> Option<T> fails E
```

Gives the first item that the function accepts, or `None` when it accepts none.

It stops at the first item accepted and does not call the function for the rest.

Fails: whatever the given function fails with.

```lidra
test [3, 1, 2].find(fn(n) { n < 3 }) == Some(1)
test [3, 1, 2].find(fn(n) { n > 5 }) == None
```

### place_of

```lidra
fn List<T>.place_of(item: T) -> Option<Int>
```

Gives the position of the first item equal to `item`, or `None` when there is none (`VAL-031`).

```lidra
test [3, 1, 2, 1].place_of(1) == Some(1)
test [3, 1, 2].place_of(5) == None
```

### contains

```lidra
fn List<T>.contains(item: T) -> Bool
```

Gives `true` when an item of the list is equal to `item`.

It looks at each item in turn. For many lookups in a large collection, a [`Set`](maps-and-sets.md#set) answers without going through every item.

```lidra
test [3, 1, 2].contains(2)
test not [3, 1, 2].contains(5)
test [[1], [2]].contains([2])
```

### any

```lidra
fn List<T>.any<E>(accept: fn(T) -> Bool fails E) -> Bool fails E
```

Gives `true` when the function accepts at least one item.

It stops at the first item accepted. For an empty list it gives `false` (`VAL-032`).

Fails: whatever the given function fails with.

```lidra
test [3, 1, 2].any(fn(n) { n > 2 })
test not [3, 1, 2].any(fn(n) { n > 5 })
test {
  const none: List<Int> = []
  not none.any(fn(n) { n > 0 })
}
```

### all

```lidra
fn List<T>.all<E>(accept: fn(T) -> Bool fails E) -> Bool fails E
```

Gives `true` when the function accepts every item.

It stops at the first item refused. For an empty list it gives `true`.

Fails: whatever the given function fails with.

```lidra
test [3, 1, 2].all(fn(n) { n > 0 })
test not [3, 1, 2].all(fn(n) { n > 1 })
test {
  const none: List<Int> = []
  none.all(fn(n) { n > 0 })
}
```

### sum

```lidra
fn List<Int>.sum() -> Int
fn List<Decimal>.sum() -> Decimal
fn List<Float>.sum() -> Float
fn List<Float32>.sum() -> Float32
fn List<UInt64>.sum() -> UInt64
fn List<Int8>.sum() -> Int
fn List<Int16>.sum() -> Int
fn List<Int32>.sum() -> Int
fn List<UInt8>.sum() -> Int
fn List<UInt16>.sum() -> Int
fn List<UInt32>.sum() -> Int
fn List<Duration>.sum() -> Duration
```

Gives the total of a list of numbers or of lengths of time. An empty list gives 0 (`VAL-033`).

The sum of a list of a small whole-number type is an `Int`, as their arithmetic is. A total too big for its type is a bug, as with `+`: see [When a number does not fit](numbers.md#when-a-number-does-not-fit). A list of anything else has no `sum`: add a field of each item with `map` first, as in `sales.map(fn(sale) { sale.cups }).sum()`.

```lidra
test [3, 1, 2].sum() == 6
test [1.5, 2.25].sum() == 3.75
test [90.seconds, 1.minutes].sum() == 150.seconds
test {
  const none: List<Int> = []
  none.sum() == 0
}
test {
  const pixels: List<UInt8> = [200, 200]
  pixels.sum() == 400
}
test [Float(0.5), Float(0.25)].sum().near(other: 0.75, within: 0.001)
```

### largest

```lidra
fn List<T>.largest<T: Ordered>() -> Option<T>
fn List<Float>.largest() -> Option<Float>
```

Gives the largest item, or `None` for an empty list.

The items must have an order: numbers, texts, times, or named types made from them. When several items are equally large, the result is the first of them. For the largest by a key, sort: `orders.sorted_by(fn(order) { order.total }, largest_first: true).first()`.

```lidra
test [3, 1, 2].largest() == Some(3)
test ["pear", "apple"].largest() == Some("pear")
test {
  const none: List<Int> = []
  none.largest() == None
}
```

### smallest

```lidra
fn List<T>.smallest<T: Ordered>() -> Option<T>
fn List<Float>.smallest() -> Option<Float>
```

Gives the smallest item, or `None` for an empty list.

```lidra
test [3, 1, 2].smallest() == Some(1)
test ["pear", "apple"].smallest() == Some("apple")
```

### grouped_by

```lidra
fn List<T>.grouped_by<K: Equal, E>(key: fn(T) -> K fails E) -> Map<K, List<T>> fails E
```

Gives a map from each key to the items that have it.

The function gives the key of an item. The keys are in the order in which each first came, and so are the items under a key (`VAL-034`). The key can be any type that `==` works on.

Fails: whatever the given function fails with.

```lidra
test ["apple", "avocado", "banana", "cherry", "blueberry"].grouped_by(fn(name) {
  name.characters.first() else ""
}) == ["a": ["apple", "avocado"], "b": ["banana", "blueberry"], "c": ["cherry"]]
test [1, 2, 3, 4, 5].grouped_by(fn(n) { n.remainder(2) == 0 }) == [
  false: [1, 3, 5],
  true: [2, 4],
]
```

### without_repeats

```lidra
fn List<T>.without_repeats<T: Equal>() -> List<T>
```

Gives the list with only the first of each equal item, in the order they came (`VAL-035`).

```lidra
test [1, 2, 2, 3, 1].without_repeats() == [1, 2, 3]
test ["b", "a", "b"].without_repeats() == ["b", "a"]
```

### pieces

```lidra
fn List<T>.pieces(of: Int) -> List<List<T>>
```

Gives the list cut into lists of `of` items each. The last one is shorter when the count does not divide evenly.

An empty list gives no pieces. A size below 1 is a bug, reported from inside the library:

```console
$ lidra run groups.lid
core.lid:1718:15: Pieces hold at least 1 item.
  goal Lidra: What every program can use without importing it.
```

```lidra
test [1, 2, 3, 4, 5].pieces(2) == [[1, 2], [3, 4], [5]]
test [1, 2].pieces(5) == [[1, 2]]
test {
  const none: List<Int> = []
  none.pieces(2).is_empty()
}
```

### paired

```lidra
fn List<T>.paired<B>(with: List<B>) -> List<Pair<T, B>>
```

Gives a list of [`Pair`](#pair) records, each holding the items of the two lists at one position: this list's as `left`, the other's as `right`.

The two lists must have the same count. A different count is a bug: `Lists that are paired have as many items as each other.` (`VAL-036`). Where the counts may differ, cut the longer one first with [`take`](#take).

```lidra
test [1, 2].paired(["a", "b"]) == [
  Pair(left: 1, right: "a"),
  Pair(left: 2, right: "b"),
]
test [1, 2].paired(["a", "b"]).map(fn(pair) { "{pair.left}{pair.right}" }) == [
  "1a",
  "2b",
]
```

### flat

```lidra
fn List<List<T>>.flat() -> List<T>
```

Gives one list of the items of every inner list, in order.

Only a list of lists has `flat`. It removes one level.

```lidra
test [[1, 2], [], [3]].flat() == [1, 2, 3]
test [[[1]], [[2]]].flat() == [[1], [2]]
```

### map

```lidra
fn List<T>.map<R, E>(do: fn(T) -> R fails E) -> List<R> fails E
```

Gives a list of what the function gives for each item, in the same order.

The result may hold another type than the list did. The function is called for each item in order.

Fails: whatever the given function fails with, at the first item that fails.

```lidra
test [1, 2, 3].map(fn(n) { n * 2 }) == [2, 4, 6]
test [1, 2, 3].map(fn(n) { "{n}" }) == ["1", "2", "3"]
test [4, 9].map(root) == [2, 3]
test [4, -9, -1].map(root) fails Negative(-9)
```

`root` in these tests is declared as:

```lidra
error Negative(n: Int) "{n} is below zero."

fn root(n: Int) -> Decimal fails Negative {
  if n < 0 { fail Negative(n) }
  n.sqrt()
}
```

### filter

```lidra
fn List<T>.filter<E>(keep: fn(T) -> Bool fails E) -> List<T> fails E
```

Gives the items for which the function gives `true`, in the same order.

Fails: whatever the given function fails with.

```lidra
test [1, 2, 3, 4].filter(fn(n) { n.remainder(2) == 0 }) == [2, 4]
test [1, 2, 3].filter(fn(n) { n > 5 }).is_empty()
```

### join

```lidra
fn List<Text>.join(between: Text) -> Text
```

Gives one text of all the texts of the list, with `between` between each two.

Only a list of texts has `join`. For a list of anything else, make texts with `map` first. An empty list gives an empty text. The way back is [`split`](text.md#split).

```lidra
test ["a", "b", "c"].join(", ") == "a, b, c"
test ["a"].join(", ") == "a"
test ["a", "b"].join("") == "ab"
test {
  const none: List<Text> = []
  none.join(", ") == ""
}
```

### sorted

```lidra
fn List<T>.sorted<T: Ordered>() -> List<T>
```

Gives the items from smallest to largest. [Sorting](sorting.md#sorted) has the details.

```lidra
test [3, 1, 2].sorted() == [1, 2, 3]
```

### sorted_by

```lidra
fn List<T>.sorted_by<K: Ordered, E>(key: fn(T) -> K fails E, largest_first: Bool = false, stable: Bool = true) -> List<T> fails E
```

Gives the items in the order of a key that the function gives for each. See [Sorting](sorting.md#sorted_by).

### sorted_by_each

```lidra
fn List<T>.sorted_by_each(by: List<Rank<T>>, stable: Bool = true) -> List<T>
```

Gives the items sorted by several keys, each rising or falling. See [Sorting](sorting.md#sorted_by_each).

### arranged

```lidra
fn List<T>.arranged(order: List<Int>) -> List<T>
```

Gives a list that holds, for each position in `order`, the item of this list at that position.

A position may appear more than once or not at all, so the result can be longer or shorter than the list. A position that the list does not have is a bug: `An order holds only positions.` The sorting functions are built on `arranged`.

```lidra
test ["a", "b", "c"].arranged([2, 0, 0]) == ["c", "a", "a"]
```

### map_together

```lidra
fn List<T>.map_together<R, E>(do: fn(T) -> R fails E, limit: Int = 9223372036854775807) -> List<R> fails E
```

Gives what [`map`](#map) gives, and runs the function for the items at once, each as a task.

The results are in the order of the list, whichever task finished first (`TOG-007`). `limit` says how many tasks may run at one time, to be gentle with a service. Without it, Lidra picks a number that suits the machine (`TOG-008`).

Fails: whatever the given function fails with. When several tasks fail, the error is that of the first of them in the list. The tasks after it in the list are stopped (`TOG-010`, `TOG-012`).

```lidra
test [1, 2, 3].map_together(fn(n) { n * 2 }) == [2, 4, 6]
test [1, 2, 3].map_together(
  fn(n) { n * 2 },
  limit: 2,
) == [2, 4, 6]
test [4, -9, -1].map_together(root) fails Negative(-9)
```

It pays where each item takes time: reading files, asking a service, heavy computing.

```lidra
goal Pages "Count the words of several files at once."

module Pages for Pages

fn words(files: Files, name: Text) -> Int fails NoSuchFile, FileError {
  const text = try files.read_text(name)
  text.words().count
}

fn counts(files: Files, names: List<Text>) -> List<Int>
  fails NoSuchFile, FileError
{
  try names.map_together(
    fn(name) { try words(files, name) },
    limit: 4,
  )
}
test {
  const files = Files.mock(["a.txt": "one two", "b.txt": "three"])
  counts(files, names: ["a.txt", "b.txt"]) == [2, 1]
}
test counts(
  files: Files.mock(["b.txt": "x"]),
  names: ["a.txt", "b.txt", "c.txt"],
) fails NoSuchFile("a.txt")

fn main(terminal: Terminal, files: Files, settings: Settings) {
  const line = match counts(files, names: settings.words) {
    all => "{all.sum()} words in {all.count} files"
    NoSuchFile as problem => problem.message
    FileError as problem => problem.message
  }
  terminal.print(line)
}
```

```console
$ lidra run pages.lid a.txt b.txt
5 words in 2 files
$ lidra run pages.lid a.txt missing.txt b.txt
There is no file called missing.txt.
```

[Doing things at once](../guide/at-once.md) explains tasks, and what happens to the others when one fails.

### each_together

```lidra
fn List<T>.each_together<E>(do: fn(T) fails E, limit: Int = 9223372036854775807) fails E
```

Runs the function for the items at once, each as a task, and gives nothing back.

It ends when every task has ended. `limit` works as in [`map_together`](#map_together). The order in which the tasks do their work is not fixed, so the three greetings below come in a different order from run to run.

Fails: whatever the given function fails with, as `map_together` does.

```lidra
goal Loud "Do the same work for every item of a list at once."

module Loud for Loud

fn main(terminal: Terminal) {
  const names = ["Ann", "Bo", "Mira"]
  names.each_together(fn(name) { terminal.print("Hello, {name}.") })
  const lengths = names.map_together(fn(name) { name.characters.count })
  terminal.print("{lengths.sum()} letters")
  var cells = [1, 2, 3, 4]
  cells = cells.change_each_together(fn(cell) { cell * cell })
  const shown = cells.map(fn(cell) { "{cell}" }).join(" ")
  terminal.print(shown)
}
```

```console
$ lidra run loud.lid
Hello, Mira.
Hello, Bo.
Hello, Ann.
9 letters
1 4 9 16
```

### change_each_together

```lidra
fn List<T>.change_each_together<E>(work: fn(T) -> T fails E) -> List<T> fails E
```

Gives the list with every item changed by the function, the work shared between tasks.

Each task takes its own stretch of the list. When nothing else holds the list, as in `cells = cells.change_each_together(work)`, the items are changed in place and none is copied (`TOG-043`). Use it for lists too big to copy. The function gives back the same type that it takes.

Fails: whatever the given function fails with.

```lidra
test [1, 2, 3].change_each_together(fn(n) { n + 1 }) == [2, 3, 4]
```

## Pair

```lidra
export type Pair<A, B> {
  left: A
  right: B
}
```

A record of two values, which [`paired`](#paired) gives. It is made like any record, `Pair(left: 1, right: "a")`, and its fields are read as `pair.left` and `pair.right`.

Lidra has no tuples. Where a function gives two results, declare a record whose field names say what each is. `Pair` is for the case where "left" and "right" are all there is to say.

## NoSuchItem

```lidra
export error NoSuchItem(at: Int) "There is nothing at position {at}."
```

Given back by [`insert`](#insert), [`remove`](#remove) and [`replace`](#replace) for a position that the list does not have. Its `at` field holds the position asked for.

## Comparing lists

Two lists of the same type are equal when they have the same count and equal items at each position. A list has no order, so `<` is refused, and a list of lists cannot be sorted with `sorted()`. A list is `Equal` when its items are, so a list can be a map's key or a set's item.

```lidra
test [1, 2] == [1, 2]
test [1, 2] != [2, 1]
test [1, 2] != [1, 2, 3]
```

## Names from other languages

When code calls a name that a list does not have and another language uses that name, the checker's message gives Lidra's name (`VAL-004`):

```console
$ lidra check wrong_push.lid
wrong_push.lid:7:12: a List<Text> cannot push
    basket = basket.push("milk")
             ^
  try: add
  goal WrongPush: Show a mistake that the checker refuses.
wrong_push.lid:8:27: a List<Text> has no length
    terminal.print("{basket.length}")
                            ^
  try: count
  goal WrongPush: Show a mistake that the checker refuses.
```

| Elsewhere | In Lidra |
| --- | --- |
| `push`, `append`, `push_back` | `add` |
| `concat`, `extend`, `chain` | `joined` |
| `length`, `len`, `size` | `count` |
| `includes`, `has` | `contains` |
| `isBlank`, `empty` | `is_empty` |
| `slice`, `subList` | `take` or `drop` |
| `skip`, `rest`, `tail` | `drop` |
| `head` | `first` |
| `pop` | `last`, then `remove` |
| `limit` | `take` |
| `reverse` | `reversed` |
| `indexOf`, `findIndex`, `position` | `place_of` |
| `some`, `exists`, `anyMatch` | `any` |
| `every`, `allMatch` | `all` |
| `reduce`, `fold`, `inject`, `forEach`, `each` | A `for` that changes a `var` |
| `sort`, `order` | `sorted` |
| `sortBy`, `orderBy`, `sortedWith` | `sorted_by` |
| `where`, `select`, `keepIf` | `filter` |
| `collect`, `transform`, `flatMap` | `map`, and `flat` after it |
| `groupBy` | `grouped_by` |
| `unique`, `distinct`, `dedup`, `uniq` | `without_repeats` |
| `chunk`, `chunked`, `windowed` | `pieces` |
| `zip` | `paired` |
| `flatten` | `flat` |
| `total` | `sum` |
| `max`, `maximum` | `largest` |
| `min`, `minimum` | `smallest` |
| `removeAt`, `delete`, `erase` | `remove` |
| `set`, `put`, `with` | `replace` |
| `get`, `at`, `elementAt` | Square brackets: `list[0]` |

## See also

- [Standard library overview](index.md)
- [Sorting](sorting.md)
- [Map and Set](maps-and-sets.md)
- [Bool, Option and comparison](bool-and-option.md), for what a lookup gives
- [Changing data](../guide/changing-data.md)
- [Doing things at once](../guide/at-once.md), for `map_together` and tasks
