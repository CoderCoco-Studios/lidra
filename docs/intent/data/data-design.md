---
prefix: DATA
---
# Data

Status: approved by the owner.

## Context and Design Philosophy

The [types design](../types/types-design.md) gives the basic types and named
types. This adds how a program builds its own data and changes it. All data is
values: giving one to a function or another name never links the two, so no code
can change data that other code is holding.

## Records and cases

```
type Order {
  id: OrderId
  customer: Text
  lines: List<Line>
  note: Option<Text>
}

type Payment = Cash | Card(last4: Text) | Transfer(sender: Text, on: Date)
```

A record has every field, always. It is made like a call,
`Order(id, customer, lines: [], note: None)` where
`id` and `customer` are names with those values, and `order.customer` reads a field.

A type written with `|` is one of its cases, and a case can hold fields. This does
the work of enums, unions and small class families. A case is written by its name
alone, or `Payment.Cash` when two types the file can see share it. A long list puts
each case on its own line, starting with `|`.

A type can contain itself through a case, an `Option` or a collection, so that a
value can end somewhere:

```
type Sum = Number(value: Decimal) | Both(left: Sum, sign: Sign, right: Sum)
```

A record may have rules, as named types do:

```
type Order {
  id: OrderId
  lines: List<Line>
  rule not_empty "An order has at least one line." { lines.count > 0 }
}
```

Making one then fails with `Order.not_empty`, an error whose words are the rule's.
When every value given is written in the code or is a `const` worked out while
building, the checker runs the rule itself, and the making cannot fail. A record
with rules is changed with `order.copy(lines: more)`, which fails the same way.

## Changing data

Nothing in a value ever changes. A `var` or an app's state is given a new value:

```
var basket: List<Line> = []
basket = basket.add(line)
order.note = Some("Leave at the door")
stock[item] = 12
board[row][column] = Cross
```

The last three are short for giving the whole value again with one part different.
They work only on a `var` or a state. A map given a key it does not have adds it. A
list position that does not exist is a bug; `list.replace(at: 3, by: line)` is the
form that fails with `NoSuchItem` instead. For a fixed value,
`order.copy(note: None)` gives a changed copy.

Every function on a collection gives a new one. Writing `basket.add(line)` alone is
an error, because the result would be lost. This catches a mistake that is silent
in languages where some functions change the list and some do not. The
[memory design](../memory/memory-design.md) says how this avoids copying.

## Looking things up

`list[0]` and `map[key]` give an `Option`, since there may be nothing there. `else`
handles that in a word. A map's key and a set's item can be anything `==` can
compare. Both keep the order in which things were added.

## Working for many types

```
fn largest<T: Ordered>(items: List<T>) -> Option<T> {
  var best = items.first() else return None
  for item in items {
    if item > best { best = item }
  }
  Some(best)
}

type Page<T> { items: List<T>, next: Option<Int> }
```

`T` stands for any type. What it stands for is worked out from the values given or
the type wanted, and is never written in a call. So `<` in an expression always
compares, and `<` after a type's name always opens its list of types.

There are three promises to ask of a type, each including the one before:

| Promise | Means | Kept by |
|---|---|---|
| `Data` | Nothing but values inside | Basic types, and records, cases and collections of data |
| `Equal` | `==` works | Data with no `Float` inside |
| `Ordered` | `<` works, and puts any two in order | Whole numbers, `Decimal`, `Text`, and named types made from them |

A program cannot add its own. `Float` has `<` but is not `Ordered`, because not
every two of its values have an order.

**Instead of interfaces.** Where code must work with several kinds of thing:

| The kinds are | Use |
|---|---|
| Known now | A type with cases, and `match`. The checker finds every place a new one affects |
| Added by others later | A record of functions |

```
type Storage {
  save: fn(Order) fails StorageFull
  find: fn(OrderId) -> Option<Order>
}
```

A test makes a `Storage` with two short functions, so no special tool is needed to
stand in for the real one.

## Functions that can fail, given to others

A function's type lists its errors. A function that takes one can pass them on, by
naming them the way `T` names a type:

```
fn each<T, E>(items: List<T>, do: fn(T) fails E) fails E {
  for item in items { try do(item) }
}
```

`E` stands for whatever errors the given function lists, perhaps none. So
`try orders.map(price)` fails with exactly what `price` can, and `orders.map(name)`
needs no `try`. A name used after `fails` is always such a list and never a type.
Inside the function, `E` is also a pattern that fits any of them:

```
match do(item) {
  E as problem => problems = problems.add(problem.message)
}
```

A function value's own `try` adds to that value's errors, and the call it is given
to then needs handling in turn:

```
const pages = try addresses.map(fn(address) { try net.get(address) })
```

## What is data

Functions, views, access, queues, locked values, things that must be closed, and handles to another
language's things are not data. Neither is a record or case that holds one, and the
checker says which field is the reason. Only data can be an app's state, an
action's or error's value, a map's key, an item in a queue, or a `const` outside a
function. Everything else may hold either.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Changing a collection | Gives a new one, stored with `=` | Changes it in place | One rule for all data, and forgetting to store is an error |
| Writing to a list position | `list[3] = x`, a bug if there is none | Only a function that fails | Tables and grids are filled in loops whose positions are known. The failing form is there for positions that come from input |
| Several kinds of thing | Cases, or a record of functions | Interfaces, traits, type classes | Code that picks a function by a value's type cannot be followed by reading. These two can |
| Errors of a given function | Named like a type, after `fails` | A fixed list; any error | A fixed list makes every collection function exist twice. Any error would end exact lists |
| Types in a call | Never written | `parse<Int>(text)` | `<` keeps one meaning in expressions, and the type goes on the name instead |
| Two results at once | A record | Tuples | `.first` and `.second` say nothing about meaning |
| Default field values | None | Allowed | A new field should make every place that builds the record decide |
| Second name for a type | None | Aliases | A named type does more: it keeps the two apart |
| Data of unknown shape | The standard library's `Json`, a type with cases | `Any` | `Any` switches the checker off for everything it touches |

## Open Questions & Future Decisions

### Deferred
1. Which functions collections have: the standard library design.
2. Turning data to and from JSON without writing it by hand: the same design.
3. Hiding a record's fields from other files. A named type with rules guards what
   matters today.
