---
prefix: MEM
---
# Memory

Status: approved by the owner.

## Context and Design Philosophy

Lidra code says nothing about memory. There is nothing to free, no pointer, no
borrowing rules and no pause while a collector runs. This design says how the
compiler does that, and what it costs.

## How memory is freed

Every text, list, map, record and function value too big to pass directly carries
a count of how many places hold it. The compiler works out where each value is used
for the last time and lowers the count there. At zero, the memory is freed at once.
Freeing a long chain, such as a deep tree, takes no call space however deep it is.

## Why nothing is left behind

Counting is known for one weakness: things that point at each other in a circle
are never freed. Lidra cannot make a circle, because a value is built only from
values that already exist and never changes afterwards. Each construct that might
break this is closed:

| Construct | Why it cannot close a circle |
|---|---|
| Record, case, list, map | Built from finished values, and fixed from then on |
| `var` and state | A place that holds a value, not a value; nothing can point at it |
| Changing in place | Done only when nothing else holds the value, so it cannot be put inside itself |
| Function value | Keeps copies of fixed values only. It cannot use a `var` or its own name; a function that calls itself is a named `fn`, which is code and has no count |
| Record of functions | A record like any other |
| `View` | Built from finished values, and a function in one keeps only data |
| `Queue`, `Locked` | Change, but hold only data, and a queue, locked value or function is not data |
| App, view | Their states hold only data |

One case stays open: a function given to another language's library, which that
library keeps. It is listed below.

## Why values are not slow

"Every change gives a new value" sounds like copying a whole list to add one item.
The count prevents that. When a value's only holder is about to let it go, nobody
could notice it changing, so it is changed in place:

| Code | What happens |
|---|---|
| `basket = basket.add(line)` | Changed in place |
| `order.note = None`, where nothing else holds `order` | Changed in place |
| `const before = basket`, then `basket = basket.add(line)` | One copy, since `before` must stay as it was. The next change is in place again |
| Giving a list to a function | No copy; the count goes up |
| Starting an action | No copy; the state is copied only where the action changes it |

This is the method published as Perceus and used by the Koka language. Its authors
report it competitive with leading collectors. [R1]

`Bool` and numbers have no count and are copied directly. A list of
numbers holds them side by side, as the
[types design](../types/types-design.md) says.

## Between tasks

Counts are changed by one thread, which is quick. When a value is given to another
task, it is marked as shared, and from then on its count changes in a way that is
safe between threads. Only that value pays the higher cost. Koka does the same.
[R2] A shared value is still changed in place when one task alone holds it.

## Going too deep, or running out

Lidra counts how deep calls are nested and treats a depth past its limit as a bug,
with a message that suggests a loop. The limit is a number of calls, the same on
every system and as WebAssembly, so a program cannot work on one and stop on
another. A function that calls itself as its last step is a loop and
adds nothing to the depth, and neither does the last step of a `recursive`
function that calls another of its circle. Each task has its own count. The limit is 10,000. Running out of
memory is a bug too. Neither is ever a crash.

## Things outside memory

Files and connections are closed by `with`, not by counting, because closing them
can fail and somebody should hear of it. A handle to a thing in another language's
library lets go of it when the count reaches zero.

## What it costs

- Counting takes some time at each use that the compiler cannot prove away.
- Work that is cut short, by a bug in an action or by stopping a task, does not give
  back the memory it held at that moment. Its files and connections are closed.
- Freeing a very large structure happens all at once, where its last use is.
- A value held in two places is copied on its first change.
- Every call that could nest without limit pays for the depth count.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Freeing | Counting, placed by the compiler | A collector that pauses | Memory use is lower and steadier, and a collector would have to be built for C and WebAssembly alike |
| | | Ownership and borrowing, as in Rust | It is the quickest, but every function must state it. Agents and people both struggle with it |
| | | Freed by hand | The largest source of security holes in C |
| Circles | Impossible | Weak references | They leave the author to find the circle. A graph is written as a map from an id to its neighbors |
| A `var` in a function value | Not allowed | Shared with the function that made it | It would be a changing place that values can hold: the way circles and data races begin |
| Depth limit | A count of calls | Whatever space the system gives | The space differs by system, so the same program would stop at different depths |

## Open Questions & Future Decisions

### Deferred
1. A smaller mode for devices with very little memory.
2. A function given to another language's library can hold a handle to something
   that holds the function. Both stay until the helper ends or the library lets go
   ([imports](../imports/imports-design.md)).
3. Showing the lines where a value is copied inside a loop.

## References

- R1: https://www.microsoft.com/en-us/research/publication/perceus-garbage-free-reference-counting-with-reuse-2/
- R2: https://www.microsoft.com/en-us/research/uploads/prod/2020/11/perceus-tr-v4.pdf (section 2.7.2)
