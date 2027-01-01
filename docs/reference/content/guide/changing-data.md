---
title: Changing data
summary: How a var is given a changed record, list or map, why a change never reaches another name, and how copy works with a type's rules.
---

Values in Lidra do not change. A record, a list or a map, once made, stays as it is. What changes is which value a `var` holds. Every form on this page, from `order.note = ...` to `names = names.add(x)`, gives the variable a new value and leaves every other name with the value it had.

This removes a whole class of surprises: a function you call cannot alter a list you passed it, and two names never secretly refer to one changing thing.

## A change gives a new value

```lidra
module Shop "Take orders for tea."

type Payment = Cash | Card(last4: Text)

type Line {
  item: Text
  count: Int
}

type Order {
  buyer: Text
  note: Option<Text>
  payment: Payment
  lines: List<Line>
}

fn summary(order: Order) -> Text {
  const note = order.note else "no note"
  "{order.buyer}: {order.lines.count} lines, {note}"
}

fn main(terminal: system.Terminal) {
  var order = Order(
    buyer: "Ann",
    note: None,
    payment: Cash,
    lines: [Line(item: "tea", count: 1)],
  )
  const before = order
  order.note = Some("Leave at the door")
  order.lines[0].count = 2
  order.lines = order.lines.add(Line(item: "cake", count: 1))
  const other = order.copy(buyer: "Bo", payment: Card("4242"))
  terminal.print(summary(order))
  terminal.print(summary(before))
  terminal.print(summary(other))
}
```

```console
$ lidra run shop.lid
Ann: 2 lines, Leave at the door
Ann: 1 lines, no note
Bo: 2 lines, Leave at the door
```

`before` was given the order before any change, and it still has one line and no note. The three assignments changed what `order` holds, and nothing else.

## Assigning to a part

The left side of `=` can be a path into a `var`: fields, list positions and map keys, in any mix.

```lidra
order.note = Some("Leave at the door")
order.lines[0].count = 2
```

After the assignment, the variable holds a value equal to the old one except for that part. You read it as an in-place change, and it behaves as a replacement of the whole value.

The path must start at something that can change: a `var`, or the `state` of an [app](apps.md) inside an action. Assigning to a part of a `const` or a parameter is refused like assigning to the whole:

```text
shop.lid:10:3: line is a const, so it never changes
    line.count = 2
    ^
```

The compound operators work on a part too: `line.count += 2`.

A path goes through fields of records. The fields of a case are read by `match`, and cannot be assigned through a path: `a Payment has no part called last4 to change`. Make a new case instead.

## Lists

```lidra
fn main(terminal: system.Terminal) {
  var stock = ["tea": 3]
  stock["cake"] = 12
  stock["tea"] = (stock["tea"] else 0) + 1
  var names = ["Ann", "Bo"]
  names[1] = "Cy"
  names = names.add("Di")
  var seen = Set([1])
  seen = seen.add(2)
  const teas = stock["tea"] else 0
  const keys = stock.keys().join(" ")
  terminal.print("{keys} {teas}")
  terminal.print(names.join(" "))
  terminal.print("{seen.count}")
  stock = stock.remove("tea")
  terminal.print("{stock.count}")
}
```

```console
$ lidra run shop.lid
tea cake 4
Ann Cy Di
2
1
```

There are two ways to change a list held by a `var`.

**Assign to a position.** `names[1] = "Cy"` replaces the item at an existing position. Positions count from 0.

**Assign the result of a function.** Functions such as `add`, `insert`, `remove` and `replace` give back a new list, and you store it: `names = names.add("Di")`.

Forgetting to store the result is the classic mistake when coming from a language where `add` changes the list. The checker catches it:

```text
shop.lid:5:3: names.add("Cy") gives a new List<Text>, and nothing keeps it
    names.add("Cy")
    ^
```

### A position that does not exist

Reading `names[5]` gives an `Option`, so a missing position is a `None` that you handle. Assigning to a position that does not exist is different: there is nothing to replace, and the program treats it as a [bug](errors.md#bugs-what-should-never-happen). It stops and reports the line:

```console
$ lidra run shop.lid
shop.lid:5:3: names[5] has nothing to change, because the list has 2 items
  module Shop: Take orders for tea.
```

Use the assignment form where the position is known to exist, such as inside a loop over the list's own positions. Where a position comes from input, use `names.replace(at: n, by: "Cy")`, which gives back the error `NoSuchItem` for you to handle.

:::why
Tables and grids are filled in loops whose positions are known, and making every such line handle an error would bury the code. The failing form exists for positions that come from outside.
:::

## Maps

Assigning to a key sets its value. A key that the map does not have is added, after the keys already there:

```lidra
var stock = ["tea": 3]
stock["cake"] = 12
```

Reading a key gives an `Option`, so updating a value from its old value says what to use when the key is missing:

```lidra
stock["tea"] = (stock["tea"] else 0) + 1
```

For the same reason, a compound operator cannot stand directly on a map key:

```text
shop.lid:5:3: totals["tea"] may not be there to change
    totals["tea"] += 1
    ^
  try: totals["tea"] = (totals["tea"] else 0) + 1
```

A missing key is only allowed as the last step of a path. Going through a key that is not there, to reach a field beyond it, is a bug:

```console
$ lidra run shop.lid
shop.lid:9:3: shelves["cake"].count has nothing to change, because the map has no such key
  module Shop: Take orders for tea.
```

`stock.remove("tea")` gives the map without that key. Sets work the same way with `add` and `remove`. [List](../library/lists.md) and [Map and Set](../library/maps-and-sets.md) list every function.

## Copy with a change

`record.copy(field: value)` gives a record equal to the first except for the fields named:

```lidra
const other = order.copy(buyer: "Bo", payment: Card("4242"))
```

Unlike assignment, `copy` is an expression. It works on any record, including a `const` or a parameter, because it changes nothing: it gives a new value. Naming a field that the record does not have is a problem: `copy has no value called size`.

## Records with rules

A record with [rules](types.md#types-with-rules) must keep them through every change. Assigning to one field cannot guarantee that, so it is refused, and the message shows the form to use:

```text
shop.lid:11:3: a Trip has rules, so a part of it cannot be changed alone
    trip.to_day = 0
    ^
  try: trip = try trip.copy(to_day: 0)
```

`copy` runs the record's rules exactly as making the record does. When a rule might break, the copy can fail with `Type.rule`, and you handle it with `try` or `match`:

```lidra
type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

fn longer(trip: Trip, days: Int) -> Trip fails Trip.in_order {
  try trip.copy(to_day: trip.to_day + days)
}

fn main(terminal: system.Terminal) {
  const trip = Trip(from_day: 1, to_day: 3)
  match longer(trip, days: 6) {
    changed => terminal.print("Ends on day {changed.to_day}")
    Trip.in_order as problem => terminal.print(problem.message)
  }
  match longer(trip, days: -20) {
    changed => terminal.print("Ends on day {changed.to_day}")
    Trip.in_order as problem => terminal.print(problem.message)
  }
}
```

```console
$ lidra run shop.lid
Ends on day 9
A trip never ends before it starts.
```

A value that breaks a rule is never produced, so every `Trip` in the program is in order, whichever way it was made.

## Changing a caller's variable

A function receives values, and a change inside the function never reaches the caller. The one exception is a parameter marked `shared`, with `shared` written at the call as well:

```lidra
fn add_line(shared basket: List<Text>, line: Text) { basket = basket.add(line) }

add_line(basket: shared mine, line: "cake")
```

[Functions and calls](functions.md#shared-parameters) covers the rules.

## State that the whole program remembers

A `var` lives inside one function. A program that has to remember something between events keeps it as the `state` of an app, and changes it inside actions with the same forms as on this page: `count += 1`, `orders = orders.add(order)`, `stock["tea"] = 3`. An action that fails leaves the state as it was. [Apps: state and actions](apps.md) covers this.

## What it costs

A change gives a new value in meaning, not in machine work. When no other name holds the old value, the program changes the data in place. It copies only when somebody could notice the difference, as with `before` in the first example. [Memory](memory.md) explains the mechanism.

:::why
With one rule for all data, "a change gives a new value, stored with `=`", there is nothing to remember about which functions change their argument and which give back a copy. Forgetting to store a result is a checker message, not a silent loss.
:::

## See also

- Next: [Operators](operators.md)
- [Types](types.md), records, cases and rules
- [Functions and calls](functions.md#shared-parameters), `shared` parameters
- [Apps: state and actions](apps.md), state that outlives one function
- [Memory](memory.md), when data is copied
- [Statements](../reference/statements.md), the exact rules of assignment
