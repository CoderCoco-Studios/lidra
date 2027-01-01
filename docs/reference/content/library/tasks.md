---
title: Queue, Locked, Pool and Ref
summary: The library types for tasks and linked data: Queue hands items between tasks, Locked holds a value that several tasks change, Pool and Ref let things point at each other.
---

This page is the reference for four types of the standard library. `Queue` and `Locked` are what tasks may share besides plain data. `Pool` and `Ref` are how things point at each other without pointers.

It lists every function with its signature. How to split work into tasks with `together` and `map_together`, and when to reach for each of these types, is taught in [Doing things at once](../guide/at-once.md) and [Pools and references](../guide/pointers.md). The rules of the language for tasks are in [Tasks and shared values](../reference/concurrency.md).

None of these types needs an access.

## How to read the signatures

Signatures are shown as the library declares them in `core.lid`. `fn Queue<T>.put(item: T)` is a method of a value: `queue.put(item)`. `fn Pool..place` with two dots is a function of the type itself: `Pool.place(...)`. A signature without parentheses, such as `fn Queue<T>.waiting -> Int`, is read without them.

The three makers are declared as `make_queue`, `make_locked` and `make_pool`. You call them by the type's name: `Queue(limit: 10)`, `Locked(start: 0, why: "...")` and `Pool()`.

## Summary

| Type | Is | Made with | Functions |
| --- | --- | --- | --- |
| [`Queue<T>`](#queue) | A line of items from one task to another | `Queue(limit: 10)` | `put`, `finish`, `waiting`, and `for item in queue` |
| [`Locked<T>`](#locked) | One value that several tasks change | `Locked(start: 0, why: "...")` | `value`, `change`, `change_at` |
| [`Pool<T>`](#pool) | Things of one type that can point at each other | `Pool()` | `Pool.place`, `remove`, `count`, `pool[ref]`, and `for ref, item in pool` |
| [`Ref<T>`](#ref) | What points at one thing in a pool | `Pool.place(...)` only | `==` |

## Where it runs

| Type | Native | Web page | `.wasm` for the command line | Phone |
| --- | --- | --- | --- | --- |
| `Queue` | Yes | Yes | No | Yes |
| `Locked`, `Pool`, `Ref` | Yes | Yes | Yes | Yes |

In a native program, tasks run on the system's threads. In a web page they take turns. In a `.wasm` file for the command line the tasks of a block run one after another, so a queue would never be read, and the tool refuses to build a program that makes one (`TOG-052`). `lidra check` names the line:

```console
$ lidra check handing.lid
OK: 1 module, 7 functions, 4 tests (4 run)
native: yes. page: no, it has no Screen. wasm: no, it has a Queue (handing.lid:71) and 1 more.
```

The examples are fragments of the programs `handing.lid` and `stations.lid`.

## Queue

```lidra
export type Queue<T: Data> native
```

A `Queue<T>` hands items of type `T` from one task to another while both run. Items come out in the order they went in. `T` must be data: a queue cannot carry an access, a function or another queue.

A queue is shared by the tasks that are given it. It is not data itself, so it cannot be compared or written as JSON.

A queue with one task putting and one taking gives the same items in the same order on every run (`TOG-034`). When several tasks put into one queue, the order of their items is not fixed.

### Making a Queue

```lidra
fn make_queue<T: Data>(limit: Int) -> Queue<T>
```

Gives an empty queue that holds at most `limit` items. It is called as `Queue(limit: 10)`. The place must say what the queue carries, usually on the name:

```lidra
const found: Queue<Int> = Queue(limit: 2)
```

The limit must be given: `Queue()` is refused with `Queue needs 1 value, but got 0`.

### Queue.put

```lidra
fn Queue<T>.put(item: T)
```

Puts an item at the end of the queue. It waits while the queue holds as many items as its limit, until another task takes one (`TOG-030`).

It cannot fail. Putting after `finish` is a bug:

```console
$ lidra run after_finish.lid
1
after_finish.lid:8:3: found.put(2) comes after this queue was finished
  module AfterFinish: Show a put after finish.
```

### Queue.finish

```lidra
fn Queue<T>.finish()
```

Says that nothing more will be put. A `for` over the queue ends once `finish` has been called and every item has been taken. Without it, the taking task waits for ever.

### Queue.waiting

```lidra
fn Queue<T>.waiting -> Int
```

Gives how many items are in the queue now. Read without parentheses. While other tasks run, the number can be out of date as soon as it is read.

```lidra
const waiting: Queue<Text> = Queue(limit: 5)
waiting.put("a")
waiting.put("b")
terminal.print("{waiting.waiting}")
```

```text
2
```

### Taking items: for

`for item in queue { ... }` takes items in the order they were put. It waits while the queue is empty, and ends once `finish` has been called and nothing is left (`TOG-031`). Taking cannot fail, so the `for` needs no `try`.

```lidra
fn squares(numbers: List<Int>, into: Queue<Int>) {
  for number in numbers { into.put(number * number) }
  into.finish()
}

fn sum(of: Queue<Int>) -> Int {
  var total = 0
  for item in of { total += item }
  total
}

fn sum_of_squares(numbers: List<Int>) -> Int {
  const found: Queue<Int> = Queue(limit: 2)
  together {
    squares(numbers, into: found)
    const total = sum(of: found)
  }
  total
}
test sum_of_squares([1, 2, 3, 4]) == 30
```

```lidra
terminal.print("{sum_of_squares([1, 2, 3, 4])}")
```

```text
30
```

If every task of the program is waiting on a queue, none can go on. That is a bug, and the message names the line each task waits on (`TOG-033`):

```console
$ lidra run stuck.lid
stuck.lid:6:3: every task is waiting on a queue, so none can go on
  waiting at stuck.lid:6:3: found.put(2)
  module Stuck: Show a program in which every task waits on a queue.
```

:::why
A queue is the only way to send between tasks. Waiting on several queues at once, as with Go's `select`, is left out until a program needs it.
:::

## Locked

```lidra
export type Locked<T: Data> native
```

A `Locked<T>` holds one value of type `T` that several tasks change. The value can be reached only through it, so forgetting the lock is impossible. `T` must be data.

Most programs need none. Tasks share plain data freely, since data never changes, and a list is changed in pieces with `change_each_together`. A `Locked` is for what is left: several tasks changing any part of one large thing. That is why each one must say why it exists.

A `Locked` is different from [`shared`](../guide/changing-data.md), which lends a variable to one function for one call and never reaches another task.

### Making a Locked

```lidra
fn make_locked<T: Data>(start: T, why: Text) -> Locked<T>
```

Gives a locked value that starts as `start`. It is called as `Locked(start: 0, why: "...")`.

`why` is a fixed text that says why this data must be shared. It cannot be left out or be empty (`TOG-035`), and `lidra intent` lists every `Locked` with its line and its reason:

```console
$ lidra intent handing.lid
module Handing: Show a Queue and a Locked value shared by tasks.
shared on line 25: Every task counts its own words here.
shared on line 35: Any task may count for any drink.
shared on line 51: Any task may mark any cell.
```

```text
no_reason.lid:4:16: this Locked does not say why its data must be shared
no_reason.lid:5:16: Locked needs a value for why
```

:::why
Plain locks and atomic numbers were not chosen, because forgetting a plain lock is invisible in the code. Having nothing at all would put data too big to copy, reached at random by several tasks, out of reach.
:::

### Locked.value

```lidra
fn Locked<T>.value -> T
```

Gives the value as it was between two changes, never in the middle of one (`TOG-044`). Read without parentheses.

### Locked.change

```lidra
fn Locked<T>.change(by: fn(T) -> T)
```

Changes the whole value: `by` is given the value and gives the new one. When several tasks change one `Locked` at once, every change is applied exactly once, each to the result of another or to the start (`TOG-036`).

The function given only computes. It cannot fail, take an access, or use a queue or another `Locked`, so tasks cannot block each other for ever (`TOG-038`). The checker refuses one that does:

```text
no_reason.lid:6:15: change takes a function that cannot fail, but this one can fail with DivideByZero
no_reason.lid:7:15: a change only computes, and this one uses terminal, a system.Terminal
```

```lidra
fn counted(words: List<Text>) -> Int {
  const hits = Locked(start: 0, why: "Every task counts its own words here.")
  const done = words.map_together(fn(word) {
    hits.change(fn(count) { count + word.characters.count })
    word
  })
  hits.value + done.count - words.count
}
test counted(["tea", "milk", "rye"]) == 10
```

### Locked.change_at on a list

```lidra
fn Locked<List<T>>.change_at(place: Int, by: fn(T) -> T)
```

Changes one item of a locked list: `by` is given the item at `place` and gives the new one. It holds only that part of the list, so another task can change a part held apart from it without waiting (`TOG-037`).

The same limits hold for `by` as in `change`. A place that the list does not have is a bug:

```console
$ lidra run no_place.lid
no_place.lid:5:3: cells.change_at(place: 3 + settings.words.count, by: fn(count) { count + 1 }) has nothing to change, because the list has 3 items
  module NoPlace: Show a change at a place that is not there.
```

```lidra
fn marks(places: List<Int>) -> List<Int> {
  const cells = Locked(start: [0, 0, 0], why: "Any task may mark any cell.")
  const seen = places.map_together(fn(place) {
    cells.change_at(
      place,
      by: fn(count) { count + 1 },
    )
    place
  })
  if seen.count == places.count { cells.value } else { [] }
}
test marks([0, 2, 2, 1, 2]) == [1, 1, 3]
```

### Locked.change_at on a map

```lidra
fn Locked<Map<K, V>>.change_at(place: K, by: fn(V) -> V)
```

Changes the value of one key of a locked map: `by` is given the value at the key `place` and gives the new one.

```lidra
fn tally(votes: List<Text>) -> Map<Text, Int> {
  const all = Locked(
    start: ["tea": 0, "milk": 0],
    why: "Any task may count for any drink.",
  )
  const seen = votes.map_together(fn(vote) {
    all.change_at(
      place: vote,
      by: fn(count) { count + 1 },
    )
    vote
  })
  if seen.count == votes.count { all.value } else { [:] }
}
test tally(["tea", "milk", "tea"]) == ["tea": 2, "milk": 1]
```

```console
$ lidra test handing.lid
OK: 1 module, 7 functions, 4 tests (4 run)
```

In a test, tasks take turns in a fixed order, and a test with tasks is then run in other orders too, the same ones each time. [Race tests](../testing/race-tests.md) describes that.

## Pool

```lidra
export type Pool<T> {
  count: Int
  items: List<Option<T>>
  links: List<Joint>
  first: Int
  last: Int
  free: Int
}
```

A `Pool<T>` holds things of one type that can point at each other, such as stations on a map or the nodes of a graph. Each thing in it is found by a [`Ref`](#ref). Of the fields, only `count` is meant to be read. The others are how the pool keeps its order and its free places.

A pool is an ordinary value: it is changed through a `var`, handed to functions, and lent with `shared`. A pool of data is data. It can be an app's state, compared with `==`, and written as [JSON](json.md), from which it reads back with every `Ref` finding what it found before (`PTR-026`).

| Code | Does |
| --- | --- |
| `Pool()` | An empty pool |
| `Pool.place(item:, into: shared pool)` | Puts an item in, and gives its `Ref` |
| `pool[ref]` | An `Option<T>`: the item, or `None` after it was removed |
| `pool[ref] = item`, `pool[ref].field = value` | Changes that item alone. Where it was removed, a bug |
| `pool.remove(ref)` | A pool without that item |
| `pool.count` | How many items there are |
| `for ref, item in pool { ... }` | Each item with its `Ref`, in the order they were placed |

The examples use a line of stations:

```lidra
type Station {
  name: Text
  next: List<Ref<Station>>
}

fn line() -> Pool<Station> {
  var stations: Pool<Station> = Pool()
  const north = Pool.place(
    item: Station(name: "North", next: []),
    into: shared stations,
  )
  const south = Pool.place(
    item: Station(name: "South", next: [north]),
    into: shared stations,
  )
  stations[north] = Station(name: "North", next: [south])
  stations
}
test line().count == 2
```

North and South point at each other. Circles are harmless: a `Ref` holds nothing in memory, and the things in a pool are freed with the pool (`PTR-027`).

:::why
A pointer to anything, as in C or Go, allows using freed memory and changes that a call does not show. A `Ref` reaches nothing without its pool, so a function's inputs still show what it can read and change.
:::

### Making a Pool

```lidra
fn make_pool<T>() -> Pool<T>
```

Gives an empty pool. It is called as `Pool()`, and the place says what the pool holds: `var stations: Pool<Station> = Pool()`.

### Pool..place

```lidra
fn Pool..place<T>(item: T, shared into: Pool<T>) -> Ref<T>
```

Puts an item in a pool and gives the [`Ref`](#ref) that finds it. The pool is lent with `shared`, so the call says `shared` too: `into: shared stations`. Without it the checker says `Pool.place may change into, so the call says shared too`.

The place of a removed item is used again, and the new `Ref` differs from every `Ref` that was given for that place before.

### Pool.remove

```lidra
fn Pool<T>.remove(ref: Ref<T>) -> Pool<T>
```

Gives a pool without that item, and the same pool where the item is not there. As with every value, the pool itself does not change: write `stations = stations.remove(north)`.

After that, `pool[ref]` gives `None` for the `Ref` of the removed item and for every copy of it. Giving it a new value is a bug:

```console
$ lidra run removed.lid
removed.lid:9:3: stations[north] has nothing to change, because what this Ref points at was removed
  module Removed: Show a change to something that was removed from its pool.
```

### Pool.count

```lidra
count: Int
```

A field of the pool: how many items it holds.

### Finding, changing and going through

`pool[ref]` gives an `Option`, because the item may have been removed. Finding is a check and one step into a list, with no search.

```lidra
fn names(stations: Pool<Station>) -> List<Text> {
  var all: List<Text> = []
  for _, station in stations { all = all.add(station.name) }
  all
}
test names(line()) == ["North", "South"]

fn after(stations: Pool<Station>, name: Text) -> List<Text> {
  var found: List<Text> = []
  for _, station in stations {
    if station.name != name { continue }
    for ref in station.next {
      if stations[ref] is Some(other) { found = found.add(other.name) }
    }
  }
  found
}
test after(stations: line(), name: "South") == ["North"]
```

The whole program changes a station, writes the pool as JSON, reads it back, removes a station and places a new one:

```lidra
fn run(terminal: system.Terminal) fails BadJson {
  var stations = line()
  terminal.print(names(stations).join(", "))
  terminal.print(after(stations, name: "North").join(", "))
  var first: List<Ref<Station>> = []
  for ref, _ in stations { first = first.add(ref) }
  const north = first[0] else bug "The line has two stations."
  const south = first[1] else bug "The line has two stations."
  if north != south { terminal.print("two different refs") }
  stations[north].name = "Northgate"
  terminal.print(names(stations).join(", "))
  const text = Json.write(stations)
  terminal.print(text)
  const back: Pool<Station> = try Json.read(text)
  if back[north] is Some(station) {
    terminal.print("read back: {station.name}")
  }
  stations = stations.remove(north)
  terminal.print("{stations.count}")
  if stations[north] is None { terminal.print("North is gone") }
  terminal.print(after(stations, name: "South").join(", "))
  const east = Pool.place(
    item: Station(name: "East", next: [south]),
    into: shared stations,
  )
  if east != north and stations[north] is None {
    terminal.print("the old ref still finds nothing")
  }
  terminal.print(names(stations).join(", "))
  stations = stations.remove(north)
  terminal.print("{stations.count}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadJson as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run stations.lid
North, South
South
two different refs
Northgate, South
{"count":2,"items":[{"name":"Northgate","next":[{"place":1,"turn":1}]},{"name":"South","next":[{"place":0,"turn":1}]}],"links":[{"turn":1,"before":-1,"after":1},{"turn":1,"before":0,"after":-1}],"first":0,"last":1,"free":-1}
read back: Northgate
1
North is gone

the old ref still finds nothing
South, East
2
```

After North is removed, South's `next` still holds its `Ref`, which finds `None`, so the list of stations after South is empty. East takes the place that North had, and the old `Ref` to North still finds nothing.

## Ref

```lidra
export type Ref<T> {
  place: Int
  turn: Int
}
```

A `Ref<T>` points at one thing in a `Pool<T>`. It is a small piece of data, a position and a number of use, and holds nothing in memory. It can be kept anywhere, given to anyone, compared with `==`, and written as JSON. Two that point at the same thing are equal (`PTR-025`).

Three rules:

- **Only `Pool.place` makes one.** `Ref(place: 0, turn: 1)` is refused: `only Pool.place makes a Ref`.
- **A `Ref` alone reaches nothing.** The pool is needed as well, so a function that is given only a `Ref` can pass it on or compare it.
- **An old `Ref` never finds a stranger.** The place of a removed thing is used again, but the `Ref` holds which use it meant, so it finds `None`.

The checker refuses a `Ref` to one type on a pool of another (`PTR-028`):

```text
made_ref.lid:17:15: a Pool<Station> is looked up by a Ref<Station>, but this gives a Ref<Train>
```

:::warning
Not caught: a `Ref` used on another pool of the same type. It finds that pool's thing at that place, or `None`. Keep a `Ref` with the pool it came from.
:::

A `Map` is still the choice where things have a name of their own, such as an order number.

## See also

- [Doing things at once](../guide/at-once.md): `together`, `map_together`, and when to use a queue
- [Pools and references](../guide/pointers.md): `shared`, pools and what replaces pointers
- [Tasks and shared values](../reference/concurrency.md): the rules of the language for tasks
- [Race tests](../testing/race-tests.md): trying the orders in which tasks can run
- [Clock, random, environment and the rest](system.md): `clock.wait` and `clock.within`
- [Memory](../guide/memory.md): why circles in a pool cannot leak
