---
title: Evaluation, errors and bugs
summary: What a running Lidra program does: the order of evaluation, how values are copied and compared, how exact numbers are, how errors are given back, and what a bug does.
---

This page specifies the behavior of a running program that the grammar and the checker's
rules do not settle: in what order things are worked out, when two values are equal, what
numbers hold, and the two ways in which code can stop early. An **error** is an outcome
that a function lists and its caller must deal with. A **bug** is something that should be
impossible, and ends the work it happens in.

## Order of evaluation

Lidra works expressions out in the order they are written.

- The statements of a block run from the first to the last.
- The arguments of a call are worked out from left to right, before the call is made
  (`LANG-035`). The value a function is called on is worked out before its arguments.
- The operands of an operator are worked out from left to right. Precedence decides how
  operators group, not the order in which their operands are worked out: in
  `a() + b() * c()`, `a()` runs first.
- The items of a list, the keys and values of a map, and the values in the braces of a
  text are worked out from left to right.
- `and` does not work out its right side when its left side is `false`. `or` does not when
  its left side is `true` (`EXPR-014`).
- `else` does not work out its right side when its left side holds a value
  (`EXPR-030`).
- An `if` works out its condition, then one of its blocks. A `match` works out its subject
  once, then the condition and body of one branch.
- A `for` works out its collection once, before the first turn. A `while` works out its
  condition before each turn.
- In an assignment, the right side is worked out before the target is changed.
- A parameter's value to use when none is given is known while building, so it has no
  place in the order.

```lidra
module Order "Show the order in which values are worked out."

fn say(terminal: system.Terminal, what: Text, n: Int) -> Int {
  terminal.print(what)
  n
}

fn add(a: Int, b: Int, c: Int) -> Int { a + b + c }

fn main(terminal: system.Terminal) {
  const total = add(
    a: say(terminal, what: "first value", n: 1),
    b: say(terminal, what: "second value", n: 2),
    c: say(terminal, what: "third value", n: 3),
  )
  const sum = say(terminal, what: "left", n: 1) + say(terminal, what: "middle", n: 2) * say(terminal, what: "right", n: 3)
  const items = [say(terminal, what: "item 0", n: 1), say(terminal, what: "item 1", n: 2)]
  const short = false and say(terminal, what: "never printed", n: 1) == 1
  const there = Some(1) else say(terminal, what: "never printed", n: 1)
  terminal.print("{total} {sum} {items.count} {there}")
  if not short { terminal.print("done") }
}
```

```console
$ lidra run order.lid
first value
second value
third value
left
middle
right
item 0
item 1
6 7 2 1
done
```

A `together` block is the one construct that does not run in the order written. See
[Tasks and shared values](../reference/concurrency.md).

### Constants of a file

A `const` declared outside a function is worked out while the program is built, and the
built program does not work it out again (`LANG-054`). The order in which a file declares
its constants and functions does not matter. If working one out stops with an error, the
build fails with that error (`LANG-055`).

```lidra
module Table "Show a constant that cannot be worked out."

const sizes = [3, 2, 1]

const share = 10.quotient(sizes.count - 3)

fn main(terminal: system.Terminal) { terminal.print("{share}") }
```

```console
$ lidra run table.lid
table.lid:5:7: share cannot be worked out: Can't divide by 0.
  const share = 10.quotient(sizes.count - 3)
        ^
  module Table: Show a constant that cannot be worked out.
```

## Values and copies

Every value in Lidra behaves as its own copy. Giving a value to a name, to a parameter, to
a field or to a collection never ties the two together: a later change to one does not
change the other (`LANG-053`). No function of the standard library changes the value it is
called on (`VAL-003`).

The program does not copy data to achieve this unless a change could otherwise be seen.
Handing a large list to a function costs the same as handing over a number. See
[Memory](../guide/memory.md).

Two constructs let a change reach beyond its own name, and both are written out at the
place of the change:

- A `shared` argument lends a variable to one call. The function may give it a new value.
  If the function gives back an error, the variable is what it was before the call.
- An action changes the app's state. If it gives back an error or meets a bug, the state
  is what it was before the action.

```lidra
module Basket "Show that a failed call changes nothing."

error Full(limit: Int) "The basket holds only {limit} things."

fn add(shared items: List<Text>, item: Text) fails Full {
  items = items.add(item)
  if items.count > 2 { fail Full(2) }
}

fn main(terminal: system.Terminal) {
  var basket = ["tea"]
  match add(items: shared basket, item: "milk") {
    Full as problem => terminal.print(problem.message)
  }
  terminal.print("{basket.count} after the first call")
  match add(items: shared basket, item: "cake") {
    Full as problem => terminal.print("{problem.message} Limit: {problem.limit}.")
  }
  terminal.print("{basket.count} after the second call")
}
```

```console
$ lidra run basket.lid
2 after the first call
The basket holds only 2 things. Limit: 2.
2 after the second call
```

The second call added `cake` before it failed, and the basket still holds two things.

## Equality

`==` gives `true` when both sides have the same contents, all the way down (`EXPR-050`).
There is no test for whether two values are the same object, because every value behaves
as its own copy.

| Type | Equal when |
| --- | --- |
| `Int`, `Decimal` and the sized whole numbers | They are the same number. `1 == 1.0`, and `0.50 == 0.5` |
| `Float`, `Float32` | Not compared with `==`. Use `near` |
| `Bool` | Both are `true` or both `false` |
| `Text` | They hold the same characters, character for character |
| A record | Every field is equal |
| A choice type, `Option` | They are the same case, and every value the case holds is equal |
| A type made of another | The values inside are equal |
| `List` | They have the same length, and equal items at each position |
| `Map` | They have the same keys, with equal values. The order the keys were added does not count |
| `Set` | They hold the same items, in any order |
| `Action` | They name the same action with equal values (`LANG-042`) |
| A function, a `View`, a range, an access | Not compared: these are not data |

Ordering with `<` and the others is defined for numbers, texts, types made of one of
those, and the time types. Texts are ordered by Unicode code point: the first difference
decides, and a text comes before a longer one that starts with it (`EXPR-053`). An
uppercase Latin letter therefore comes before every lowercase one.

```lidra
module Same "Show when two values are equal."

type Point {
  x: Int
  y: Int
}

type Shape = Dot | Box(side: Int)

fn main(terminal: system.Terminal) {
  var copy = [1, 2]
  const first = copy
  copy[0] = 9
  if first == [1, 2] and copy == [9, 2] { terminal.print("a copy is its own value") }
  if Point(x: 1, y: 2) == Point(x: 1, y: 2) { terminal.print("records with equal fields") }
  if Box(2) != Box(3) and Dot != Box(0) { terminal.print("cases differ by case and by value") }
  if 1 == 1.0 and 0.50 == 0.5 { terminal.print("numbers by value") }
  if ["a": 1, "b": 2] == ["b": 2, "a": 1] { terminal.print("maps whatever the order") }
  if Set([1, 2]) == Set([2, 1]) { terminal.print("sets whatever the order") }
  if [1, 2] != [2, 1] { terminal.print("lists in order") }
  if "a" < "b" and "a" < "ab" and "Z" < "a" { terminal.print("texts by code point") }
}
```

```console
$ lidra run same.lid
a copy is its own value
records with equal fields
cases differ by case and by value
numbers by value
maps whatever the order
sets whatever the order
lists in order
texts by code point
```

## Numbers

| Type | Holds | Exact |
| --- | --- | --- |
| `Int` | Whole numbers from -9,223,372,036,854,775,808 to 9,223,372,036,854,775,807 | Yes |
| `Int8` to `Int64`, `UInt8` to `UInt64` | Whole numbers of that many bits | Yes |
| `Decimal` | Decimal numbers of up to 34 digits | Yes, until a result needs more than 34 digits |
| `Float`, `Float32` | IEEE 754 numbers of 64 and 32 bits (`TYPE-009`) | No |

### Whole numbers

`+`, `-` and `*` on `Int` give the exact result. A result that an `Int` cannot hold is a
bug: the program does not wrap around and does not carry on with a wrong number
(`TYPE-004`). The same holds for a `UInt64` result below zero or too large
(`TYPE-014`).

```lidra
module Sums "Show a sum that is too big."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const most = 9_223_372_036_854_775_807
  terminal.print("{most}")
  const more = most + settings.words.count
  terminal.print("{more}")
}
```

```console
$ lidra run sums.lid one
9223372036854775807
sums.lid:6:16: most + settings.words.count is too big for an Int
  module Sums: Show a sum that is too big.
```

Where a sum too big is something the program expects and wants to handle, the library
functions `plus`, `minus` and `times` do the same sums and fail with the error `TooBig`
instead (`ERR-024`).

```lidra
module Sums "Show a sum that says it can be too big."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const most = 9_223_372_036_854_775_807
  match most.plus(settings.words.count) {
    sum => terminal.print("{sum}")
    TooBig as problem => terminal.print("Caught: {problem.message}")
  }
}
```

```console
$ lidra run sums.lid one
Caught: That number is too big, or too small, for where it goes.
```

Sums of the small whole-number types give an `Int`, so they cannot overflow their own
size (`TYPE-010`). Storing a number in a smaller type is always written out: `UInt8(n)`
fails with `TooBig` when the number does not fit (`ERR-021`), and `n.clamp()` stores the
nearest value the type holds (`TYPE-012`). A literal that does not fit is refused while
checking.

:::why
Overflow as a listed error would put `TooBig` after `fails` on every function that adds,
and bury the errors that matter. Carrying on with a wrapped number is wrong without saying
so. A bug stops the work at the line of the sum.
:::

### Decimal

`Decimal` adds, subtracts and multiplies exactly while the result fits in 34 digits
(`TYPE-006`). A result that needs more digits is rounded to the nearest 34-digit number,
with a tie going to the even digit (`TYPE-007`). Division is the usual place where this
happens. A result too large for a `Decimal` to hold is a bug.

`0.1 + 0.2` is exactly `0.3`. `1 / 3` is `0.3333333333333333333333333333333333`, with 34
threes, and `2 / 3 * 3` is `2`, because the product is rounded back to 34 digits.

A `Decimal` written into a text has no exponent and no zeros at the end of its decimal
places (`APP-051`). `to_text(places:)` writes a fixed number of places.

### Float

`Float` is quick and not exact. `Float(0.1) + Float(0.2)` is `0.30000000000000004`.
Dividing a `Float` by zero gives infinity or NaN, and no `Float` operation fails or is a
bug. Because rounding makes equal-looking results differ, `==` is not defined for `Float`.

### Division

`/` on two whole numbers gives a `Decimal`: `10 / 4` is `2.5` (`TYPE-008`).
`quotient` gives the whole-number quotient cut toward zero, and `remainder` the remainder
with the sign of the number divided, so `(-7).quotient(2)` is `-3` and
`(-7).remainder(2)` is `-1` (`EXPR-018`).

Dividing an `Int` or a `Decimal` by zero is an error, `DivideByZero`, not a bug, because
the divisor usually comes from someone's input. The checker requires the code to deal
with it wherever it cannot see that the divisor is not zero (`ERR-020`).

```lidra
module Numbers "Show how exact numbers are."

fn main(terminal: system.Terminal) {
  terminal.print("{0.1 + 0.2}")
  terminal.print("{Float(0.1) + Float(0.2)}")
  terminal.print("{1 / 3}")
  terminal.print("{2 / 3 * 3}")
  terminal.print("{10 / 4}")
  terminal.print("{7.quotient(2)} {(-7).quotient(2)} {(-7).remainder(2)}")
  terminal.print("{Float(1) / Float(0)}")
  terminal.print("{9_223_372_036_854_775_807}")
}
```

```console
$ lidra run numbers.lid
0.3
0.30000000000000004
0.3333333333333333333333333333333333
2
2.5
3 -3 -1
Infinity
9223372036854775807
```

## Errors

An error is a value of an error type, declared with `error` (see
[Declarations](../reference/declarations.md)). It has the fields it was declared with and
`message`, its words with its values filled in (`ERR-011`).

### How an error is given back

A function that can fail ends in one of two ways: it gives its result, or it gives back
one of the errors listed after its `fails`. Nothing is thrown, and no error passes through
a function that does not list it (`ERR-002`).

1. `fail Error(values)` ends the function at once and gives back that error
   (`ERR-001`).
2. A call under `try` that gives back an error ends the calling function at once, which
   gives back the same error (`ERR-005`). The rest of the expression, and of the function,
   is not worked out.
3. A `match` on the call runs the branch for the error. The function goes on, and the
   error goes no further unless the branch fails with it again.

Operations of the language that can fail behave like calls that can fail: dividing by a
value that may be zero (`DivideByZero`), making a value of a type that has rules (the
rule's error), and going through something with `for ... in try`.

On the way out, every `with` block that is left closes what it named, the last opened
first (`FLOW-051`). A `shared` variable lent to the failing function and the state changed
by a failing action are put back as described above.

### Where an error ends up

An error travels up through each `try` until something deals with it.

| It reaches | What happens |
| --- | --- |
| A `match` with a branch for it | The branch runs |
| `main` | Nothing: `main` lists no errors, so the checker asks for a `match` there (`ACCESS-006`) |
| A test that does not expect it | The test fails and shows the error's words (`ERR-008`) |
| A test with `fails Error` | The test passes |
| An action run by `terminal.run` | The program prints the error's words, leaves the state unchanged and reads the next line (`APP-031`) |
| An action run by `screen.run` | The state and every view's memory stay as they were, and the screen shows the error's words in a notice (`VIEW-051`) |
| A task of a `together` block | The block gives back the error of the failing task that comes first in the code (`TOG-012`) |
| The build, from a `const` of a file | The build fails with the error (`LANG-055`) |

```lidra
module Days "Show an error that main ends the program for."

error BadDay(day: Int) "Day {day} is not in the week."

fn name(day: Int) -> Text fails BadDay {
  const names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
  names[day - 1] else fail BadDay(day)
}

fn run(terminal: system.Terminal) fails BadDay {
  terminal.print(try name(1))
  terminal.print(try name(9))
  terminal.print("never printed")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadDay as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run days.lid
Mon
Day 9 is not in the week.
```

The last line goes to standard error, and the exit code is 1, because `main` says so with `system.exit`.

### When an action fails

An action works on the state as it was when it began. If it gives back an error, the
state is what it was before the action, including every change the action made before it
failed (`ERR-010`, `APP-011`). There is no half-applied action. What runs the action
reports the error as the table above says, and the app carries on with the next action.

Where `screen.run` or `terminal.run` was given a `save` function and saving fails, the
action counts as failed and its change is undone in the same way (`STR-046`, `VIEW-051`).

## Bugs

A bug is a state of the program that its author said, or the language says, cannot
happen. A bug is not an error: no function lists it, nothing can `match` on it, and `try`
does not pass it on.

These are bugs:

- A `bug "why"` expression that is reached (`FLOW-060`).
- A sum too big for its type (`TYPE-004`).
- Giving a value to a position that a list does not have.
- More than 10,000 calls of `recursive` functions inside one another.
- Using a value that a `with` named after its block has ended (`FLOW-057`).
- Putting an item into a `Queue` after `finish`, and every task waiting on a queue for
  ever (`TOG-032`, `TOG-033`).
- Two turns of one `for` in a view that give equal keys (`VIEW-032`).
- A library function used outside what it is defined for, where its description says so:
  for example `pieces(of: 0)`, or the square root of a negative `Decimal`.

What a bug does depends on where it happens.

| Where | What happens |
| --- | --- |
| In a program, outside an action | The program reports the line and its goal on standard error and ends with exit code 101 (`ERR-023`) |
| In an action | The action is abandoned and the state is what it was before. The program reports the line and goal, and carries on with the next action (`ERR-022`) |
| In a view, an action or `jobs` under `screen.run` | The same, and the screen says in a notice that the press did nothing (`VIEW-052`) |
| In a test | The test fails as stopped before it finished, and shows the bug |
| In a task of a `together` block | It is treated as an error of that task is: later tasks are stopped, and the bug takes effect only if its task is the first that failed (`TOG-013`) |

Every `with` block that a bug leaves closes what it named (`FLOW-051`).

```lidra
module Week "Show what a bug does."

fn first(days: List<Text>) -> Text { days.first() else bug "A week is never empty, but this one has {days.count} days." }

fn main(terminal: system.Terminal) {
  terminal.print("start")
  terminal.print(first([]))
  terminal.print("never printed")
}
```

```console
$ lidra run week.lid
start
week.lid:3:56: A week is never empty, but this one has 0 days.
  module Week: Show what a bug does.
```

The report goes to standard error and the exit code is 1. It names the line of the `bug`,
its reason, and the goal of the file it is in, so that whoever reads it knows what the
code was for.

:::why
An error is for what can go wrong in a correct program: a missing file, a wrong input. A
bug is for what can only happen if the program is wrong. Keeping them apart keeps `fails`
lists short and honest, and lets an app survive a bug by dropping the one action that met
it.
:::

## Calls that go deep

Each call uses call space until it returns. A function marked `recursive` that calls
itself more than 10,000 calls deep is stopped with a bug that names it.

When a function's call to itself is the last thing it does, with no `with` block open, the
program runs it as a loop, and it uses no more call space however often it repeats
(`FLOW-046`). The same holds for `recursive` functions that call each other as their last
step.

```lidra
module Depth "Show how deep calls can go."

recursive fn deep(n: Int) -> Int
  ends "At zero."
{
  if n == 0 { 0 } else { 1 + deep(n - 1) }
}

recursive fn count(n: Int, so_far: Int) -> Int
  ends "At zero."
{
  if n == 0 { so_far } else { count(n: n - 1, so_far: so_far + 1) }
}

fn main(terminal: system.Terminal) {
  terminal.print("{count(n: 50_000_000, so_far: 0)}")
  terminal.print("{deep(50_000_000)}")
}
```

```console
$ lidra run depth.lid
50000000
depth.lid:3:14: deep calls itself more than 10,000 calls deep. Use a loop
  module Depth: Show how deep calls can go.
```

`count` ends with its call to itself and runs fifty million turns. `deep` adds 1 after its
call returns, so each call must wait for the next.

## Running out of memory

A program that needs more memory than it can get says so on standard error and ends with
a non-zero exit code (`LANG-036`). It does not carry on in an undefined state.

## How a program ends

| Ending | Exit code | Standard error |
| --- | --- | --- |
| `main` reaches its end | 0 | |
| The typed input of `terminal.run` ends | 0 (`APP-034`) | |
| `system.exit(code)` runs, in any function | The code, 0 to 125 | |
| `system.exit(code, saying: words)` runs | The code, 0 to 125 | The words |
| A bug outside an action | 101 | The line, the reason and the goal |
| Out of memory | Not 0 | A message |

## Ending the program early

`system.exit(code)` ends the whole program at once, from any function (`ACCESS-007`). With `saying:`, its words go to standard error first.

- What is open is closed first, in the order that a `with` closes it.
- A task of a `together` block that exits stops the other tasks. If an earlier task has failed or exited, that one counts.
- The codes 0 to 125 can be used. 101 is also the code that a bug ends with, so a program does best to leave it alone.
- An action, a view, a rule, a fixed value and a starting value cannot exit. A job of an app can (`ACCESS-014`).

Every function that can end the program lists the codes after `exits`: see [The exits clause](declarations.md#the-exits-clause).

## See also

- [Expressions](../reference/expressions.md)
- [Tasks and shared values](../reference/concurrency.md)
- [Apps, actions and views](../reference/apps-and-views.md)
- [Errors](../guide/errors.md)
- [Numbers](../library/numbers.md)
- [Memory](../guide/memory.md)
