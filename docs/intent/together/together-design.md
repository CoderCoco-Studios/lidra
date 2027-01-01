---
prefix: TOG
---
# Doing things at once

Status: approved by the owner.

## Context and Design Philosophy

Programs do things at once to use every processor, or to wait for several slow
things together. The usual dangers are two tasks changing one piece of data, and a
task that nobody is watching. Lidra data never changes, so the first cannot
happen. The second cannot either, because a task only exists inside the block that
started it.

One more rule makes this safe to use without much thought: **tasks that only
compute give the same answer, or the same error, as running them one after the
other.**

## Different things at once

```
fn load_page(net: system.Network, id: CustomerId) -> Page fails NetworkError {
  together {
    const customer = try load_customer(net, id)
    const orders = try load_orders(net, id)
  }
  page(customer, orders)
}
```

Each line is a `const` or a call that gives nothing. Each is a task, and they
start together. The block ends when all have, and its names can be used after it.
Inside, a line cannot use another line's name, since that would mean waiting for it. A line sees a `var` from outside as it was
when the block began and cannot give it a new value. `return`, `break` and
`continue` cannot leave the block. `fail` and `try` can.

## The same thing to many

```
const small = photos.map_together(shrink)
const pages = try addresses.map_together(fn(address) { try net.get(address) }, limit: 8)
```

The results are in the order of the list, whichever finished first. `limit` says
how many may run at once, to be gentle with a service. Without it Lidra picks a
number that suits the machine. `each_together` does the same for work that gives
nothing back. Their tasks follow every rule here, in the order of the list.

## When one fails

- Tasks after it in the code are stopped at once.
- Tasks before it carry on computing, because running in order would have reached
  them first. They are stopped as soon as they wait: for a queue, the clock, the
  network, someone typing, or a library in a helper.
- The block gives the error of the earliest task in the code that failed.

So tasks that only compute or read files fail the same way on every run. A bug in a task is treated
the same way, and takes effect only if it is the earliest.

## Stopping

A task can be stopped at each turn of a loop, at each call, and whenever it waits.
Its `with` blocks close and nothing else in it runs. What
the task already did outside the program, such as sending a message, stays done. A
call to a library in a helper is abandoned and the helper replaced. An `unsafe`
library cannot be stopped, so the block waits for it.

A limit on time is a function of the clock, and stops what it was given:

```
const page = try clock.within(limit: 5.seconds, do: fn() { try net.get(address) })
```

It fails with `TooSlow`, as well as with whatever the function can.

## What tasks may share

- **Data**: freely, since it never changes.
- **Access**: yes. What two tasks do to one file, service or terminal happens in
  an order that can differ from run to run, so one of them should own it.
- **A queue**: for handing data over.
- **A locked value**: for the rare case below.

A `Queue<T>` hands data from one task to another while both run:

```
const found: Queue<Finding> = Queue(limit: 100)
together {
  check_all(net, addresses, found)
  const dead = print_all(terminal, found)
}
```

`found.put(item)` waits when the queue holds `limit` items. `for item in found`
waits when it is empty and ends once `found.finish()` has been called and
everything has been taken. Putting after `finish` is a bug. If every task in the
program is waiting on a queue, that is a bug, and the message names the lines they
wait on.

A queue with one task putting and one taking gives the same answer on every run.
When several tasks put into one queue, the order of their items is not fixed.

## When data is too big to copy

One task changing its own data copies nothing, as the
[memory design](../memory/memory-design.md) says. Several can share the work without
copying when each takes a part: `cells = cells.change_each_together(work)` gives each task
its own stretch of the list, changed in place. Both are quicker than any lock.

What is left is several tasks changing any part of one large thing. That is a
`Locked` value, and it must say why:

```
const seen = Locked(start: cells, why: "2 GB, and any task may reach any cell.")
seen.change_at(place: cell, by: fn(count) { count + 1 })
```

- The data can be reached only through it, so forgetting the lock is impossible.
- `change_at` holds one part of a list or map, and `change` the whole. A single number
  is changed without a lock.
- The function given cannot fail, wait or use another `Locked`, so tasks cannot block
  each other for ever.
- `lidra intent` lists each with its reason.

In a trial of small changes in a tight loop, two tasks sharing one lock were at least
8 times slower than one task alone. With more work between changes, four tasks
holding only parts were 2 to 4 times faster than one. [R1]

## What can differ between two runs

Only three things: what access brings in from outside, the order in which
different tasks reach one queue, locked value or outside thing, and whether a time
limit runs out.

## In a test

Tasks take turns in a fixed order: each runs until it finishes or must wait, and
then the next in the code runs. Mock time moves only when no task can go on
without it. A test with tasks is then run in [other orders](../race/race-design.md) too,
the same ones each time.

## In an app

Actions run one at a time, in the order they arrive. An action has no access to anything outside, so it is quick. Slow work
happens before it, in the function that decides which action to run.

## How it runs

Tasks run on the operating system's threads, taken from a pool that grows when
they are waiting. There is no `async`, and a function that waits looks like any
other, so nothing has to be written twice. Hundreds of waiting tasks are fine. Tens
of thousands would need lighter tasks, which can be added later without changing
any program.

WebAssembly has no settled way to start a thread. In a web page the browser suspends a
task that waits, and another goes on, so tasks take turns there and `Queue` works.
In a `.wasm` file for the command line nothing can do that yet: the tasks of a block run one
after the other, in the order of the code. The answer
is the same, and a time limit still works, because it is checked wherever a task
could be stopped. Tasks that share a queue must take turns, so a program that makes a
`Queue` is not built as such a file, and the checker names the line.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Lifetime of a task | Its block | Started and left, as with Go's `go` | A lost task hides its errors and holds on to memory. |
| Waiting | Ordinary calls | `async` and `await` | They split functions into two kinds |
| Which error | The earliest in the code | The first to happen | The same program should fail the same way each time, and the block then means what it would mean in order |
| Earlier tasks after a failure | Finish computing, stop at a wait | Always finish | A task that waits for ever, such as one listening for connections, would hide the failure for ever |
| | | Stop at once | Which error is given would depend on which task was quicker |
| Shared data that changes | An app's state, by actions, and `Locked` with a reason | Plain locks and atomic numbers | Forgetting a plain lock is invisible in the code |
| | | None at all | Data too big to copy, reached at random by several tasks, would be out of reach |
| Sending between tasks | `Queue` | Go's channels with `select` | Waiting on several at once is left out until a program needs it |
| Tests with tasks | A fixed order of turns | Real threads | A test that passes one day and fails the next cannot be trusted or remembered |

## Open Questions & Future Decisions

### Deferred
1. Lighter tasks.
2. Queues in a `.wasm` file for the command line, by threads or by switching between
   tasks, once either settles there.
3. Taking the first answer of several and stopping the rest.

## References

- R1: `docs/trials/shared.c`, four-core Linux machine
