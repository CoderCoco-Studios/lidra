---
title: Pools and references
summary: How Lidra replaces pointers, with shared for lending a variable to one call, and Pool and Ref for things that point at each other.
---

Lidra code never sees an address. A pointer does three jobs in other languages, and Lidra gives each job its own form, so that a reader sees which one is meant.

| Job | In Lidra |
| --- | --- |
| Hand over big data without copying it | Nothing to write. Passing a value never copies it. See [Memory](memory.md) |
| Let a function change something that belongs to its caller | `shared`: the function borrows the variable until it returns |
| Let things point at each other, such as stations on a map or a tree whose nodes know their parents | `Ref`, a reference into a `Pool` |

This page covers the second and third. What they keep out is the usual harm of pointers: freed memory still in use, two tasks changing one thing, a circle that is never freed, and a change that the reader of a call cannot see.

## Lending a variable: `shared`

Values in Lidra do not change, so a function normally gives back a new value: `basket = basket.add(line)`. That stays the usual way. Sometimes it is awkward: the function already has a result of its own, or it changes two things. For those cases a function can borrow a variable of its caller.

```lidra
fn add_line(shared basket: List<Line>, line: Line) fails BasketFull
  keeps small
{
  basket = basket.add(line)
  if basket.count > 3 { fail BasketFull }
}

fn swap(shared left: Int, shared right: Int) {
  const kept = left
  left = right
  right = kept
}

fn run(terminal: system.Terminal) fails BasketFull {
  const tea = Line(name: "Tea", price: 3)
  var mine: List<Line> = []
  try add_line(basket: shared mine, line: tea)
  terminal.print("{mine.count} line")

  var order = Order(buyer: "Ann", lines: [])
  try add_line(basket: shared order.lines, line: tea)
  try add_line(basket: shared order.lines, line: tea)
  terminal.print("{order.buyer} has {order.lines.count} lines")

  var scores = [1, 2, 3]
  swap(left: shared scores[0], right: shared scores[2])
  terminal.print(scores.map(fn(n) { "{n}" }).join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BasketFull as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run basket.lid
1 line
Ann has 2 lines
3 2 1
```

`shared` before a parameter means that the function may give it a new value, like a `var`, and that the caller's variable then holds that value. Other languages call this an in-out or by-reference parameter.

### The call says `shared` too

Nobody has to open `add_line` to learn that `mine` is different on the next line: the call says so. Leaving the word out is an error.

```lidra
  add(list: mine, item: 2)
```

```text
probe.lid:13:13: add may change list, so the call says shared too
    add(list: mine, item: 2)
              ^
  try: list: shared mine
```

The reverse is an error as well. Writing `shared` for a parameter that is not declared `shared` gives `size only reads list, so it cannot be lent`.

Where the variable has the same name as the parameter, the name is written once, as in any call: `add_line(shared basket, line)`.

:::why
A change that the call does not show is what makes pointers hard to follow. With the mark at both ends, every line that can change a variable is visible in the function that owns it.
:::

### What can be lent

A place that can be given a new value:

- a `var`
- a state of the app, inside an [action](apps.md)
- a `shared` parameter, lent on to another function
- a field of one of these, such as `shared order.lines`
- a position in a list or a key of a map of one of these, such as `shared scores[0]`

A `const` cannot be lent: `mine is a const, so it never changes`. A list position that does not exist, or a map key that the map does not have, is a [bug](errors.md) when the call runs.

A field of a record whose type has rules cannot be lent alone, since the change could break a rule with nobody checking:

```text
probe.lid:21:21: a Trip has rules, so a part of it cannot be changed alone
    swap(left: shared trip.from_day, right: shared trip.to_day)
                      ^
  try: lend a var of its own, and then trip = try trip.copy(from_day: ...)
```

### One borrower at a time

A call cannot lend the same place twice, lend a place and a part of it, or lend a place and read it for another argument. The checker names both uses:

```text
probe.lid:14:31: swap is lent n twice
    swap(left: shared n, right: shared n)
                                ^
probe.lid:15:37: swap is lent mine[0] and mine[at], which may be the same place
    swap(left: shared mine[0], right: shared mine[at])
                                      ^
probe.lid:16:32: add is lent mine, so nothing else in the call can use it
    add(list: shared mine, item: mine.count + n)
                                 ^
  try: give mine.count + n to a const first
```

Two fixed positions, such as `scores[0]` and `scores[2]`, are known to differ and are accepted. Two positions where one is worked out while the program runs are treated as the same place.

So inside a function, a borrowed variable changes only where that function changes it. Nothing else can reach it during the call.

### The loan ends with the call

A borrowed variable cannot be kept. It cannot be stored in a value, given back, or used by a function value:

```text
probe.lid:22:10: list is lent to this function, so a function value cannot use it. Give its value to a const first
    fn() { list.count }
           ^
```

A task in a [`together` block](at-once.md) cannot borrow from outside itself either. A loan can therefore never outlive the variable it points at, and never reaches another task. Lidra needs no lifetime marks to prove this, because there is nowhere to put a borrowed place except in another call.

### A failure changes nothing

If the function gives back an error, the caller's variable holds what it held before the call, as an app's state does after a failed action. `add_line` above adds first and checks afterwards, and this test still passes:

```lidra
test small {
  const tea = Line(name: "Tea", price: 3)
  var mine = [tea, tea, tea]
  match add_line(basket: shared mine, line: tea) {
    BasketFull => {}
  }
  mine.count == 3
}
```

This has a cost in one case. Where a failure can come after a change, the old value is held until the call ends, which costs one copy of what changes. A function that cannot fail, or that fails only before its first change, costs none: a lent list that nothing else holds is changed in place.

### `shared` in a function's type

The type of a function shows what it borrows: `fn(shared basket: List<Line>, line: Line)`. It is a different type from the same one without `shared`.

A function that only borrows data can still reach nothing else. It has no access, so it still gives the same result for the same values.

`shared` has its meaning only right before a name, in a parameter list or an argument. Elsewhere it is an ordinary name that a program may use for something of its own.

## Things that point at each other: `Pool` and `Ref`

A value is built only from values that already exist, so two records cannot hold each other. When things must point at each other, they live in a `Pool`, and point with a `Ref`.

```lidra
module Family "Keep a family tree where children know their parents and parents their children."
  rule both_ways "A child's parent lists that child."
  choice in_a_pool "People point at each other through a pool. Names as links lost: two people can share a name."

type Person {
  name: Text
  parent: Option<Ref<Person>>
  children: List<Ref<Person>>
}

fn born(
  shared family: Pool<Person>,
  name: Text,
  of: Option<Ref<Person>>,
) -> Ref<Person>
  keeps both_ways, in_a_pool
{
  const child = Pool.place(
    item: Person(name, parent: of, children: []),
    into: shared family,
  )
  if of is Some(parent) {
    const known = family[parent] else bug "A parent is placed before any child."
    family[parent].children = known.children.add(child)
  }
  child
}

fn children_of(family: Pool<Person>, person: Ref<Person>) -> List<Text> {
  const known = family[person] else return []
  var names: List<Text> = []
  for child in known.children {
    if family[child] is Some(found) { names = names.add(found.name) }
  }
  names
}
test both_ways {
  var family: Pool<Person> = Pool()
  const ada = born(shared family, name: "Ada", of: None)
  const bo = born(shared family, name: "Bo", of: Some(ada))
  const cy = born(shared family, name: "Cy", of: Some(ada))
  bo != cy and children_of(family, person: ada) == ["Bo", "Cy"]
}
```

A `Pool<Person>` holds things of one type. `Pool.place(item:, into:)` puts one in and gives back its `Ref<Person>`. The pool is lent with `shared`, because placing changes it. A child holds a `Ref` to its parent, and the parent holds a `Ref` to each child: a circle, which a plain record could not express.

| Code | Does |
| --- | --- |
| `Pool()` | An empty pool. Its type comes from the annotation: `var family: Pool<Person> = Pool()` |
| `Pool.place(item:, into: shared pool)` | Puts an item in, and gives its `Ref` |
| `pool[ref]` | An `Option` of the item: `None` once it was removed |
| `pool[ref] = item`, `pool[ref].field = value`, `shared pool[ref]` | Changes that one item. Where it was removed, a bug |
| `pool.remove(ref)` | A pool without that item, or the same pool where it is not there |
| `pool.count` | How many items it holds |
| `for ref, item in pool` | Each item with its `Ref`, in the order they were placed. `for _, item in pool` when the `Ref` is not needed |
| `ref == other` | Whether two `Ref`s point at the same item |

### Using it

```lidra
fn run(terminal: system.Terminal) fails BadJson {
  var family: Pool<Person> = Pool()
  const ada = born(shared family, name: "Ada", of: None)
  const bo = born(shared family, name: "Bo", of: Some(ada))
  const cy = born(shared family, name: "Cy", of: Some(ada))
  terminal.print("{family.count} people. Ada: {listed(family, person: ada)}")

  for ref, person in family {
    const mark = if ref == ada { " (the eldest)" } else { "" }
    terminal.print("{person.name}{mark}")
  }

  family = family.remove(bo)
  terminal.print("{family.count} people. Ada: {listed(family, person: ada)}")

  const dee = born(shared family, name: "Dee", of: Some(cy))
  if dee != bo and (family[bo] is None) {
    terminal.print("Dee is someone new. The old Ref to Bo finds nobody.")
  }

  const text = Json.write(family)
  const again: Pool<Person> = try Json.read(text)
  terminal.print("Read back. Cy: {listed(family: again, person: cy)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadJson as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run family.lid
3 people. Ada: Bo and Cy
Ada (the eldest)
Bo
Cy
2 people. Ada: Cy
Dee is someone new. The old Ref to Bo finds nobody.
Read back. Cy: Dee
```

Four properties are worth knowing.

**Looking up gives an `Option`.** The item may have been removed, so `pool[ref]` is handled with `else`, `match` or `is Some(...)`, like a list position. After `family.remove(bo)`, Ada's list of children still holds the `Ref` to Bo, and `children_of` skips it because the lookup gives `None`. Removing an item does not hunt down the `Ref`s to it.

**An old `Ref` never finds a stranger.** The pool uses the place of a removed item again, but a `Ref` remembers which use of the place it meant. The `Ref` to Bo keeps finding `None` after Dee was placed.

**A `Ref` alone reaches nothing.** It is a small piece of data: a position and a count of uses. The pool is needed as well, so a function that is given only a `Ref` can pass it on or compare it, and its parameters still show what it can read.

**A pool of data is data.** It can be an app's state, be compared, and be written as JSON and read back with every `Ref` finding what it found before, as the last lines of `main` show.

### Changing a removed item is a bug

```lidra
  stations = stations.remove(north)
  stations[north] = Station("Far North")
```

```console
$ lidra run probe.lid
probe.lid:11:3: stations[north] has nothing to change, because what this Ref points at was removed
  module Probe: Change a station that was removed.
```

Read with `pool[ref]` first when an item may be gone.

### A `Ref` belongs to a type, not to one pool

The checker refuses a `Ref` to one type on a pool of another:

```text
probe.lid:16:24: a Pool<Train> is looked up by a Ref<Train>, but this gives a Ref<Station>
    const found = trains[north] else Train("None")
                         ^
  module Probe: Use a Ref on the wrong pool.
```

It does not catch a `Ref` used on a different pool of the same type. Such a lookup finds that pool's item at the same place, or `None`. Keep one pool for each kind of thing, and pass it along with its `Ref`s.

### Circles cost nothing

Since a `Ref` holds nothing in memory, a circle of `Ref`s is harmless. The items of a pool are freed with the pool, whatever points at what. Finding an item is one check and one step into a list, with no search.

### Pool or map

Use a `Map` where things have a name of their own, such as an order number or a user name: the key then means something outside the program. Use a `Pool` where the only identity a thing has is "this one", and where items link to each other. A pool makes the identities for you and is quicker to look up.

The example program `stations`, printed by `lidra guide stations`, builds a railway line in a pool and finds the neighbors of a station.

## Data that several tasks change

`shared` never reaches another task. Data that several tasks must change is a `Locked` value, which says why it exists. [Doing things at once](at-once.md#data-that-several-tasks-change-locked) describes it. The two names are kept apart on purpose: if you write `Shared(...)`, the checker answers with `try: Locked`.

## Pointers of C libraries

A C library's pointers are the business of its typings file, which says which parameters are outputs and who frees what. Lidra code that calls the library sees values and handles, never an address. See [C](../interop/c.md).

:::why
A pointer that can be kept anywhere, as in Go, C or Java's objects, means that anything might change at any time through a copy held elsewhere. Actions could not be undone, tasks would race, and circles would need a garbage collector. Rust's borrowing with lifetimes lets a borrowed place be kept, at the price of marks that people and agents struggle with. Lidra takes the simpler part of each: a loan that lasts one call, and references that are plain data.
:::

## See also

- [Queue, Locked, Pool and Ref](../library/tasks.md) in the standard library, for every function of `Pool` and `Ref`
- [Changing data](changing-data.md), for the usual way to change a value
- [Functions and calls](functions.md), for parameters and arguments
- [Declarations](../reference/declarations.md) in the language reference, for the exact rules of `shared` parameters
- [Doing things at once](at-once.md), for `Locked`
- [Memory](memory.md), the next page of the guide
