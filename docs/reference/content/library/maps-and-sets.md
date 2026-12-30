---
title: Map and Set
summary: The Map and Set types: making them, looking up and changing entries, the order they keep, and every function with its exact signature.
---

A `Map<K, V>` holds values under keys, and finds the value of a key without going through the others. A `Set<T>` holds items with no repeats, and answers whether an item is there the same way. Both keep the order in which things were first added, on every run and every system.

Both are values, as all data in Lidra is: no function changes the map or set it is called on. Each gives a new one, which costs no copy when nothing else holds the old.

`Map` and `Set` are basic names: a program cannot declare a type with either name, and nothing on this page needs an import.

A line that starts with `test` on this page states a fact that `lidra test` proved. [Standard library overview](index.md#how-to-read-these-pages) explains the two forms of example.

## Summary

| Name | On | Gives |
| --- | --- | --- |
| [`["a": 1]`, `[:]`](#making-a-map) | `Map` | A map written in code |
| [`map[key]`](#looking-up-a-key) | `Map` | `Option<V>` |
| [`map[key] = value`](#changing-a-map) | `Map` | Changes a `var` |
| [`count`](#count) | `Map` | `Int` |
| [`is_empty`](#is_empty) | `Map` | `Bool` |
| [`contains`](#contains) | `Map` | `Bool`: whether the key is there |
| [`remove`](#remove) | `Map` | The map without a key |
| [`keys`](#keys), [`values`](#values), [`entries`](#entries) | `Map` | A list of each |
| [`joined`](#joined) | `Map` | Two maps as one |
| [`Entry`](#entry) | | A record of a key and its value |
| [`Set(items)`](#making-a-set) | `Set` | A set of the items of a list |
| [`count`](#setcount), [`is_empty`](#setis_empty), [`contains`](#setcontains) | `Set` | `Int`, `Bool`, `Bool` |
| [`add`](#setadd), [`remove`](#setremove) | `Set` | The set with or without an item |
| [`both`](#setboth), [`either`](#seteither), [`without`](#setwithout) | `Set` | What two sets share, hold together, or the first holds alone |

## Map

```lidra
export type Map<K: Equal, V> native
```

A map from keys of type `K` to values of type `V`. Each key is there at most once.

The key can be any type that `==` works on, which Lidra calls `Equal`: numbers other than `Float`, texts, records, choice types, lists, and anything else made only of those. The value can be any type at all, a function or another map included. [Bool, Option and comparison](bool-and-option.md#equal-and-ordered) lists what is `Equal`.

```lidra
goal Stock "Keep the count of each thing on a shelf."

module Stock for Stock

fn main(terminal: Terminal) {
  var stock = ["tea": 5, "milk": 2]
  stock["jam"] = 1
  stock["tea"] = (stock["tea"] else 0) + 4
  stock = stock.remove("milk")
  for name, count in stock { terminal.print("{name}: {count}") }
  const eggs = stock["eggs"] else 0
  terminal.print("eggs: {eggs}")
  const names = stock.keys().sorted().join(", ")
  terminal.print(
    "{stock.count} kinds: {names}. {stock.values().sum()} things in all.",
  )
}
```

```console
$ lidra run stock.lid
tea: 9
jam: 1
eggs: 0
2 kinds: jam, tea. 10 things in all.
```

### Making a map

A map is written as pairs of `key: value` between square brackets, separated by commas. The empty map is `[:]`. All keys have one type and all values have one type.

When a key is written twice, the map holds it once, with the value written last.

`[:]` does not say what it holds, so its place must (`EXPR-005`):

```console
$ lidra check wrong_empty.lid
wrong_empty.lid:6:14: nothing here says what this map holds. Give the name a type, such as const ages: Map<Text, Int> = [:]
    var ages = [:]
               ^
  goal WrongEmpty: Show a mistake that the checker refuses.
```

A key that is not `Equal` is refused (`DATA-025`):

```console
$ lidra check wrong_function.lid
wrong_function.lid:7:16: a Map's key needs ==, and a function is not data
    const jobs = [double: "double"]
                 ^
  goal WrongFunction: Show a mistake that the checker refuses.
wrong_function.lid:8:20: count needs a type that == works on, and a function is not data
    terminal.print("{jobs.count}")
                     ^
  goal WrongFunction: Show a mistake that the checker refuses.
```

A `Float` cannot be a key for the same reason: it has no `==`. Use a `Decimal`, or a text of the number rounded to the places that matter.

### Looking up a key

`map[key]` gives an `Option<V>`: `Some(value)` for a key the map has, and `None` otherwise (`DATA-023`). A missing key is not an error, so no lookup needs `try`. [`else`](bool-and-option.md#else) says what to use when there is nothing.

Keys are compared with `==`, so text keys differ by capital letters, and a record key is found by any record with the same contents.

```lidra
test ["tea": 5, "milk": 2]["tea"] == Some(5)
test ["tea": 5, "milk": 2]["jam"] == None
test (["tea": 5]["jam"] else 0) == 0
test ["tea": 5, "tea": 9] == ["tea": 9]
test {
  var places: Map<Point, Text> = [:]
  places[Point(x: 1, y: 2)] = "home"
  places[Point(x: 1, y: 2)] == Some("home")
}
```

`Point` in the last test is a record of two `Int` fields, `x` and `y`.

### Changing a map

`map[key] = value` gives a `var`, or an app's state, a new map with that one entry different. A key that the map has keeps its place and takes the new value. A key that it does not have is added after the keys already there (`DATA-021`).

The common line for counting, `found[word] = (found[word] else 0) + 1`, reads the old value with a lookup and writes the new one:

```lidra
goal WordCount "Count how often each word is used in a text."

module WordCount for WordCount

fn counts(text: Text) -> Map<Text, Int> {
  var found: Map<Text, Int> = [:]
  for word in text.lowercase().words() {
    found[word] = (found[word] else 0) + 1
  }
  found
}
test counts("The cat. the dog") == ["the": 2, "cat": 1, "dog": 1]

fn main(terminal: Terminal) {
  const found = counts("the quick fox and the slow fox and the hen")
  const most = found.entries()
    .sorted_by(
      fn(entry) { entry.value },
      largest_first: true,
    )
    .take(3)
  for entry in most { terminal.print("{entry.value} {entry.key}") }
}
```

```console
$ lidra run word_count.lid
3 the
2 fox
2 and
```

An assignment can go through several steps: `shelves["top"]["milk"] = 2` changes the map held under `"top"`. Only the last step may add a key. A step before it that names a key the map does not have is a bug, which ends the program (`DATA-022`):

```console
$ lidra run nested.lid
nested.lid:8:3: shelves["bottom"]["jam"] has nothing to change, because the map has no such key
  goal Nested: Show the bug of changing a part under a key that a map does not have.
```

Give `shelves["bottom"]` a map first.

```lidra
test {
  var stock = ["tea": 5, "milk": 2]
  stock["jam"] = 1
  stock["tea"] = 9
  stock.keys() == ["tea", "milk", "jam"] and stock["tea"] == Some(9)
}
test {
  var stock = ["tea": 5, "milk": 2]
  stock = stock.remove("tea")
  stock["tea"] = 1
  stock.keys() == ["milk", "tea"]
}
test {
  var shelves = ["top": ["tea": 5]]
  shelves["top"]["milk"] = 2
  shelves == ["top": ["tea": 5, "milk": 2]]
}
test {
  const first = ["tea": 5]
  var second = first
  second["milk"] = 2
  first.count == 1 and second.count == 2
}
```

### Going through a map

`for` over a map takes one name for each key, or two names for the key and its value. The entries come in the order in which their keys were first added (`DATA-024`).

```lidra
for name, count in stock { terminal.print("{name}: {count}") }
```

For another order, sort the keys or the entries: `stock.keys().sorted()`, or `stock.entries().sorted_by(fn(entry) { entry.value })`.

:::why
A map whose order depends on hashing gives a different output on each run or each system, and tests that pass by luck. Keeping the order of adding makes every program that prints a map give the same lines everywhere.
:::

### count

```lidra
fn Map<K, V>.count -> Int
```

Gives the number of keys. It is read, without parentheses.

```lidra
test ["tea": 5, "milk": 2].count == 2
```

### is_empty

```lidra
fn Map<K, V>.is_empty() -> Bool
```

Gives `true` when the map has no keys.

```lidra
test {
  const none: Map<Text, Int> = [:]
  none.count == 0 and none.is_empty()
}
test not ["tea": 5].is_empty()
```

### contains

```lidra
fn Map<K, V>.contains(key: K) -> Bool
```

Gives `true` when the map has the key.

It asks about keys, never about values. To ask about a value, use `map.values().contains(value)`.

```lidra
test ["tea": 5].contains("tea")
test not ["tea": 5].contains("jam")
test not ["tea": 5].contains("Tea")
```

### remove

```lidra
fn Map<K, V>.remove(key: K) -> Map<K, V>
```

Gives the map without that key and its value.

A key that the map does not have is not an error: the result is the map as it was. The other keys keep their order.

```lidra
test ["tea": 5, "milk": 2].remove("tea") == ["milk": 2]
test ["tea": 5].remove("jam") == ["tea": 5]
```

### keys

```lidra
fn Map<K, V>.keys() -> List<K>
```

Gives the keys as a list, in the order they were added.

```lidra
test ["tea": 5, "milk": 2].keys() == ["tea", "milk"]
```

### values

```lidra
fn Map<K, V>.values() -> List<V>
```

Gives the values as a list, in the order of their keys.

```lidra
test ["tea": 5, "milk": 2].values() == [5, 2]
```

### entries

```lidra
fn Map<K, V>.entries() -> List<Entry<K, V>>
```

Gives a list of [`Entry`](#entry) records, one for each key with its value, in the order of the keys.

Every [List](lists.md) function then works on the map's contents: `filter`, `sorted_by`, `map`, `take`.

```lidra
test ["tea": 5, "milk": 2].entries() == [
  Entry(key: "tea", value: 5),
  Entry(key: "milk", value: 2),
]
test ["tea": 5, "milk": 2].entries()
  .map(fn(entry) { "{entry.key}={entry.value}" }) == ["tea=5", "milk=2"]
```

### joined

```lidra
fn Map<K, V>.joined(other: Map<K, V>) -> Map<K, V>
```

Gives a map with the entries of both.

Where both have a key, the result takes the other map's value, and the key keeps the place it had in this map. Keys that only the other map has follow, in its order (`VAL-038`).

```lidra
test ["tea": 5, "milk": 2].joined(["milk": 7, "eggs": 12]) == [
  "tea": 5,
  "milk": 7,
  "eggs": 12,
]
test ["tea": 5, "milk": 2].joined(["milk": 7, "eggs": 12]).keys() == [
  "tea",
  "milk",
  "eggs",
]
```

### Entry

```lidra
export type Entry<K: Equal, V> {
  key: K
  value: V
}
```

A record of one key and its value, which [`entries`](#entries) gives. Its fields are read as `entry.key` and `entry.value`.

### Comparing maps

Two maps of the same type are equal when they have the same keys, each with an equal value. The order of the keys does not count for `==`, though it shows in `keys()`. A map has no order of its own, so `<` is refused.

```lidra
test ["a": 1, "b": 2] == ["b": 2, "a": 1]
test ["a": 1, "b": 2] != ["a": 1]
test ["a": 1, "b": 2].keys() != ["b": 2, "a": 1].keys()
```

## Set

```lidra
export type Set<T: Equal> native
```

A set of items of type `T`, each there at most once. The item can be any type that `==` works on.

Use a set to remember what has been seen, to remove repeats, and to compare two groups.

```lidra
goal Guests "Compare who was invited with who came."

module Guests for Guests

fn names(set: Set<Text>) -> Text {
  var all: List<Text> = []
  for name in set { all = all.add(name) }
  all.join(", ")
}
test names(Set(["Ann", "Bo", "Ann"])) == "Ann, Bo"

fn main(terminal: Terminal) {
  const invited = Set(["Ann", "Bo", "Mira", "Tom"])
  var came: Set<Text> = Set([])
  for name in ["Mira", "Ann", "Zoe", "Ann"] { came = came.add(name) }
  terminal.print("{came.count} came: {names(came)}")
  terminal.print("Invited and came: {names(invited.both(came))}")
  terminal.print("Stayed away: {names(invited.without(came))}")
  terminal.print("Not invited: {names(came.without(invited))}")
  terminal.print("Everyone: {names(invited.either(came))}")
  if came.contains("Zoe") { terminal.print("Zoe came.") }
}
```

```console
$ lidra run guests.lid
3 came: Mira, Ann, Zoe
Invited and came: Ann, Mira
Stayed away: Bo, Tom
Not invited: Zoe
Everyone: Ann, Bo, Mira, Tom, Zoe
Zoe came.
```

### Making a set

```lidra
fn make_set<T: Equal>(items: List<T>) -> Set<T>
```

`Set(items)` gives a set of the items of a list. The library declares it as `make_set`, and code calls it by the type's name: `Set(["Ann", "Bo"])`.

Items that are in the list more than once are in the set once, at the place of the first. An empty set is `Set([])`, where a type on the name or the place says what it holds: `var came: Set<Text> = Set([])`. Lidra has no brackets of its own for a set.

`Set` takes one list, not the items themselves: `Set("Ann", "Bo")` is refused with `Set needs 1 value, but got 2`.

```lidra
test Set(["x", "y", "x"]).count == 2
test listed(Set(["x", "y", "z", "x"])) == ["x", "y", "z"]
test {
  const none: Set<Text> = Set([])
  none.is_empty() and none.count == 0
}
```

`listed` in these tests goes through a set and gives its items as a list:

```lidra
fn listed(set: Set<Text>) -> List<Text> {
  var all: List<Text> = []
  for item in set { all = all.add(item) }
  all
}
```

### Going through a set

`for` over a set takes one name, and gives the items in the order in which they were first added (`DATA-024`). A set has no positions: `set[0]` is refused, and so is a `for` with two names.

```console
$ lidra check wrong_two.lid
wrong_two.lid:7:14: a set gives one name, not two
    for place, n in odd { terminal.print("{place}: {n}") }
               ^
  goal WrongTwo: Show a mistake that the checker refuses.
```

A set has no function that gives a list. A `for` that adds to a `var`, as `listed` above does, makes one. For a list without repeats in the first place, [`without_repeats`](lists.md#without_repeats) keeps it a list.

### Set.count

```lidra
fn Set<T>.count -> Int
```

Gives the number of items. It is read, without parentheses.

### Set.is_empty

```lidra
fn Set<T>.is_empty() -> Bool
```

Gives `true` when the set has no items.

```lidra
test not Set([1]).is_empty()
```

### Set.contains

```lidra
fn Set<T>.contains(item: T) -> Bool
```

Gives `true` when the item is in the set.

```lidra
test Set(["x", "y"]).contains("x")
test not Set(["x", "y"]).contains("z")
```

### Set.add

```lidra
fn Set<T>.add(item: T) -> Set<T>
```

Gives the set with the item in it.

An item that is already there changes nothing, and keeps its place. Like every function here, `add` gives a new set, so a line of `seen.add("Bo")` alone is refused:

```console
$ lidra check wrong_lost.lid
wrong_lost.lid:7:3: seen.add("Bo") gives a new Set<Text>, and nothing keeps it
    seen.add("Bo")
    ^
  goal WrongLost: Show a mistake that the checker refuses.
```

```lidra
test Set(["x", "y"]).add("z") == Set(["x", "y", "z"])
test Set(["x", "y"]).add("x") == Set(["x", "y"])
test listed(Set(["x", "y"]).add("z").add("x")) == ["x", "y", "z"]
```

### Set.remove

```lidra
fn Set<T>.remove(item: T) -> Set<T>
```

Gives the set without the item. An item that is not there changes nothing.

```lidra
test Set(["x", "y"]).remove("x") == Set(["y"])
test Set(["x", "y"]).remove("z") == Set(["x", "y"])
```

### Set.both

```lidra
fn Set<T>.both(other: Set<T>) -> Set<T>
```

Gives the items that are in both sets, in the order of this set. Other languages call this the intersection.

```lidra
test Set(["x", "y", "z"]).both(Set(["z", "y", "w"])) == Set(["y", "z"])
test listed(Set(["x", "y", "z"]).both(Set(["z", "y", "w"]))) == ["y", "z"]
test Set(["x"]).both(Set(["y"])).is_empty()
```

### Set.either

```lidra
fn Set<T>.either(other: Set<T>) -> Set<T>
```

Gives the items that are in one set or the other: this set's first, then those that only the other has. Other languages call this the union.

```lidra
test Set(["x", "y"]).either(Set(["y", "w"])) == Set(["x", "y", "w"])
test listed(Set(["x", "y"]).either(Set(["y", "w"]))) == ["x", "y", "w"]
```

### Set.without

```lidra
fn Set<T>.without(other: Set<T>) -> Set<T>
```

Gives the items of this set that are not in the other. Other languages call this the difference.

```lidra
test Set(["x", "y", "z"]).without(Set(["y", "w"])) == Set(["x", "z"])
test Set(["x"]).without(Set(["x"])).is_empty()
```

### Comparing sets

Two sets of the same type are equal when they hold the same items. The order in which the items were added does not count for `==`. A set has no order, so `<` is refused. To ask whether one set holds every item of another, ask whether nothing is left over: `small.without(large).is_empty()`.

```lidra
test Set([1, 2]) == Set([2, 1])
test Set([1, 2]) != Set([1])
```

## Names from other languages

When code calls a name that a map or a set does not have and another language uses that name, the checker's message gives Lidra's name (`VAL-004`):

```console
$ lidra check wrong_union.lid
wrong_union.lid:8:20: a Set<Int> cannot union
    terminal.print("{odd.union(even).count}")
                     ^
  try: either
  goal WrongUnion: Show a mistake that the checker refuses.
```

| Elsewhere | In Lidra |
| --- | --- |
| `get`, `at` | Square brackets: `map[key]`, which gives an `Option` |
| `put`, `set`, `insert` on a map | `map[key] = value` |
| `getOrDefault`, `get(key, default)` | `map[key] else default` |
| `has`, `containsKey`, `hasKey`, `includes` | `contains` |
| `size`, `length`, `len` | `count` |
| `delete`, `erase` | `remove` |
| `items`, `pairs` | `entries` |
| `merge`, `update`, `union` on a map | `joined` |
| `union` on a set | `either` |
| `intersection`, `intersect` | `both` |
| `difference`, `subtract`, `minus` | `without` |
| `isSubset` | `a.without(b).is_empty()` |

## See also

- [Standard library overview](index.md)
- [List](lists.md), for what `keys`, `values` and `entries` give
- [Bool, Option and comparison](bool-and-option.md), for `Option`, `else` and `Equal`
- [Sorting](sorting.md), for putting entries in order
- [Changing data](../guide/changing-data.md)
- [JSON](json.md), for reading and writing maps as text
