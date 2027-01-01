# Doing things at once specs

Design: [together-design.md](together-design.md). "Reject" means report a problem
and not run the program. All are in phase 3, apart from TOG-051 to TOG-053, which
are in phase 7.

## Tasks

- [x] **TOG-001**: When a `together` block runs, the program shall start each of its lines as a task, and go on past the block only when every task has ended.
- [x] **TOG-002**: The checker shall let a name made by a `const` line of a `together` block be used after the block.
- [x] **TOG-003**: If a line of a `together` block is neither a `const` nor a call that gives nothing, then the checker shall reject it.
- [x] **TOG-004**: If a line of a `together` block uses a name that another line of the block makes, then the checker shall reject it.
- [x] **TOG-005**: If a line of a `together` block gives a new value to a `var` from outside it, then the checker shall reject it. A line that reads one shall see the value it had when the block began.
- [x] **TOG-006**: If `return`, `break` or `continue` would leave a `together` block, then the checker shall reject it.
- [x] **TOG-007**: `list.map_together(work)` shall give the results in the order of the list.
- [x] **TOG-008**: Where `limit` is given to `map_together` or `each_together`, the program shall run at most that many of its tasks at once.

## When one fails

- [x] **TOG-010**: When a task gives back an error, the program shall stop every task of the same block that comes after it in the code, or in the list for `map_together` and `each_together`.
- [x] **TOG-011**: When a task gives back an error, each task of the same block that comes before it shall carry on, and shall be stopped when it next waits for a queue, the clock, the network, typed input or a library in a helper, or at once if it is waiting for one then.
- [x] **TOG-012**: When one or more tasks of a block have given back an error and all have ended, the block shall give back the error of the one that comes first in the code.
- [x] **TOG-013**: The program shall treat a bug in a task as TOG-010 to TOG-012 treat an error, and act on the bug only if its task comes first among those that failed.
- [x] **TOG-014**: Where no task of a block waits for anything, the block shall give the same values, or give back the same error, as running its tasks one after the other in the order of the code.

## Stopping

- [x] **TOG-020**: The program shall stop a task that is to be stopped at its next turn of a loop, its next call, or its next wait, whichever comes first.
- [x] **TOG-021**: When a task is stopped, the program shall close what its open `with` blocks named and run nothing else of it.
- [x] **TOG-022**: When a task is stopped during a call to a library in a helper, the program shall abandon the call and replace the helper.
- [x] **TOG-023**: While a task to be stopped is inside a call to an `unsafe` library, its block shall wait for that call to return.
- [x] **TOG-026**: When a task is to be stopped, the program shall stop in the same way every task of the blocks that task has started.
- [x] **TOG-024**: When the work given to `clock.within(limit, work)` ends within the limit, the call shall give its value or give back its error.
- [x] **TOG-025**: When the limit passes first, the program shall stop the work and the call shall fail with `TooSlow`.

## Queues

- [x] **TOG-030**: `queue.put(item)` shall wait while the queue holds as many items as its `limit`.
- [x] **TOG-031**: `for item in queue` shall take items in the order they were put, wait while the queue is empty, and end once `finish` has been called and every item has been taken.
- [x] **TOG-032**: If `put` is called on a queue after `finish`, then the program shall treat it as a bug.
- [x] **TOG-033**: If every task of the program is waiting on a queue and no block has a task that gave back an error, then the program shall treat it as a bug and name the line each task waits on.
- [x] **TOG-034**: Where one task puts into a queue and one task takes from it, and neither waits for anything else, the taking task shall get the same items in the same order on every run.

## Locked values

- [x] **TOG-035**: If a `Locked` is made without a reason, or with an empty one, then the checker shall reject it. `lidra intent` shall list each with its line and reason.
- [x] **TOG-036**: When several tasks change one `Locked` value at once, the program shall apply every change exactly once, each to the result of another or to the start.
- [x] **TOG-037**: While one task runs `change_at` on one part of a `Locked` list or map, another shall be able to run it on a part held apart from it without waiting.
- [x] **TOG-038**: If the function given to `change` or `change_at` can fail, takes access, or uses a queue or another `Locked`, then the checker shall reject it.
- [x] **TOG-039**: When a task is to be stopped inside a `change` or `change_at`, the program shall finish that change first.
- [x] **TOG-044**: `Locked.value` shall give the value as it was between two changes, never in the middle of one.
- [x] **TOG-043**: `change_each_together` shall change a list that nothing else holds in place, copying none of its items.
- [x] **TOG-045**: When several tasks use one `system.Terminal`, `system.Files`, `Reader` or `Writer` at once, the program shall do each call whole, as if one came after another.

## Tests and apps

- [x] **TOG-040**: In the first order that a test tries, the program shall run one task at a time: each until it ends or must wait, and then the first task in the order of the code that can run.
- [x] **TOG-041**: In a test, mock time shall move only when no task can go on until it does, and then to the earliest time any of them waits for.
- [x] **TOG-042**: An app shall run its actions one at a time, in the order they arrive.

## How it runs

- [x] **TOG-050**: In a native program outside tests, tasks shall run on separate threads, so that a task that waits does not hold up another.
- [x] **TOG-051**: In a program built with `--wasm`, the tasks of a block shall run one after the other in the order of the code.
- [x] **TOG-052**: If a program that makes a `Queue` is built with `--wasm`, then the tool shall refuse and name the line that makes it.
- [x] **TOG-046**: The words of a program's texts shall never change which parts of Lidra's own C are put in the program.
- [x] **TOG-053**: In a WebAssembly program, `clock.within` shall test its limit at every point where a task can be stopped.
