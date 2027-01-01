---
prefix: PTR
---
# Pointers

Status: approved by the owner and built, apart from what is deferred below.

## Context and Design Philosophy

A pointer does three jobs in other languages. Lidra gives each its own form, so that a
reader sees which one is meant and none of the usual harm comes with it.

| Job | In Lidra |
|---|---|
| Hand over big data without copying it | Nothing to write. The [memory design](../memory/memory-design.md) does it |
| Let a function change something that is mine | `shared`: the function borrows the place until it returns |
| Let things point at each other: a map of stations, a tree with parents | `Ref`, a pointer into a `Pool` |

The harm to keep out is freed memory still in use, two tasks changing one thing, a circle
that is never freed, and a change that the reader of a call cannot see.

## Lending a place

```
fn add_line(shared basket: List<Line>, line: Line) {
  basket = basket.add(line)
}

fn main(terminal: system.Terminal) {
  var mine: List<Line> = []
  add_line(basket: shared mine, line: Line(name: "Tea", price: 3))
}
```

`shared` before an input means that the function may give it a new value, and that the
caller's place then holds it. The call says `shared` too, so nobody has to open the
function to learn that `mine` is different on the next line. Where the names are
the same, `add_line(shared basket, line)` is enough. `shared` has this meaning only
right before a name, so a program can still have a `shared` of its own.

**What can be lent** is a place that can be given a value: a `var`, a state inside an action, a field
of one, or a place in a list or map, such as `shared order.note` or `shared board[row]`.

**One borrower at a time.** A call cannot lend the same place twice, lend a place and
a part of it, or lend a place and read it for another input. The checker names both. So inside
a function, a borrowed place changes only where that function changes it.

**It ends with the call.** A borrowed place cannot be kept in a value, given back, or used by
a function value, and a task in `together` cannot borrow from outside itself. It can be lent on to another
function. So it can never outlive the thing it points at.

**A failure changes nothing.** If the function gives back an error, the caller's place
holds what it held before, as an action's state does. Where a failure can come
after a change, the old value is held until the call ends, and that costs one copy of what
changes. A function that cannot fail, or fails only before its first change, costs none.

A function's type shows it: `fn(shared basket: List<Line>, line: Line)`. A function
that only borrows data can still reach nothing else, so its tests can still be remembered.

## Things that point at each other

```
type Station {
  name: Text
  next: List<Ref<Station>>
}

fn line() -> Pool<Station> {
  var stations: Pool<Station> = Pool()
  const north = Pool.place(item: Station(name: "North", next: []), into: shared stations)
  const south = Pool.place(item: Station(name: "South", next: [north]), into: shared stations)
  stations[north] = Station(name: "North", next: [south])
  stations
}
```

A `Pool` holds things of one type. `Pool.place` puts one in and gives its `Ref`. A `Ref` can be
kept anywhere, given to anyone, and compared; two that point at the same thing are equal.

| Code | Does |
|---|---|
| `stations[north]` | An `Option<Station>`, since it may have been removed |
| `stations[north] = ...`, `shared stations[north]` | Changes it. Where it was removed, a bug |
| `stations.remove(north)` | A pool without it |
| `stations.count`, `for ref, station in stations` | How many; each with its `Ref`, in the order they were placed |

**A `Ref` alone reaches nothing.** The pool is needed as well, so a function that is given
only a `Ref` can pass it on or compare it, and its inputs still show what it can read.

**An old `Ref` never finds a stranger.** The place of a removed thing is used again, but the
`Ref` holds which use it meant, so it finds `None`.

**Circles are harmless.** A `Ref` is a small piece of data, a position and a number of
use, and holds nothing in memory. The things in a pool are freed with the pool. So the
memory design's promise stands. A pool of data is data: it can be an app's state, and
be saved as JSON.

Finding a thing is a check and one step into a list, with no search. A `Map` is still
the choice where things have a name of their own, such as an order number.

Not caught: a `Ref` used on another pool of the same type. It finds that pool's
thing, or `None`.

## What the compiler makes

A lent place is the address of the caller's variable in C, and the function changes it directly.
That is safe because nothing else can reach it during the call. For a big list
the count of holders stays one, so it is changed in place.

## Beside data that several tasks change

`shared` never reaches another task. Data too big to copy that several tasks change is a
`Locked(start: ..., why: ...)`, as the [together design](../together/together-design.md) describes.

## Raw pointers

A C library's pointers are the job of its typings: `out`, `freed by` and handles, as
the [C libraries design](../clang/clang-design.md) says. Lidra code never sees an address.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Changing the caller's thing | Borrowed for one call | A pointer that can be kept, as in Go, C and Java's objects | Anything might change at any time through a pointer kept elsewhere. Actions could not be undone, tasks would race, and circles would need a collector |
| | | Give back a new value only | It is there and stays the usual way. With a result of its own as well, or two things to change, it needs a record made only for that |
| | | Borrowing with lifetimes, as in Rust | It lets a borrowed place be kept, at the price of marks that agents and people struggle with |
| Mark at the call | `shared` there too | Only in the function | A change that the call does not show is what makes pointers hard to follow |
| Word | `shared` | `change`; `&`, `inout`, `mut` | The owner's choice. A plain word: the function and its caller share the variable |
| Data that several tasks change | The type is called `Locked` | `Shared` | Two meanings of one word, a letter's size apart, would be mixed up. `Locked` says how it keeps tasks apart |
| Things in circles | `Pool` and `Ref` | Counting, with weak references | The author has to find the circle |
| | | A `Map` with ids made by hand | The same idea, slower, and every program makes up its ids |
| After a failure | The old value stands | Half the changes stay | One rule with actions |

## Open Questions & Future Decisions

### Deferred
1. Lending parts of one list to several tasks. `change_each_together` does the common case.
2. A `Ref` that the checker ties to its own pool.
