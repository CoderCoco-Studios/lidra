---
title: Operators
summary: Arithmetic, comparison, logic, ranges, else, is and assignment, with their precedence and the checks that keep each line unambiguous.
---

Lidra has a small set of operators. Arithmetic and comparison use the familiar signs. Logic uses the words `and`, `or` and `not`. Two more words do work that other languages give to special signs: `else` supplies a value when one is missing, and `is` tests a value against a pattern.

Several operators from other languages are left out on purpose. Each has a spelled-out replacement, and the checker names it when you type the old form.

## All operators at a glance

| Write | Does |
| --- | --- |
| `+` `-` `*` `/` | Arithmetic. `/` gives a `Decimal` |
| `-n` | Negation |
| `==` `!=` | Equal and not equal, comparing contents all the way down |
| `<` `<=` `>` `>=` | Order, for numbers, text and a few other types |
| `and` `or` `not` | Logic on `Bool` values |
| `a to b`, `a until b` | A range of whole numbers, with and without its last number |
| `found else fallback` | The value inside an `Option`, or the fallback when it is `None` |
| `value is pattern` | Whether a value fits a pattern |
| `=` `+=` `-=` `*=` `/=` | Assignment, as a statement |
| `"Hello, {name}"` | A value inside text |

## Arithmetic

```lidra
module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  const n = 7
  const total = 2 + 3 * 4
  const grouped = (2 + 3) * 4
  const negative = -n + 1
  const share = n / 2
  const left = 10 - 4 - 3
  terminal.print("{total} {grouped} {negative} {share} {left}")
  terminal.print(
    "{n.quotient(2)} {n.remainder(2)} {(-n).remainder(2)} {2.power(10)}",
  )
  const fair = (0 < n and n < 10) or n == 0
  const odd = not (n.remainder(2) == 0)
  terminal.print(if fair and odd { "fair and odd" } else { "not both" })
  terminal.print(if "apple" < "pear" and [1, 2] == [1, 2] {
    "ordered"
  } else {
    "not"
  })
}
```

```console
$ lidra run sums.lid
14 20 -6 3.5 3
3 1 -1 1024
fair and odd
ordered
```

`*` and `/` bind tighter than `+` and `-`, and operators of the same level group from left to right, so `10 - 4 - 3` is `3`.

`/` on two whole numbers gives a `Decimal`: `7 / 2` is `3.5`. Work that other languages do with signs is done with named functions on the number:

| Purpose | Write | Note |
| --- | --- | --- |
| Whole-number division | `7.quotient(2)` gives `3` | Cut toward zero |
| Remainder | `7.remainder(2)` gives `1` | Takes the sign of the left side: `(-7).remainder(2)` is `-1` |
| Power | `2.power(10)` gives `1024` | |
| Bit operations | `a.bit_and(b)`, `a.bit_or(b)`, `a.bit_xor(b)`, `a.bit_not()`, `a.shift_left(n)`, `a.shift_right(n)` | |

:::why
`-7 % 3` is 2 in Python and -1 in C, Java and JavaScript. A word can say which one it means. `quotient` was chosen over `div` because a reader of `div` may expect a decimal point in the answer.
:::

A division whose divisor might be zero can fail with `DivideByZero`, and needs `try` or `match`. A divisor that is a written number other than zero cannot fail. The checker also follows a test you already made: after `count != 0 and`, or in the `else` branch of `if count == 0`, dividing by `count` is known to be safe.

```lidra
fn main(terminal: system.Terminal, settings: system.Settings) {
  const count = settings.words.count
  const few = count != 0 and 10 / count > 2
  const share = if count == 0 { 0 } else { 10 / count }
  terminal.print(if few { "few" } else { "none or many" })
  terminal.print("{share}")
}
```

```console
$ lidra run sums.lid a b
few
5
```

Arithmetic works on numbers, with one family of exceptions: lengths of time and moments. `5.seconds + 2.minutes` is a `Duration`, and a `Duration` can be multiplied by a number. [Time and dates](../library/time.md) lists the sums that are allowed.

`+` never joins text:

```text
sums.lid:5:13: + adds numbers, but got a Text. To join texts, put them in braces
    const b = a + " time"
              ^
  try: "{a} time"
```

### Unary minus

`-` before a value negates it. It binds looser than a dot, so `-n.power(2)` is the negative of `n.power(2)`. Use parentheses for the other reading:

```lidra
fn main(terminal: system.Terminal) {
  const n = 3
  terminal.print("{-n.power(2)} {(-n).power(2)} {2 - -n}")
}
```

```console
$ lidra run sums.lid
-9 9 5
```

## Comparing

`==` and `!=` compare contents, all the way down. Two lists are equal when they hold equal items in the same order, and two records when every field is equal. There is no separate "same object" comparison, because values have no identity.

Both sides must have the same type:

```text
sums.lid:4:21: == compares two of the same type, but this one compares an Int with a Text
    terminal.print(if 1 == "1" { "same" } else { "not" })
                      ^
```

`==` does not accept values that are not data, such as functions, or anything that holds a `Float`. For a `Float`, use `near`:

```lidra
fn main(terminal: system.Terminal) {
  const a: Float = 0.1
  const b: Float = 0.2
  const sum = a + b
  terminal.print(if sum.near(other: 0.3, within: 0.001) {
    "near"
  } else {
    "far"
  })
  terminal.print(if sum > 0.3 { "above" } else { "not above" })
}
```

```console
$ lidra run sums.lid
near
above
```

`<`, `<=`, `>` and `>=` work on two numbers, two texts, two values of one named type made from a number or a text, and the time types. Text is ordered by Unicode code points: the first difference decides, and a shorter text comes before a longer one that starts with it.

```text
sums.lid:4:21: < puts numbers or texts in order, but got a Bool
    terminal.print(if true < false { "same" } else { "not" })
                      ^
```

Comparisons do not chain:

```text
sums.lid:5:27: comparisons do not chain
    terminal.print(if 0 < n < 10 { "in" } else { "out" })
                            ^
  try: 0 < n and n < 10
```

## Logic

`and`, `or` and `not` take `Bool` values and give a `Bool`. Nothing else counts as true or false: there is no truthiness.

```text
sums.lid:5:21: if needs a Bool, but got an Int
    terminal.print(if count { "some" } else { "none" })
                      ^
```

`and` and `or` stop early. When the left side of `and` is false, or the left side of `or` is true, the right side is not worked out.

`and` and `or` have the same precedence, and they cannot stand at one level without parentheses:

```text
sums.lid:5:38: and and or do not mix. Put parentheses around one of them
    terminal.print(if n > 0 and n < 10 or n == 0 { "in" } else { "out" })
                                       ^
```

`not` binds looser than a comparison, so `not a == b` means `not (a == b)`.

:::why
`a && b || c` is read differently by people who remember the precedence and people who do not. Requiring parentheses removes the question. Words were chosen over `&&`, `||` and `!` because one missed `&` changes the meaning in C, and `!` is often overlooked.
:::

## Ranges

`a to b` holds every whole number from `a` up to and including `b`. `a until b` stops one short of `b`. Ranges are used in `for` loops, in patterns and after `in` in tests:

```lidra
fn main(terminal: system.Terminal) {
  const days = 1 to 5
  var sum = 0
  for day in days { sum += day }
  terminal.print("{sum}")
}
```

```console
$ lidra run sums.lid
15
```

`0 until items.count` visits every position of a list. A range has one start and one end, so `1 to 5 to 9` is a problem.

## else for a missing value

`else` takes an `Option` on its left. If it is `Some(value)`, the result is the value, and the right side is not worked out. If it is `None`, the right side is used.

```lidra
error NoName "Nobody is at that position."

fn name_at(names: List<Text>, at: Int) -> Text fails NoName {
  names[at] else fail NoName
}

fn first_or_guest(names: List<Text>, nick: Option<Text>) -> Text {
  nick else names[0] else "guest"
}

fn main(terminal: system.Terminal) {
  const names = ["Ann", "Bo"]
  terminal.print(first_or_guest(names, nick: None))
  terminal.print(first_or_guest(names: [], nick: None))
  terminal.print(first_or_guest(names, nick: Some("Annie")))
  var shown = 0
  for at in 0 until 5 {
    const name = names[at] else break
    terminal.print(name)
    shown += 1
  }
  terminal.print("{shown}")
  match name_at(names, at: 9) {
    name => terminal.print(name)
    NoName as problem => terminal.print(problem.message)
  }
}
```

```console
$ lidra run sums.lid
Ann
guest
Annie
Ann
Bo
2
Nobody is at that position.
```

The right side is either a value of the type inside the `Option`, or a way of leaving:

| Right side | Effect when the left is `None` |
| --- | --- |
| A value | That value is the result |
| Another `Option` followed by `else` | Tried next. Several `else` group from the right |
| `fail SomeError` | The function gives back the error |
| `bug "why"` | The program reports a bug. Use it when `None` should be impossible |
| `return`, `break`, `continue` | Leaves the function, the loop, or this turn of the loop |

`else` binds looser than every other operator, so `stock["tea"] else 0 + 1` means `stock["tea"] else (0 + 1)`. To add to the value, write `(stock["tea"] else 0) + 1`.

The left side must be an `Option`, and the fallback must fit it:

```text
sums.lid:5:18: else gives what to use for None, but name is a Text, which is always there
    terminal.print(name else "guest")
                   ^
```

```text
sums.lid:5:32: this else gives an Int, but the Option holds a Text
    terminal.print(names[0] else 0)
                                 ^
```

:::why
`else` replaces `??` and `?.`. It reads aloud, and it takes `fail` or `return` on its right, which covers the common "use it or leave" case in one line. `?.` was left out because a chain of them hides how many things may be missing.
:::

## is for testing a pattern

`value is pattern` gives `true` when the value fits the pattern. The patterns are the same as in a [`match`](choosing.md#patterns).

```lidra
type Payment = Cash | Card(last4: Text)

fn main(terminal: system.Terminal) {
  const payment = Card("4242")
  const names = ["Ann", "Bo"]
  const by_card = payment is Card(_)
  terminal.print(if by_card { "card" } else { "cash" })
  if payment is Card(last4) and last4 != "0000" {
    terminal.print("ends {last4}")
  }
  if names[1] is Some(second) { terminal.print(second) }
  if names.count is 1 to 3 { terminal.print("a few") }
}
```

```console
$ lidra run sums.lid
card
ends 4242
Bo
a few
```

A pattern after `is` can make names, such as `last4` and `second` above. Those names exist only where the pattern is known to have fit: after an `and` in the same condition, and in the block of that `if` or `while`. For that reason, a pattern that makes a name is allowed only in the condition of an `if` or `while`, alone or joined by `and`. Under `not`, beside `or`, or anywhere else, it is a problem:

```text
sums.lid:7:16: payment is Card(last4) may not fit, so last4 could not be used here. Use it in the condition of an if or while, joined by and
    const card = payment is Card(last4)
                 ^
```

A pattern that makes no name, such as `Card(_)`, can stand anywhere a `Bool` can.

## Assignment

`=` gives a `var`, or a part of one, a new value. The compound forms use the old value:

```lidra
fn main(terminal: system.Terminal) {
  var total = 10.0
  total += 5
  total -= 1
  total *= 2
  total /= 4
  terminal.print("{total}")
}
```

```console
$ lidra run sums.lid
7
```

Assignment is a statement, on a line of its own. It gives no value:

```text
sums.lid:5:16: = changes a value on a line of its own. To compare, use ==
    const b = (a = 3)
                 ^
```

`/=` cannot fail, so its divisor must be one that the checker can see is not zero:

```text
sums.lid:6:12: settings.words.count may be 0 here, and /= cannot fail
    total /= settings.words.count
             ^
  try: total = try total / settings.words.count
```

`lidra check` rewrites `n = n + 1` as `n += 1`, and likewise for `-` and `*`. [Changing data](changing-data.md) covers assignment to fields, positions and keys.

## Words that start an expression

`if`, `match`, `try`, `fail` and `bug` each take everything that follows them, so they stand at the start of an expression. In the middle of one they need parentheses:

```text
sums.lid:5:19: try goes at the start of a value, or in parentheses
    const sum = 1 + try 10 / count
                    ^
```

`if` and `match` are expressions that give the value of the branch that ran:

```lidra
fn main(terminal: system.Terminal) {
  const n = 12
  const size = if n > 9 { "big" } else { "small" }
  const doubled = (if n > 9 { 2 } else { 1 }) * n
  terminal.print("{size} {doubled}")
}
```

```console
$ lidra run sums.lid
big 24
```

`if a { b } else { c }` is Lidra's conditional expression. There is no `a ? b : c`.

## Precedence

From tightest to loosest:

| Level | Operators | Grouping |
| --- | --- | --- |
| 1 | `.` field and call, `( )` call, `[ ]` lookup | Left to right |
| 2 | Unary `-` | |
| 3 | `*` `/` | Left to right |
| 4 | `+` `-` | Left to right |
| 5 | `to` `until` | Do not chain |
| 6 | `==` `!=` `<` `<=` `>` `>=` `is` | Do not chain |
| 7 | `not` | |
| 8 | `and` `or` | Do not mix without parentheses |
| 9 | `else` | Right to left |

Parentheses override the table. The values of a call are worked out from left to right.

## Operators that Lidra does not have

Typing one of these gives a problem that names the Lidra form:

| Elsewhere | In Lidra | The checker says |
| --- | --- | --- |
| `a && b` | `a and b` | `Lidra writes && as and` |
| `a \|\| b` | `a or b` | `Lidra writes \|\| as or` |
| `!a` | `not a` | `Lidra writes ! as not` |
| `a % b` | `a.remainder(b)` | `Lidra writes a % b as a.remainder(b)` |
| `a ** b` | `a.power(b)` | `Lidra writes a ** b as a.power(b)` |
| `n++`, `n--` | `n += 1`, `n -= 1` | `Lidra writes n++ as n += 1` |
| `a ? b : c` | `if a { b } else { c }` | `Lidra writes a ? b : c as if a { b } else { c }` |
| `a ?? b` | `a else b` | `Lidra writes a ?? b as a else b` |
| `a & b`, `a ^ b`, `~a` | `a.bit_and(b)`, `a.bit_xor(b)`, `a.bit_not()` | `Lidra writes a & b as a.bit_and(b)` |
| `a << b`, `a >> b` | `a.shift_left(b)`, `a.shift_right(b)` | `Lidra writes a << b as a.shift_left(b)` |

## See also

- Next: [Choosing: if and match](choosing.md)
- [Changing data](changing-data.md), assignment to parts of a value
- [Errors](errors.md), `try`, `fail` and `bug`
- [Expressions](../reference/expressions.md), the exact rules and grammar
- [Keywords and operators](../reference/keywords.md), every word and sign
- [Numbers](../library/numbers.md), the functions on numbers
