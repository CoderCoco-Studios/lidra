---
prefix: FLOW
---
# Control flow

Status: approved by the owner.

## Context and Design Philosophy

This covers choosing, repeating, leaving early and cleaning up. Each way out of a
block can be seen in the code: `return`, `break`, `continue`, `fail`, `try` or
`bug`.

## Choosing

`if`, `else if` and `else` choose on a `Bool`. `match` chooses on what a value is:

```
fn receipt_line(payment: Payment, today: Date) -> Text {
  match payment {
    Cash => "Paid in cash"
    Card(last4: "0000") => "Test card"
    Transfer(on) if on > today => "Due {on.to_text()}"
    Card(last4) => "Card ending {last4}"
    Transfer | Voucher => "Paid ahead"
  }
}
```

All the patterns:

| Pattern | Fits |
|---|---|
| `_` | Anything, naming nothing |
| `order` | Anything, naming it |
| `0`, `-1`, `"clear"`, `true` | That value |
| `1 to 9`, `0 until 10` | A number in the range |
| `"add {title}"` | A text with these fixed parts, naming what lies between |
| `Cash`, `Card(last4)`, `Some(order)` | One case of a type, or one error |
| `[]`, `[only]`, `[first, ..rest]` | A list by its length; `..rest` names what is left, and `.._` drops it |
| `A \| B` | Either pattern; they name nothing |
| `pattern as name` | The pattern, naming the whole of what fitted |
| `pattern if condition` | The pattern, when the condition also holds. Only in `match` |

**Names and cases.** A name with a small letter is always a new name, and one with
a capital is always a case or an error that exists. Since Lidra fixes which names
have capitals, neither can be taken for the other. A new name may not repeat a name
already in use there.

**Inside a case.** Fields are fitted by name, in any order, and those not needed
are left out. `Card(last4)` names the field `last4`, `Card(last4: digits)` gives it
another name, and `Card(last4: "0000")` fits only that value. A case with one field
needs no field name: `Some(order)`. Patterns go inside one another:
`Some(Card(last4))`.

**In a text.** The fixed parts must come in order. Two `{name}` parts cannot touch.
Each takes as little as it can, and the last takes what is left, so `"{key}={value}"`
splits `a=b=c` into `a` and `b=c`.

**Every value has a branch.** The first branch that fits wins. A `match` must cover
every possible value. Numbers, texts and lists need a last branch that fits
anything, unless a list has both `[]` and `[first, ..rest]`. A branch with a
condition does not count. A branch that can never be reached is an error. So adding
a case to a type points at every `match` that must deal with it. There is no
falling through to the next branch.

**What it costs.** Cases are small numbers inside, so choosing among them is one jump or
a few comparisons, however many there are. Texts are told apart by length and then by
letters, which costs more, so text from outside is best turned into a case once.

After `=>` comes one statement or a block. A branch that does nothing is written
`=> {}`. `if` and `match` give a value when every way through them does. A branch
that leaves gives none and needs none.

**Errors.** A `match` on an expression that can fail has a branch for each error as
well, written as a case: `NoSuchFile`, `NoSuchTask(number)`, `FileError as
problem`. When the expression gives no value, there are only error branches. The
[errors design](../errors/errors-design.md) has the rest.

## Repeating

```
for order in orders { ... }
for position, order in orders { ... }
for name, count in counts { ... }
for n in 1 to 10 { ... }
while left > 0 { ... }
```

`for` goes through a list, map, set, range or queue, or a sequence from the
standard library such as the `characters` of a text. With two names, the first is
the position, from 0, or the key, and the second is the item. The collection is a
value, so changing the variable it came from does not disturb the loop.

Something that can fail part way, such as the lines of a file, has `try` after
`in`, which covers every step:

```
for line in try file.lines() { ... }
```

`while` repeats as long as its condition holds. `break` leaves the nearest loop and `continue` starts its next turn. A
loop gives no value. To leave two loops at once, put them in a function and
`return`.

## Leaving a function

The last line's value is the result. `return` is for leaving earlier. Where the
value would be the result anyway, `return` is an error, so there is one way to
write each:

```
fn first_late(orders: List<Order>, today: Date) -> Option<Order> {
  for order in orders {
    if order.due < today { return Some(order) }
  }
  None
}
```

In a function value, `return` leaves that function value. `fail` leaves with an
error and `try` passes one up.

## A function that calls itself

Repeating is a loop. A function that has to call itself, such as one that walks
nested data, is marked `recursive` and says where it stops:

```
recursive fn worth(sum: Sum) -> Decimal fails DivideByZero
  ends "At a number, which holds no other sum."
{ ... }
```

- Without the mark, a call that leads back to its own function is an error that
  suggests a loop first. Functions that call each other in a circle are all marked.
- Every circle has an `ends` line, on a function with a way through that does not
  call back into the circle. If there is no such way, it is an error.
- When the call to itself is the last thing done, it is compiled as a loop. It uses
  no call space, however often it repeats.
- Otherwise, calls nested too deep are a bug with a message, never a crash, at a
  depth the [memory design](../memory/memory-design.md) fixes.

`lidra intent` lists every `ends` line.

## Cleaning up

Something that must be closed, such as an open file, can be named only by `with`,
which closes it however the block is left: at its end, by `return`, `break` or an
error, when its task is stopped, or by a bug.

```
try with source = files.open(name), copy = files.create("{name}.numbered") {
  for position, line in try source.lines() {
    try copy.write_line("{position + 1} {line}")
  }
}
```

The last one opened is closed first. Closing can fail too, for example when a disk
is full, so a `with` counts as a call that can fail with what its opening and
closing can. An error from the block wins over one from closing. A `with` gives the
value of its block.

`open` gives a `Reader` and `create` a `Writer`. Such a value can be handed to a
function. It cannot be kept in a `const`, a record or a list. A function may give one back as its result, and is then itself called
only at the head of a `with`. Using it after its block is a bug.

## When something should be impossible

`bug "why"` stops as any bug does: an action is abandoned, and a program without
an app ends. It can stand wherever a value is expected.

```
const newest = orders.last() else bug "The checkout never sends an empty list."
```

It is for mistakes in the program, never for bad input, which is an error the
caller can handle. `lidra intent` lists every one with its reason.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Leaving early | `return`, never where the value is the result anyway | No `return`; `return` everywhere | Without it, a search needs a changing variable and a flag. At the end it would be a second way to say the same |
| New name or case | Told apart by the first letter | A mark on new names | The checker already fixes capitals, so a misspelt case is an unknown name and never a silent catch-all |
| Fields in a pattern | By name | By position | A pattern keeps its meaning when a field is added or moved |
| Calling itself | Marked, with its end stated | Allowed anywhere; never | An unmarked one is easy to miss and may not stop. Nested data cannot be walked without it |
| Cleaning up | `with` | `defer`, `finally`, closing when no longer used | Forgetting is impossible, the lifetime is visible as a block, and closing can report an error |

## Open Questions & Future Decisions

### Deferred
1. A program's own type in a `for`. It gives a list until a real program shows
   that is too slow.
2. Patterns for records. Fields are read with a dot today.
