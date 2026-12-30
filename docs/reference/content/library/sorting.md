---
title: Sorting
summary: Putting a list in order with sorted, sorted_by and sorted_by_each: keys, direction, several fields at once, and what happens to equal items.
---

Three functions put a list in order. `sorted` orders items that have an order of their own. `sorted_by` orders any items by a key that a function gives for each. `sorted_by_each` orders by several keys, each rising or falling. All three give a new list and leave the one they were called on as it was.

Sorting in Lidra is always by key. There is no function that takes a comparison of two items, and a program cannot give its own type a `<`. The result of a sort is the same on every run and every system.

A line that starts with `test` on this page states a fact that `lidra test` proved. [Standard library overview](index.md#how-to-read-these-pages) explains the two forms of example.

## Summary

| Name | Kind | Use it to |
| --- | --- | --- |
| [`sorted`](#sorted) | Function of `List` | Order numbers, texts, dates and other ordered items, smallest first |
| [`sorted_by`](#sorted_by) | Function of `List` | Order any items by one key, either way |
| [`sorted_by_each`](#sorted_by_each) | Function of `List` | Order by several keys |
| [`rising`](#rising), [`falling`](#falling) | Functions | Say which way one key of `sorted_by_each` goes |
| [`Rank`](#rank) | Type | What `rising` and `falling` give: one key with its direction |
| [`reversed`](lists.md#reversed) | Function of `List` | Turn a list around |
| [`largest`](lists.md#largest), [`smallest`](lists.md#smallest) | Functions of `List` | Find one end without sorting |

```lidra
goal Orders "List orders by customer, and each customer's largest order first."

module Orders for Orders

type Order {
  customer: Text
  total: Decimal
  placed: Date
}

fn line(order: Order) -> Text {
  const customer = order.customer.padded_end(to: 5, with: " ")
  const total = order.total.to_text(places: 2).padded(to: 6, with: " ")
  "{customer} {total}  {order.placed.to_text()}"
}

fn main(terminal: Terminal) {
  const orders = [
    Order(
      customer: "Mira",
      total: 30,
      placed: Date(year: 2027, month: 3, day: 1),
    ),
    Order(
      customer: "Ann",
      total: 12.5,
      placed: Date(year: 2027, month: 1, day: 9),
    ),
    Order(
      customer: "Mira",
      total: 45,
      placed: Date(year: 2027, month: 2, day: 2),
    ),
    Order(
      customer: "Ann",
      total: 80,
      placed: Date(year: 2027, month: 1, day: 5),
    ),
    Order(
      customer: "Bo",
      total: 12.5,
      placed: Date(year: 2027, month: 4, day: 4),
    ),
  ]
  terminal.print("By customer, largest first:")
  const by_customer = orders.sorted_by_each([
    rising(fn(order) { order.customer }),
    falling(fn(order) { order.total }),
  ])
  for order in by_customer { terminal.print(line(order)) }
  terminal.print("By date:")
  for order in orders.sorted_by(fn(order) { order.placed }) {
    terminal.print(line(order))
  }
  terminal.print("The two largest:")
  for order in orders.sorted_by(
    fn(order) { order.total },
    largest_first: true,
  )
    .take(2) { terminal.print(line(order)) }
}
```

```console
$ lidra run orders.lid
By customer, largest first:
Ann    80.00  2027-01-05
Ann    12.50  2027-01-09
Bo     12.50  2027-04-04
Mira   45.00  2027-02-02
Mira   30.00  2027-03-01
By date:
Ann    80.00  2027-01-05
Ann    12.50  2027-01-09
Mira   45.00  2027-02-02
Mira   30.00  2027-03-01
Bo     12.50  2027-04-04
The two largest:
Ann    80.00  2027-01-05
Mira   45.00  2027-02-02
```

## What can be sorted

A key, or an item given to `sorted`, must be of a type that Lidra calls `Ordered`: one whose every two values `<` puts in order.

| Type | Order |
| --- | --- |
| `Int` and the other whole-number types, `Decimal` | By value |
| `Text` | By Unicode code points: capitals before small letters, digits as characters |
| `Date`, `TimeOfDay`, `LocalTime`, `Time`, `Duration` | Earlier or shorter first |
| A named type made from one of these, such as `type Level: Int` | By the value inside |

Records, choice types, lists, `Bool` and `Option` have no order. Sort them by a key that has one:

```console
$ lidra check wrong_records.lid
wrong_records.lid:15:17: sorted needs a type that < works on, and a Player is a record
    for player in players.sorted() { terminal.print(player.name) }
                  ^
  goal WrongRecords: Show a mistake that the checker refuses.
```

`Float` has `<` but is not `Ordered`, because `NaN` has no place among the other numbers. A list of `Float` has `largest` and `smallest`, and is refused by `sorted`:

```console
$ lidra check wrong_floats.lid
wrong_floats.lid:6:17: sorted needs a type that < works on, and a Float is a number whose values do not all have an order
    const sizes = [Float(2.5), Float(1)].sorted()
                  ^
  goal WrongFloats: Show a mistake that the checker refuses.
```

[Bool, Option and comparison](bool-and-option.md#equal-and-ordered) defines `Ordered`.

:::why
A function that compares two items can contradict itself without anyone noticing: it says a is before b, b before c, and c before a. A sort then gives nonsense, differently on each system. A key has an order already, so this mistake cannot be written.
:::

## Functions

### sorted

```lidra
fn List<T>.sorted<T: Ordered>() -> List<T>
```

Gives the items from smallest to largest.

For the largest first, follow it with `reversed()`. `sorted` has no `stable` parameter: equal items of an ordered type cannot be told apart, so it always takes the quicker way.

```lidra
test [3, 1, 2].sorted() == [1, 2, 3]
test [2.5, 1, 2.25].sorted() == [1, 2.25, 2.5]
test ["pear", "Apple", "apple", "Zebra", "10", "9", "éclair"].sorted() == [
  "10",
  "9",
  "Apple",
  "Zebra",
  "apple",
  "pear",
  "éclair",
]
test [Level(3), Level(1)].sorted() == [Level(1), Level(3)]
test [
  Date(year: 2027, month: 3, day: 1),
  Date(year: 2026, month: 12, day: 24),
].sorted() == [
  Date(year: 2026, month: 12, day: 24),
  Date(year: 2027, month: 3, day: 1),
]
test [2.minutes, 5.seconds].sorted() == [5.seconds, 2.minutes]
test [3, 1, 2].sorted().reversed() == [3, 2, 1]
test {
  const first = [3, 1, 2]
  const second = first.sorted()
  first == [3, 1, 2] and second == [1, 2, 3]
}
```

The third test shows the order of texts. It is the order of code points, the same everywhere, and not the order of a dictionary in any language. To sort names as a reader expects, sort by a key that removes what should not count:

```lidra
test ["pear", "Apple", "apple", "Zebra"].sorted_by(fn(name) {
  name.lowercase()
}) == ["Apple", "apple", "pear", "Zebra"]
```

### sorted_by

```lidra
fn List<T>.sorted_by<K: Ordered, E>(key: fn(T) -> K fails E, largest_first: Bool = false, stable: Bool = true) -> List<T> fails E
```

Gives the items in the order of the key that the function gives for each.

| Parameter | Effect |
| --- | --- |
| `key` | A function from an item to its key. It is called once for each item, in the order of the list, before any sorting |
| `largest_first` | `true` puts the largest key first. Without it the smallest is first |
| `stable` | `false` lets items with equal keys come out in any order, which is quicker. See [Equal keys](#equal-keys) |

The key is given first and needs no name. The other two are always named.

Fails: whatever the key function fails with, at the first item for which it fails. Nothing is sorted then.

The tests below use this list:

```lidra
type Player {
  name: Text
  score: Int
}

const players = [
  Player(name: "Mira", score: 30),
  Player(name: "Ann", score: 45),
  Player(name: "Bo", score: 30),
  Player(name: "Zoe", score: 45),
  Player(name: "Tom", score: 12),
]

fn names(all: List<Player>) -> List<Text> {
  all.map(fn(player) { player.name })
}
```

```lidra
test names(players.sorted_by(fn(player) { player.score })) == [
  "Tom",
  "Mira",
  "Bo",
  "Ann",
  "Zoe",
]
test names(players.sorted_by(
  fn(player) { player.score },
  largest_first: true,
)) == ["Ann", "Zoe", "Mira", "Bo", "Tom"]
test names(players.sorted_by(fn(player) { player.name })) == [
  "Ann",
  "Bo",
  "Mira",
  "Tom",
  "Zoe",
]
test ["plum", "fig", "apple"].sorted_by(fn(name) { name.characters.count }) == [
  "fig",
  "plum",
  "apple",
]
test [3, -1, -2].sorted_by(fn(n) { n.size() }) == [-1, -2, 3]
```

With `largest_first: true`, items with equal keys still keep the order they had in the list: `Ann` stays before `Zoe`, and `Mira` before `Bo`. So this is not the same as sorting and then calling `reversed()`, which would turn those around too.

A key function that can fail passes its error on:

```lidra
error TooLong(name: Text) "{name} is too long."

fn size(name: Text) -> Int fails TooLong {
  if name.characters.count > 6 { fail TooLong(name) }
  name.characters.count
}

test ["plum", "fig"].sorted_by(size) == ["fig", "plum"]
test ["plum", "watermelon", "fig"].sorted_by(size) fails TooLong("watermelon")
```

The function takes one item. A function of two items, as other languages' sorts take, is refused:

```console
$ lidra check wrong_compare.lid
wrong_compare.lid:6:17: sorted_by needs a type that < works on, and a Bool is not a number or a text
    const sizes = [3, 1, 2].sorted_by(fn(a, b) { a < b })
                  ^
  goal WrongCompare: Show a mistake that the checker refuses.
wrong_compare.lid:6:37: this place gives 1 value, but this function takes 2 values
    const sizes = [3, 1, 2].sorted_by(fn(a, b) { a < b })
                                      ^
  goal WrongCompare: Show a mistake that the checker refuses.
wrong_compare.lid:6:37: sorted_by needs fn(Int) -> Bool for key, but got fn(a: Int, b: something unknown) -> Bool
    const sizes = [3, 1, 2].sorted_by(fn(a, b) { a < b })
                                      ^
  goal WrongCompare: Show a mistake that the checker refuses.
```

### sorted_by_each

```lidra
fn List<T>.sorted_by_each(by: List<Rank<T>>, stable: Bool = true) -> List<T>
```

Gives the items sorted by the first key of `by`, items with equal first keys by the second, and so on (`VAL-039`).

Each key is made with [`rising`](#rising), for smallest first, or [`falling`](#falling), for largest first. The keys may be of different types. A later key matters only where all the keys before it are equal. Items whose keys are all equal keep the order they had, unless `stable: false` is given. With no keys at all, the result is the list as it was (`VAL-046`).

Inside the list given to `sorted_by_each`, a function value needs no type on its parameter: the checker works it out from the list being sorted (`VAL-045`).

`sorted_by_each` cannot fail, so its key functions cannot either. Where a key may fail, work out the keys first with `map` and sort the results. Giving `rising` a function that can fail is refused: `rising takes a function that cannot fail, but this one can fail with NotANumber`.

```lidra
test names(players.sorted_by_each([
  falling(fn(player) { player.score }),
  rising(fn(player) { player.name }),
])) == ["Ann", "Zoe", "Bo", "Mira", "Tom"]
test names(players.sorted_by_each([rising(fn(player) { player.score })])) == [
  "Tom",
  "Mira",
  "Bo",
  "Ann",
  "Zoe",
]
test names(players.sorted_by_each([])) == ["Mira", "Ann", "Bo", "Zoe", "Tom"]
```

The list holds `Rank` values, not bare functions, because each key must say which way it goes:

```console
$ lidra check wrong_bare.lid
wrong_bare.lid:12:42: this list holds a Rank<Player>, but this gives a function
    const sorted = players.sorted_by_each([fn(player) { player.score }])
                                           ^
  goal WrongBare: Show a mistake that the checker refuses.
wrong_bare.lid:12:45: nothing here says what player is. Give it a type, such as fn(player: Int)
    const sorted = players.sorted_by_each([fn(player) { player.score }])
                                              ^
  goal WrongBare: Show a mistake that the checker refuses.
```

### rising

```lidra
export fn rising<T, K: Ordered>(key: fn(T) -> K) -> Rank<T>
```

Gives a [`Rank`](#rank) that orders items by the key, smallest first.

It is a plain function, called by name. The key function cannot fail.

### falling

```lidra
export fn falling<T, K: Ordered>(key: fn(T) -> K) -> Rank<T>
```

Gives a [`Rank`](#rank) that orders items by the key, largest first.

### Rank

```lidra
export type Rank<T> { order: fn(items: List<T>, stable: Bool) -> List<Int> }
```

One key of a sort with its direction, for items of type `T`. `rising` and `falling` make one, and `sorted_by_each` takes a list of them.

A `Rank` is a value. It can be kept in a `const`, given back by a function, and used for several sorts, so that the order of a table is written in one place. Outside the list of a `sorted_by_each` call, the function value's parameter needs its type, since nothing else there says what is sorted:

```lidra
goal Ranks "Keep the order of a leaderboard in one place and use it twice."

module Ranks for Ranks

type Player {
  name: Text
  score: Int
  team: Text
}

fn board() -> List<Rank<Player>> {
  [
    falling(fn(player: Player) { player.score }),
    rising(fn(player: Player) { player.name }),
  ]
}

fn names(players: List<Player>) -> Text {
  players.map(fn(player) { "{player.name} {player.score}" }).join(", ")
}

fn main(terminal: Terminal) {
  const players = [
    Player(name: "Mira", score: 30, team: "red"),
    Player(name: "Ann", score: 45, team: "blue"),
    Player(name: "Bo", score: 30, team: "blue"),
    Player(name: "Zoe", score: 45, team: "red"),
  ]
  terminal.print("All: {names(players.sorted_by_each(board()))}")
  for team, its in players.grouped_by(fn(player) { player.team }) {
    terminal.print("{team}: {names(its.sorted_by_each(board()))}")
  }
}
```

```console
$ lidra run ranks.lid
All: Ann 45, Zoe 45, Bo 30, Mira 30
red: Zoe 45, Mira 30
blue: Ann 45, Bo 30
```

Leaving the type off gives:

```console
$ lidra check wrong_typed.lid
wrong_typed.lid:11:31: nothing here says what player is. Give it a type, such as fn(player: Int)
    const by_score = falling(fn(player) { player.score })
                                ^
  goal WrongTyped: Show a mistake that the checker refuses.
```

The one field of a `Rank`, `order`, holds a function that gives the positions of a list's items in sorted order. [`arranged`](lists.md#arranged) turns such positions into a list. Programs have no need to call it: it is how `sorted_by_each` is built. A `Rank` holds a function, so it is not data, and cannot be an app's state or a map's key.

## Equal keys

`sorted_by` and `sorted_by_each` are stable: items whose keys are equal keep the order they had in the list (`VAL-037`). A list sorted by date and then by customer is still in date order within each customer.

`stable: false` gives that up for speed. Items with equal keys may then come out in any order. That order depends only on the list, so it is the same for the same list on every run and every system (`VAL-044`).

```lidra
goal Steady "Show what a stable sort keeps and an unstable sort may give up."

module Steady for Steady

type Card {
  rank: Int
  name: Text
}

fn names(cards: List<Card>) -> Text {
  cards.map(fn(card) { card.name }).join(" ")
}

fn main(terminal: Terminal) {
  var cards: List<Card> = []
  for place, name in "a b c d e f g h i j k l m n o p q r s t".split(" ") {
    cards = cards.add(Card(rank: place.remainder(3), name))
  }
  terminal.print("As dealt:      {names(cards)}")
  const steady = cards.sorted_by(fn(card) { card.rank })
  const quick = cards.sorted_by(
    fn(card) { card.rank },
    stable: false,
  )
  terminal.print("Stable:        {names(steady)}")
  terminal.print("stable: false: {names(quick)}")
}
```

```console
$ lidra run steady.lid
As dealt:      a b c d e f g h i j k l m n o p q r s t
Stable:        a d g j m p s b e h k n q t c f i l o r
stable: false: a s d p g m j t q n k h e b l i o f r c
```

Both results are sorted by rank. The stable one keeps each rank's cards in the order they were dealt.

| | Stable, the default | `stable: false` |
| --- | --- | --- |
| Items with equal keys | Keep their order | Any order, the same on every run |
| Speed | Slower | Quicker: in the project's own measurement of half a million records, about two thirds of the time for a number key and about a third for a text key |
| Extra room while sorting | A second list of positions | None |

Use `stable: false` for large lists where the keys are all different, or where the order of equal items does not show.

:::why
Stable is the default because a list that jumps around between two sorts looks like a mistake, and the cost is small for most lists. The quicker sort is one named parameter away for the lists where it matters.
:::

## Common tasks

| To | Write |
| --- | --- |
| Sort largest first | `list.sorted().reversed()`, or `sorted_by(key, largest_first: true)` |
| Sort texts without regard to capitals | `names.sorted_by(fn(name) { name.lowercase() })` |
| Sort a map's entries by value | `map.entries().sorted_by(fn(entry) { entry.value })` |
| Sort a map's keys | `map.keys().sorted()` |
| Take the top three | `list.sorted_by(key, largest_first: true).take(3)` |
| Find only the largest or smallest | `list.largest()`, `list.smallest()` |
| Sort by two fields | `list.sorted_by_each([rising(first), falling(second)])` |
| Sort and remove repeats | `list.without_repeats().sorted()` |
| Sort texts that hold numbers by number | Read the numbers first: `try texts.map(fn(text) { try Int(text) })`, then `sorted()` |

A list of `Float` values cannot be sorted directly, since a `Float` is not an ordered key. Sort by a key that is, such as the value scaled and made whole:

```lidra
fn in_order(sizes: List<Float>) -> List<Float> fails TooBig {
  try sizes.sorted_by(fn(size) { try (size * 1000).whole() })
}
```

`in_order([Float(2.5), Float(0.125), Float(1)])` gives the values as `0.125 1 2.5`. It fails with `TooBig` for a value that no `Int` holds, `NaN` and `Infinity` included.

## Names from other languages

| Elsewhere | In Lidra |
| --- | --- |
| `sort`, `order` | `sorted` |
| `sortBy`, `orderBy`, `sortedWith`, `sort(key=...)` | `sorted_by` |
| `sort(reverse=True)`, `sortedByDescending` | `sorted_by(key, largest_first: true)` |
| `thenBy`, `thenComparing`, a tuple as key | `sorted_by_each` with `rising` and `falling` |
| `sort_unstable` | `stable: false` |
| A comparison function, `Comparator`, `<=>` | A key |
| `reverse` | `reversed` |
| `max`, `min` | `largest`, `smallest` |

The checker gives the first two itself: `a List<Int> cannot sort`, with `try: sorted`.

## See also

- [List](lists.md)
- [Bool, Option and comparison](bool-and-option.md), for `Ordered` and the order of each type
- [Text](text.md), for the order of texts
- [Map and Set](maps-and-sets.md), for `entries`
- [Standard library overview](index.md)
