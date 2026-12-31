---
title: Numbers
summary: Int, Decimal, Float and the smaller number types: exactness, division, overflow, conversion, reading, writing as text, and every function with its signature.
---

Lidra has three number types for everyday work and eight smaller ones for saving space. Two principles govern all of them. A number is exact unless the code picks a type that is not. And a number that does not fit is never wrapped round or carried on wrong: the program stops, or the code handles an error.

The number types are basic types. Their names cannot be reused by a program, and nothing on this page needs an import.

A line that starts with `test` on this page states a fact that `lidra test` proved. [Standard library overview](index.md#how-to-read-these-pages) explains the two forms of example.

## The number types

| Type | Holds | Written | Exact |
| --- | --- | --- | --- |
| `Int` | Whole numbers from -9,223,372,036,854,775,808 to 9,223,372,036,854,775,807 (64 bits) | `42` | Yes |
| `Decimal` | Decimal numbers of up to 34 digits (the limits of IEEE 754 decimal128) | `0.1` | Yes, up to 34 digits |
| `Float` | IEEE 754 64-bit binary numbers | `Float(0.1)` | No |
| `Int8`, `Int16`, `Int32` | Whole numbers in 1, 2 and 4 bytes | `const n: Int8 = 5` | Yes |
| `UInt8`, `UInt16`, `UInt32`, `UInt64` | Whole numbers from zero up, in 1, 2, 4 and 8 bytes | `const n: UInt8 = 5` | Yes |
| `Float32` | IEEE 754 32-bit binary numbers, about 7 digits | `const n: Float32 = 0.5` | No |

Use `Int` for counting, `Decimal` for amounts that people read, such as money, and `Float` for science, graphics and speed. The smaller types save space where there are many values: a list or a record keeps each at its real size. For a single value, `Int` and `Float` stay the first choice.

```lidra
goal Exact "Show which number types are exact."

module Exact for Exact

fn main(terminal: Terminal) {
  const tenth = 0.1
  const fifth = 0.2
  const approximate = Float(0.1) + Float(0.2)
  const third = 1 / 3
  terminal.print("Decimal: 0.1 + 0.2 = {tenth + fifth}")
  terminal.print("Float:   0.1 + 0.2 = {approximate}")
  terminal.print(
    "7 / 2 = {7 / 2}, 7.quotient(2) = {7.quotient(2)}, 7.remainder(2) = {7.remainder(2)}",
  )
  terminal.print("1 / 3 = {third}")
  terminal.print("2.50 * 3 = {2.50 * 3}")
}
```

```console
$ lidra run exact.lid
Decimal: 0.1 + 0.2 = 0.3
Float:   0.1 + 0.2 = 0.30000000000000004
7 / 2 = 3.5, 7.quotient(2) = 3, 7.remainder(2) = 1
1 / 3 = 0.3333333333333333333333333333333333
2.50 * 3 = 7.5
```

:::why
A number written with a point is a `Decimal` so that sums of written amounts have no surprises. `Float` is there for speed, and the code must ask for it by name.
:::

## Summary

| Group | Names |
| --- | --- |
| [Operators](#arithmetic) | `+`, `-`, `*`, `/`, unary `-`, `+=`, `-=`, `*=`, `/=`, `==`, `!=`, `<`, `<=`, `>`, `>=` |
| [Conversion](#converting-between-number-types) | `Int(n)`, `Decimal(n)`, `Float(n)`, `Int8(n)` and the other type names, `clamp`, `whole` |
| [Reading text](#reading-a-number-from-text) | `Int(text)`, `Decimal(text)`, `Int.read` |
| [Writing text](#writing-a-number-as-text) | Braces in a text, `to_text` |
| [`Int`](#functions-of-int) | `quotient`, `remainder`, `power`, `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `shift_left`, `shift_right`, `plus`, `minus`, `times`, `size`, `within`, `to_text`, `Int.read` |
| [`Decimal`](#functions-of-decimal) | `quotient`, `remainder`, `round`, `floor`, `ceiling`, `whole`, `size`, `within`, `sqrt`, `plus`, `minus`, `times`, `to_text`, `milliseconds`, `seconds`, `minutes`, `hours` |
| [`Float`](#functions-of-float) | `round`, `floor`, `ceiling`, `whole`, `size`, `within`, `sqrt`, `sin`, `cos`, `tan`, `exp`, `log`, `Float.angle`, `near`, `to_text` |
| [Any ordered type](#least-and-most) | `least`, `most` |
| [Errors](#errors) | `DivideByZero`, `NotANumber`, `TooBig` |

## Writing numbers in code

| Written | Type | Value |
| --- | --- | --- |
| `42`, `1_000_000` | `Int` | `_` may stand between digits |
| `0x1F`, `0b1010` | `Int` | Hexadecimal and binary |
| `0.1`, `2.50` | `Decimal` | |
| `1.5e3`, `2e-3` | `Decimal` | 1500 and 0.002 |

A literal takes the number type that its place expects. So `const level: UInt8 = 5` makes a `UInt8`, `Float(1) / 3` divides by a `Float`, and `total * 2` works for a `Decimal` total. Where nothing expects a type, a whole number is an `Int` and a number with a point or an exponent is a `Decimal` (`TYPE-001`, `TYPE-002`). A literal that does not fit its type is refused by the checker:

```console
$ lidra check wrong_fit.lid
wrong_fit.lid:6:24: 300 is too big for a UInt8
    const level: UInt8 = 300
                         ^
  goal WrongFit: Show a mistake that the checker refuses.
```

A `Decimal` literal of more than 34 digits is refused with `a Decimal holds up to 34 digits`. [Lexical structure](../reference/lexical-structure.md) gives the grammar of number literals.

## Arithmetic

`+`, `-` and `*` work between two numbers of the same type, and give that type, with one exception: the small whole-number types give an `Int`. [Operators](../guide/operators.md) and [Expressions](../reference/expressions.md) give precedence and grouping. Lidra has no `%`, `**`, `++`, `&`, `|`, `^`, `<<` or `>>` operators. Each is a named function on this page, and the checker names it when one of those signs is used:

```console
$ lidra check wrong_percent.lid
wrong_percent.lid:6:18: Lidra writes a % b as a.remainder(b)
    const left = 7 % 2
                   ^
  goal WrongPercent: Show a mistake that the checker refuses.
```

### Mixing types

When two different number types meet, one widens by itself only where nothing can be lost (`TYPE-003`):

| From | Widens to |
| --- | --- |
| `Int8`, `Int16`, `Int32`, `UInt8`, `UInt16`, `UInt32` | `Int` |
| Any whole-number type | `Decimal` |
| `Float32` | `Float` |

So a `Decimal` price times an `Int` quantity works. Every other mix needs a conversion in the code. In particular, `Float` never mixes with `Int` or `Decimal`, because one side would lose its exactness without the code saying so:

```console
$ lidra check wrong_mix.lid
wrong_mix.lid:8:20: * cannot mix a Float and a Decimal. Convert one, such as Float(price)
    terminal.print("{ratio * price}")
                     ^
  goal WrongMix: Show a mistake that the checker refuses.
```

### Division

`/` between two whole numbers gives a `Decimal`, so `7 / 2` is `3.5` and nothing is cut off (`TYPE-008`). For the whole part use [`quotient`](#intquotient), and for what is left over use [`remainder`](#intremainder).

```lidra
test 7 / 2 == 3.5
test 6 / 3 == 2
test 1 / 8 == 0.125
test 2 / 3 == 0.6666666666666666666666666666666667
```

Dividing an `Int` or a `Decimal` by zero is an error, `DivideByZero`, and the checker makes the code deal with it. `/`, `quotient` and `remainder` can fail unless the checker can see that the divisor is not zero: a number written in the code, or a value that the code has tested against zero (`ERR-020`).

```console
$ lidra check wrong_divide.lid
wrong_divide.lid:5:51: bill / people can fail with DivideByZero, and share does not list it
  fn share(bill: Decimal, people: Int) -> Decimal { bill / people }
                                                    ^
  goal WrongDivide: Show a division that the checker refuses.
```

There are two ways to satisfy it. The first is to pass the error on with `try`, or handle it with `match`:

```lidra
goal Share "Split a bill between the people at a table."

module Share for Share

fn share(bill: Decimal, people: Int) -> Decimal fails DivideByZero {
  const each = try bill / people
  each.round(2)
}
test share(bill: 100, people: 3) == 33.33
test share(bill: 100, people: 0) fails DivideByZero

fn main(terminal: Terminal) {
  for people in [4, 3, 0] {
    const line = match share(bill: 100, people) {
      each => "{people} people pay {each.to_text(places: 2)} each."
      DivideByZero as problem => "{people} people: {problem.message}"
    }
    terminal.print(line)
  }
}
```

```console
$ lidra run share.lid
4 people pay 25.00 each.
3 people pay 33.33 each.
0 people: Can't divide by 0.
```

The second is to test the divisor first. After the test the division cannot fail, and needs no `try`:

```lidra
fn share(bill: Decimal, people: Int) -> Decimal {
  if people == 0 { return bill }
  bill / people
}
test share(bill: 100, people: 4) == 25
test share(bill: 100, people: 0) == 100
```

Dividing a `Float` follows IEEE 754 and never fails: it gives `Infinity`, `-Infinity` or `NaN`.

:::why
Division by zero is an error to handle, not a bug, because the zero usually comes from someone's input and the check is short. Overflow is a bug, because listing it on every sum would bury the errors that matter.
:::

### When a number does not fit

If the result of `+`, `-` or `*` on `Int` or `Decimal` is too big to hold, that is a bug. A bug is a mistake in the program, not something to handle: the program reports the line and its goal, and ends with exit status 1. Inside an app's action, the action is abandoned and the app carries on. [Evaluation, errors and bugs](../reference/evaluation.md) defines this.

```lidra
goal Overflow "Show what happens when a number is too big for an Int."

module Overflow for Overflow

fn doubled(times: Int) -> Int {
  var n = 1
  for _ in 0 until times { n *= 2 }
  n
}

fn main(terminal: Terminal) {
  terminal.print("{doubled(62)}")
  terminal.print("{doubled(64)}")
}
```

```console
$ lidra run overflow.lid
4611686018427387904
overflow.lid:7:28: n *= 2 is too big for an Int
  goal Overflow: Show what happens when a number is too big for an Int.
```

Where a number that is too big is expected, because it comes from outside the program, use `plus`, `minus` and `times`. They fail with `TooBig`, which the code handles like any error:

```lidra
goal Careful "Handle a number that is too big for an Int."

module Careful for Careful

fn doubled(times: Int) -> Int fails TooBig {
  var n = 1
  for _ in 0 until times { n = try n.times(2) }
  n
}
test doubled(10) == 1024
test doubled(64) fails TooBig

fn main(terminal: Terminal) {
  for times in [62, 64] {
    const line = match doubled(times) {
      n => "{n.to_text(grouped: true)}"
      TooBig as problem => problem.message
    }
    terminal.print(line)
  }
}
```

```console
$ lidra run careful.lid
4,611,686,018,427,387,904
That number is too big, or too small, for where it goes.
```

What each type does at its limits:

| Type | When a result does not fit |
| --- | --- |
| `Int` | A bug: `n * 2 is too big for an Int` |
| `Int8` to `Int32`, `UInt8` to `UInt32` | Cannot happen in a sum, because the sum is an `Int`. Storing it back is a [conversion](#converting-between-number-types) |
| `UInt64` | A bug when the result is too big or below zero: `u - v is too big for a UInt64, or below zero` |
| `Decimal` | A result that needs more than 34 digits is rounded to the nearest 34, a half going to the even digit (`TYPE-007`). A result beyond 10 to the power 6144 is a bug: `is too big for a Decimal`. A result closer to zero than the smallest `Decimal` is 0 |
| `Float`, `Float32` | IEEE 754: `Infinity`, `-Infinity`, or a rounded value |

### Small number types

Adding, subtracting or multiplying `Int8`, `Int16`, `Int32`, `UInt8`, `UInt16` or `UInt32` values gives an `Int`, so two `UInt8` values of 200 add to 400 and not to 144 (`TYPE-010`). `UInt64` and `Float32` calculate in their own type.

Storing the result back in the small type is written out. `UInt8(n)` fails with `TooBig` when the number does not fit. `n.clamp()` stores the nearest value that the type holds.

```lidra
goal Small "Show how the small number types calculate and store."

module Small for Small

fn brighter(level: UInt8, by: UInt8) -> UInt8 { (level + by).clamp() }
test brighter(level: 200, by: 100) == 255

fn exact(level: UInt8, by: UInt8) -> UInt8 fails TooBig {
  try UInt8(level + by)
}
test exact(level: 200, by: 100) fails TooBig
test exact(level: 200, by: 50) == 250

fn main(terminal: Terminal) {
  const level: UInt8 = 200
  const more: UInt8 = 100
  const sum = level + more
  terminal.print("200 + 100 as an Int: {sum}")
  terminal.print("Clamped to a UInt8: {brighter(level, by: more)}")
  const stored = match exact(level, by: more) {
    n => "{n}"
    TooBig as problem => problem.message
  }
  terminal.print("Made into a UInt8: {stored}")
  const pixels: List<UInt8> = [255, 128, 0]
  terminal.print("Sum of a List<UInt8>: {pixels.sum()}")
}
```

```console
$ lidra run small.lid
200 + 100 as an Int: 300
Clamped to a UInt8: 255
Made into a UInt8: That number is too big, or too small, for where it goes.
Sum of a List<UInt8>: 383
```

Storing a sum in a small type without making it into that type is refused:

```console
$ lidra check wrong_store.lid
wrong_store.lid:7:23: more holds a UInt8, but this gives an Int
    const more: UInt8 = level + 1
                        ^
  try: try UInt8(level + 1)
  goal WrongStore: Show a mistake that the checker refuses.
```

:::why
Adding two bytes is a common way to overflow by accident. Giving the sum as an `Int` and checking where it is stored puts the check at the one place where a value can be lost.
:::

## Comparing numbers

`==` and `!=` compare two numbers by value. A `Decimal` has one value however it was written, so `2.50 == 2.5`. `<`, `<=`, `>` and `>=` order them. Two different number types compare after widening, as in arithmetic. A `Float` compares only with a `Float`. Comparisons do not chain: `1 < n < 5` is refused, with the hint to write `1 < n and n < 5`.

```lidra
test 2.50 == 2.5
test 1 == 1.0
test 2 < 2.5
```

`Float` has `<` but no `==`. Two sums that should be equal rarely are in binary, so the checker refuses `==` and points to [`near`](#floatnear):

```console
$ lidra check wrong_equal.lid
wrong_equal.lid:7:6: == cannot compare a Float, because two sums that should be equal rarely are. Use near
    if ratio == Float(0.3) { terminal.print("Equal.") }
       ^
  try: a.near(other: b, within: 0.001)
  goal WrongEqual: Show a mistake that the checker refuses.
```

For the same reason a `Float` is not `Equal` and not `Ordered`: it cannot be a map's key, a set's item, or sorted with `sorted()`. [Bool, Option and comparison](bool-and-option.md#equal-and-ordered) explains these promises.

## Converting between number types

A number type's name, called with one number, converts to that type.

| Call | Takes | Result |
| --- | --- | --- |
| `Int(n)` | Any whole-number type | An `Int`. From `UInt64` it fails with `TooBig` when the number does not fit |
| `Int8(n)`, `Int16(n)`, `Int32(n)`, `UInt8(n)`, `UInt16(n)`, `UInt32(n)`, `UInt64(n)` | Any whole-number type | That type, or fails with `TooBig` when the number does not fit (`ERR-021`) |
| `n.clamp()` | Any whole-number type | The nearest value of the whole-number type that its place expects. Never fails (`TYPE-012`) |
| `Decimal(n)` | Any whole-number type | A `Decimal`. Always exact |
| `Float(n)` | Any number type | A `Float`, the nearest one. A `Decimal` beyond a `Float`'s range becomes `Infinity` |
| `Float32(n)` | Any number type | A `Float32`, the nearest one |
| `n.whole()` | `Decimal`, `Float` | An `Int`, with what follows the point dropped, or fails with `TooBig` |

A literal in such a call takes the type directly: `Float(0.1)` is the `Float` nearest to 0.1, and `UInt8(300)` is refused by the checker.

`Int(n)` does not take a `Decimal` or a `Float`, because it would have to choose how to round. The checker names the function that says it:

```console
$ lidra check wrong_whole.lid
wrong_whole.lid:7:24: Int needs a Text or a whole number, but got a Decimal
    terminal.print("{Int(price)}")
                         ^
  try: price.whole()
  goal WrongWhole: Show a mistake that the checker refuses.
```

To round another way first, call `round(0)`, `floor()` or `ceiling()` and then `whole()`.

No call converts a `Float` to a `Decimal` directly, because most `Float` values have no short decimal form. Write the `Float` as text with the places that matter, and read that: `Decimal(ratio.to_text(places: 4))`, which can fail with `NotANumber` for `Infinity` and `NaN`.

`clamp` needs a place that says which type to clamp to:

```console
$ lidra check wrong_clamp.lid
wrong_clamp.lid:6:17: nothing here says which type to clamp to. Give the name a type, such as const level: UInt8 = n.clamp()
    const level = 300.clamp()
                  ^
  goal WrongClamp: Show a mistake that the checker refuses.
```

A named type made from a number, such as `type Price: Decimal`, is made with `Price(2.50)` and gives its number back with `.value`. Two values of one such type compare with `<` and `==`. Arithmetic and the functions on this page work on the number inside.

```lidra
test Price(2.50).value * 2 == 5
test Price(1) < Price(2)
```

## Reading a number from text

`Int(text)` and `Decimal(text)` read a number that a person or a file wrote. Both fail with `NotANumber`, whose message quotes the text.

| Text | `Int(text)` | `Decimal(text)` |
| --- | --- | --- |
| `"42"`, `"-5"` | The number | The number |
| `" 5 "` | 5: spaces and tabs at the ends are ignored | 5 |
| `"2.50"`, `".5"`, `"5."` | `NotANumber` | The number |
| `"+5"`, `"1_000"`, `"0x10"` | `NotANumber` | `NotANumber` |
| `"1e3"`, `"1,5"` | `NotANumber` | `NotANumber` |
| `""`, `"12abc"` | `NotANumber` | `NotANumber` |
| A number too big for the type | `NotANumber` | `NotANumber` |

A line end is not ignored: `Int("5\n")` fails, so call [`trimmed`](text.md#trimmed) first on a line that may still have its end. The forms of Lidra's own number literals, such as `_`, `0x` and an exponent, are for code, and are not read from text. For another base use [`Int.read`](#intread). To read a `Float`, read a `Decimal` and convert it: `Float(try Decimal(text))`.

```lidra
goal Typed "Read numbers that someone typed."

module Typed for Typed

fn total(typed: List<Text>) -> Decimal fails NotANumber {
  var sum = 0.0
  for text in typed { sum += try Decimal(text) }
  sum
}
test total(["1.50", " 2 ", "-0.5"]) == 3
test total(["1.50", "two"]) fails NotANumber("two")

fn main(terminal: Terminal) {
  for typed in [["1.50", " 2 ", "-0.5"], ["1.50", "two"]] {
    const line = match total(typed) {
      sum => "The total is {sum.to_text(places: 2)}."
      NotANumber as problem => problem.message
    }
    terminal.print(line)
  }
}
```

```console
$ lidra run typed.lid
The total is 3.00.
"two" is not a number.
```

```lidra
test Int("42") == 42
test Int(" -5 ") == -5
test Int("+5") fails NotANumber("+5")
test Int("4.0") fails NotANumber("4.0")
test Int("1_000") fails NotANumber("1_000")
test Int("") fails NotANumber("")
test Int(" 12abc ") fails NotANumber("12abc")
test Int("9223372036854775808") fails NotANumber("9223372036854775808")

test Decimal("2.50") == 2.5
test Decimal(" -5 ") == -5
test Decimal(".5") == 0.5
test Decimal("5.") == 5
test Decimal("1e3") fails NotANumber("1e3")
test Decimal("1,5") fails NotANumber("1,5")
test Decimal("") fails NotANumber("")
```

## Writing a number as text

A number in the braces of a text is written in its shortest exact form. `to_text` gives the other forms.

| Type | In braces | `to_text` takes |
| --- | --- | --- |
| `Int` and the small whole-number types | Digits, with `-` when below zero | `places`, `grouped`, `base`, all optional |
| `Decimal`, `UInt64` | Digits without zeros at the end: `2.50` is written `2.5`. Never an exponent | `places`, which must be given, and `grouped` |
| `Float`, `Float32` | The shortest digits that read back as the same value; an exponent for very large values; `Infinity`, `-Infinity`, `NaN` | `places`, which must be given, and `grouped` |

```lidra
goal Written "Show the forms in which a number is written as text."

module Written for Written

fn main(terminal: Terminal) {
  const count = 1234567
  const price = 1234.5
  const ratio = Float(2) / Float(3)
  terminal.print(
    "{count} | {count.to_text(grouped: true)} | {count.to_text(base: 16)} | {count.to_text(places: 2, grouped: true)}",
  )
  terminal.print(
    "{price} | {price.to_text(places: 2)} | {price.to_text(places: 2, grouped: true)} | {price.to_text(places: 0)}",
  )
  terminal.print("{ratio} | {ratio.to_text(places: 3)}")
  const id = 42.to_text().padded(to: 6, with: "0")
  terminal.print(id)
}
```

```console
$ lidra run written.lid
1234567 | 1,234,567 | 12d687 | 1,234,567.00
1234.5 | 1234.50 | 1,234.50 | 1234
0.6666666666666666 | 0.667
000042
```

`grouped: true` puts a comma between each three digits before the point. The point is always `.` and the comma always `,`: forms for a reader's language and country are not part of Lidra 0.2.0. To pad a number to a width, use [`padded`](text.md#padded) on the text.

## Functions of Int

`Int8`, `Int16`, `Int32`, `UInt8`, `UInt16` and `UInt32` values have every function of `Int`: the value widens to an `Int` first. Every whole-number type also has the functions of `Decimal`, so `5.sqrt()`, `1250.round(-2)` and `90.seconds` work. `UInt64` has only the functions of `Decimal`.

### Int.quotient

```lidra
fn Int.quotient(by: Int) -> Int fails DivideByZero
```

Gives the whole part of the division, cut toward zero (`EXPR-018`).

Fails: `DivideByZero` when `by` is 0, unless the checker can see that it is not.

```lidra
test 7.quotient(2) == 3
test (-7).quotient(2) == -3
test 7.quotient(0) fails DivideByZero
```

### Int.remainder

```lidra
fn Int.remainder(by: Int) -> Int fails DivideByZero
```

Gives what is left over after `quotient`, with the sign of the number it is called on.

So `a == a.quotient(b) * b + a.remainder(b)` for every `a` and every `b` but 0. This is the `%` of C, Java and JavaScript, and differs from Python's for negative numbers.

Fails: `DivideByZero` when `by` is 0, unless the checker can see that it is not.

```lidra
test 7.remainder(2) == 1
test (-7).remainder(2) == -1
test 7.remainder(-2) == 1
test 7.remainder(0) fails DivideByZero
```

### Int.power

```lidra
fn Int.power(by: Int) -> Int
```

Gives the number multiplied by itself `by` times.

A power below zero is a bug, because it has no whole answer: `has no whole answer, because its power is below zero`. A result too big for an `Int` is a bug.

```lidra
test 2.power(10) == 1024
test 2.power(0) == 1
test (-2).power(3) == -8
test 10.power(18) == 1000000000000000000
```

### Int.bit_and, Int.bit_or, Int.bit_xor

```lidra
fn Int.bit_and(other: Int) -> Int
fn Int.bit_or(other: Int) -> Int
fn Int.bit_xor(other: Int) -> Int
```

Give the number whose bits are set where both numbers have a bit set, where either has, and where exactly one has.

A negative number is in two's complement, as in other languages.

```lidra
test 12.bit_and(10) == 8
test 12.bit_or(10) == 14
test 12.bit_xor(10) == 6
```

### Int.bit_not

```lidra
fn Int.bit_not() -> Int
```

Gives the number with every one of its 64 bits turned over.

```lidra
test 12.bit_not() == -13
test 0.bit_not() == -1
```

### Int.shift_left, Int.shift_right

```lidra
fn Int.shift_left(by: Int) -> Int
fn Int.shift_right(by: Int) -> Int
```

Give the number with its bits moved `by` places toward the high end or the low end.

`shift_right` keeps the sign, so a negative number stays negative. Moving by less than 0 or more than 63 places is a bug: `moves the bits of an Int by less than 0 or more than 63 places`.

```lidra
test 1.shift_left(4) == 16
test 256.shift_right(4) == 16
test (-16).shift_right(2) == -4
```

### Int.plus, Int.minus, Int.times

```lidra
fn Int.plus(other: Int) -> Int fails TooBig
fn Int.minus(other: Int) -> Int fails TooBig
fn Int.times(other: Int) -> Int fails TooBig
```

Give the sum, the difference and the product, as `+`, `-` and `*` do.

Use them where a result that does not fit is something to handle and not a mistake in the program. See [When a number does not fit](#when-a-number-does-not-fit).

Fails: `TooBig` when no `Int` holds the result (`ERR-024`).

```lidra
test 2.plus(3) == 5
test 9223372036854775807.plus(1) fails TooBig
test 5.minus(7) == -2
test (-9223372036854775807).minus(2) fails TooBig
test 6.times(7) == 42
test 4611686018427387904.times(2) fails TooBig
```

### Int.size

```lidra
fn Int.size() -> Int
```

Gives the number without its sign. Other languages call this the absolute value.

The smallest `Int`, -9,223,372,036,854,775,808, has no positive `Int`, so its `size` is a bug (`VAL-021`).

```lidra
test (-5).size() == 5
test 5.size() == 5
```

### Int.within

```lidra
fn Int.within(low: Int, high: Int) -> Int
```

Gives the nearest number from `low` to `high`: `low` when the number is below it, `high` when it is above, and otherwise the number itself.

Give a `low` that is not above `high`.

```lidra
test 15.within(low: 0, high: 10) == 10
test (-3).within(low: 0, high: 10) == 0
test 7.within(low: 0, high: 10) == 7
```

### Int.to_text

```lidra
fn Int.to_text(places: Int = 0, grouped: Bool = false, base: Int = 10) -> Text
```

Gives the number as a text.

| Parameter | Effect |
| --- | --- |
| `places` | Adds a point and that many zeros, so that whole numbers line up with decimal ones |
| `grouped` | Puts a comma between each three digits |
| `base` | Writes in that base, from 2 to 36, with small letters for the digits above 9. Any other base is a bug: `needs a base from 2 to 36` |

A number below zero starts with `-` in every base.

```lidra
test 42.to_text() == "42"
test (-42).to_text() == "-42"
test 1234567.to_text(grouped: true) == "1,234,567"
test (-1234567).to_text(grouped: true) == "-1,234,567"
test 7.to_text(places: 2) == "7.00"
test 255.to_text(base: 16) == "ff"
test 255.to_text(base: 2) == "11111111"
test (-255).to_text(base: 36) == "-73"
```

### Int.read

```lidra
fn Int..read(text: Text, base: Int) -> Int fails NotANumber
```

Gives the whole number that a text holds in a base from 2 to 36. It is called on the type: `Int.read(text: "ff", base: 16)`.

Capital and small letters both stand for the digits above 9. Spaces, tabs and line ends at the ends of the text are ignored, and a `-` may come first. A prefix such as `0x` is not read. A base outside 2 to 36 is a bug.

Fails: `NotANumber`, with the trimmed text, when the text holds anything but digits of that base, or a number that no `Int` holds (`VAL-024`).

```lidra
test Int.read(text: "ff", base: 16) == 255
test Int.read(text: "FF", base: 16) == 255
test Int.read(text: " 101 ", base: 2) == 5
test Int.read(text: "-zz", base: 36) == -1295
test Int.read(text: "102", base: 2) fails NotANumber("102")
test Int.read(text: "0xff", base: 16) fails NotANumber("0xff")
```

## Functions of Decimal

Every whole-number type has these functions too, since a whole number widens to a `Decimal`.

### Decimal.quotient

```lidra
fn Decimal.quotient(by: Decimal) -> Decimal fails DivideByZero
```

Gives the whole part of the division, cut toward zero, as a `Decimal`.

Fails: `DivideByZero` when `by` is 0, unless the checker can see that it is not.

```lidra
test 7.5.quotient(2) == 3
test (-7.5).quotient(2) == -3
```

### Decimal.remainder

```lidra
fn Decimal.remainder(by: Decimal) -> Decimal fails DivideByZero
```

Gives what is left over after `quotient`, with the sign of the number it is called on.

Fails: `DivideByZero` when `by` is 0, unless the checker can see that it is not.

```lidra
test 7.5.remainder(2) == 1.5
```

### Decimal.round

```lidra
fn Decimal.round(places: Int) -> Decimal
```

Gives the nearest number with that many digits after the point.

A half goes to the even digit, as banks round: 2.345 becomes 2.34 and 2.355 becomes 2.36 (`VAL-020`). A negative `places` rounds before the point, so `round(-2)` rounds to hundreds.

```lidra
test 2.345.round(2) == 2.34
test 2.355.round(2) == 2.36
test 2.5.round(0) == 2
test 3.5.round(0) == 4
test (-2.5).round(0) == -2
test 1250.round(-2) == 1200
test 1350.round(-2) == 1400
```

:::why
Rounding a half away from zero pushes every sum of rounded amounts upward. Rounding to the even digit goes up as often as down, so totals stay fair.
:::

### Decimal.floor, Decimal.ceiling

```lidra
fn Decimal.floor() -> Decimal
fn Decimal.ceiling() -> Decimal
```

Give the nearest whole number that is not above the number, and the nearest that is not below it.

The result is still a `Decimal`. Follow with [`whole`](#decimalwhole) for an `Int`.

```lidra
test 2.7.floor() == 2
test (-2.7).floor() == -3
test 2.2.ceiling() == 3
test (-2.2).ceiling() == -2
```

### Decimal.whole

```lidra
fn Decimal.whole() -> Int fails TooBig
```

Gives the number as an `Int`, with what follows the point dropped.

Fails: `TooBig` when no `Int` holds it (`VAL-027`).

```lidra
test 2.99.whole() == 2
test (-2.99).whole() == -2
test 1e30.whole() fails TooBig
```

### Decimal.size

```lidra
fn Decimal.size() -> Decimal
```

Gives the number without its sign.

```lidra
test (-2.5).size() == 2.5
```

### Decimal.within

```lidra
fn Decimal.within(low: Decimal, high: Decimal) -> Decimal
```

Gives the nearest number from `low` to `high`, as [`Int.within`](#intwithin) does.

```lidra
test 2.75.within(low: 0, high: 1) == 1
```

### Decimal.sqrt

```lidra
fn Decimal.sqrt() -> Decimal
```

Gives the square root, to 34 digits.

The root of a number below zero is a bug (`VAL-026`):

```console
$ lidra run roots.lid
roots.lid:7:20: given.sqrt() has no root, because it is below zero
  goal Roots: Show a bug in a call to the library.
```

```lidra
test 16.0.sqrt() == 4
test 0.25.sqrt() == 0.5
test 2.sqrt() == 1.414213562373095048801688724209698
```

### Decimal.plus, Decimal.minus, Decimal.times

```lidra
fn Decimal.plus(other: Decimal) -> Decimal fails TooBig
fn Decimal.minus(other: Decimal) -> Decimal fails TooBig
fn Decimal.times(other: Decimal) -> Decimal fails TooBig
```

Give the sum, the difference and the product, as `+`, `-` and `*` do.

Fails: `TooBig` when the result is beyond what a `Decimal` holds, where the operator would be a bug.

```lidra
test 2.5.plus(2.5) == 5
test 2.5.minus(3) == -0.5
test 2.5.times(2) == 5
test 9e6144.times(10) fails TooBig
```

### Decimal.to_text

```lidra
fn Decimal.to_text(places: Int, grouped: Bool = false) -> Text
```

Gives the number as a text with exactly `places` digits after the point.

The number is rounded as [`round`](#decimalround) rounds, a half to the even digit, and zeros are added where it has fewer digits. `grouped: true` puts a comma between each three digits before the point (`VAL-023`). A number that rounds to zero is written without a minus sign. `places` has no value of its own and must be given. For the shortest exact form, put the number in the braces of a text.

```lidra
test 1234.5.to_text(places: 2, grouped: true) == "1,234.50"
test 2.345.to_text(places: 2) == "2.34"
test 2.355.to_text(places: 2) == "2.36"
test 2.5.to_text(places: 0) == "2"
test 3.5.to_text(places: 0) == "4"
test (-0.004).to_text(places: 2) == "0.00"
```

### Decimal.milliseconds, Decimal.seconds, Decimal.minutes, Decimal.hours

```lidra
fn Decimal.milliseconds -> Duration
fn Decimal.seconds -> Duration
fn Decimal.minutes -> Duration
fn Decimal.hours -> Duration
```

Give a `Duration`, a length of time, of that many milliseconds, seconds, minutes or hours. They are read, without parentheses: `90.seconds`.

There is no `days`, because a day can have 23 or 25 hours: dates move with `add_days`. [Time and dates](time.md) covers `Duration`.

```lidra
test 90.seconds == 1.5.minutes
test 1.hours == 3600.seconds
test 250.milliseconds == 0.25.seconds
```

## Functions of Float

A `Float` is made with `Float(n)` from any number, or by a literal where a `Float` is expected. `Float32` values have every function here: the value widens to a `Float` first.

The functions give the same result on every system, because Lidra brings its own implementations and does not use the system's (`VAL-025`).

```lidra
goal Floats "Show how Float values behave and are written."

module Floats for Floats

fn main(terminal: Terminal) {
  const zero = Float(0)
  const one = Float(1)
  const none = zero / zero
  terminal.print("{one / zero} {zero - one / zero} {none}")
  terminal.print(
    "{Float(100)} {Float(0.1)} {Float(1.5e300)} {Float(1e21)} {Float(0.000001)}",
  )
  terminal.print(
    "{Float(2).sqrt()} {one.exp()} {Float.angle(up: 1, across: 1)}",
  )
  if (Float(0.1) + Float(0.2)).near(other: Float(0.3), within: 0.000001) {
    terminal.print("Near enough.")
  }
  if not (none < one) and not (none > one) {
    terminal.print("NaN has no order.")
  }
}
```

```console
$ lidra run floats.lid
Infinity -Infinity NaN
100 0.1 1.5e300 1e21 0.000001
1.4142135623730951 2.718281828459045 0.7853981633974483
Near enough.
NaN has no order.
```

### Float.near

```lidra
fn Float.near(other: Float, within: Float) -> Bool
```

Gives `true` when the two numbers differ by no more than `within`.

This is how two `Float` values are compared for equality. It is `false` when either is `NaN`.

```lidra
test Float(0.1).near(other: 0.1000001, within: 0.001)
test not Float(1).near(other: 2, within: 0.5)
```

### Float.round

```lidra
fn Float.round(places: Int) -> Float
```

Gives the nearest `Float` with that many decimal digits after the point.

A half goes to the even digit. Since most decimal fractions have no exact `Float`, a number that looks like a half may lie slightly below or above it: `Float(2.675)` is a little below 2.675, and rounds to 2.67.

```lidra
test Float(2.5).round(0).near(other: 2, within: 0.001)
test Float(3.5).round(0).near(other: 4, within: 0.001)
test Float(2.675).round(2).near(other: 2.67, within: 0.0001)
```

### Float.floor, Float.ceiling

```lidra
fn Float.floor() -> Float
fn Float.ceiling() -> Float
```

Give the nearest whole number that is not above the number, and the nearest that is not below it, as a `Float`.

```lidra
test Float(2.7).floor().near(other: 2, within: 0.001)
test Float(2.2).ceiling().near(other: 3, within: 0.001)
```

### Float.whole

```lidra
fn Float.whole() -> Int fails TooBig
```

Gives the number as an `Int`, with what follows the point dropped.

Fails: `TooBig` when no `Int` holds it.

```lidra
test Float(2.99).whole() == 2
test Float(-2.99).whole() == -2
test Float(1e300).whole() fails TooBig
```

### Float.size

```lidra
fn Float.size() -> Float
```

Gives the number without its sign.

```lidra
test Float(-2.5).size().near(other: 2.5, within: 0.001)
```

### Float.within

```lidra
fn Float.within(low: Float, high: Float) -> Float
```

Gives the nearest number from `low` to `high`.

```lidra
test Float(7).within(low: 0, high: 1).near(other: 1, within: 0.001)
```

### Float.sqrt

```lidra
fn Float.sqrt() -> Float
```

Gives the square root. The root of a number below zero is `NaN`, not a bug as for a `Decimal`.

```lidra
test Float(2).sqrt().near(other: 1.41421356, within: 0.00000001)
```

### Float.sin, Float.cos, Float.tan

```lidra
fn Float.sin() -> Float
fn Float.cos() -> Float
fn Float.tan() -> Float
```

Give the sine, cosine and tangent of an angle in radians.

```lidra
test Float(0).sin().near(other: 0, within: 0.001)
test Float(0).cos().near(other: 1, within: 0.001)
test Float(1).tan().near(other: 1.5574, within: 0.0001)
```

### Float.exp, Float.log

```lidra
fn Float.exp() -> Float
fn Float.log() -> Float
```

Give e to the power of the number, and the natural logarithm of the number.

The logarithm of 0 is `-Infinity`, and of a number below zero `NaN`.

```lidra
test Float(1).exp().near(other: 2.71828, within: 0.00001)
test Float(1).log().near(other: 0, within: 0.001)
```

### Float.angle

```lidra
fn Float..angle(up: Float, across: Float) -> Float
```

Gives the angle, in radians from -π to π, of the point that lies `across` to the right and `up` above the origin. It is called on the type: `Float.angle(up: 1, across: 1)`. Other languages call this `atan2`.

```lidra
test Float.angle(up: 1, across: 1).near(other: 0.785398, within: 0.000001)
test Float.angle(up: 1, across: -1).near(other: 2.356194, within: 0.000001)
```

### Float.to_text

```lidra
fn Float.to_text(places: Int, grouped: Bool = false) -> Text
```

Gives the number as a text with exactly `places` digits after the point, rounded as [`Float.round`](#floatround) rounds.

`grouped: true` puts a comma between each three digits before the point. `Infinity`, `-Infinity` and `NaN` are written as those words.

```lidra
test Float(2.5).to_text(places: 3) == "2.500"
test Float(1234567.891).to_text(places: 1, grouped: true) == "1,234,567.9"
```

## least and most

```lidra
export fn least<T: Ordered>(a: T, b: T) -> T
export fn most<T: Ordered>(a: T, b: T) -> T
```

Give the smaller and the larger of two values.

They are plain functions, called by name, and work on every `Ordered` type: the whole numbers, `Decimal`, `Text`, and named types made from them. With two parameters, each is given by name. When the two are equal, the result is `a`. For the smallest or largest of a list, use [`smallest` and `largest`](lists.md#largest).

```lidra
test least(a: 3, b: 5) == 3
test most(a: 3, b: 5) == 5
test most(a: 2.5, b: 2) == 2.5
test least(a: "pear", b: "apple") == "apple"
```

## Errors

### DivideByZero

```lidra
export error DivideByZero "Can't divide by 0."
```

Given back by `/`, `quotient` and `remainder` on `Int` and `Decimal` when the divisor is 0. See [Division](#division).

### NotANumber

```lidra
export error NotANumber(text: Text) "\"{text}\" is not a number."
```

Given back by `Int(text)`, `Decimal(text)` and `Int.read`. Its `text` field holds what was read, without the spaces at its ends.

### TooBig

```lidra
export error TooBig "That number is too big, or too small, for where it goes."
```

Given back by `plus`, `minus`, `times`, `whole`, and by making a whole-number type from a number that does not fit, such as `UInt8(n)`.

## Names from other languages

When code calls a name that a number does not have and another language uses that name, the checker's message gives Lidra's name:

```console
$ lidra check wrong_abs.lid
wrong_abs.lid:7:20: an Int cannot abs
    terminal.print("{n.abs()}")
                     ^
  try: size
  goal WrongAbs: Show a mistake that the checker refuses.
```

| Elsewhere | In Lidra |
| --- | --- |
| `abs`, `absolute`, `magnitude` | `size` |
| `%`, `mod`, `rem` | `remainder` |
| `//`, `div`, `floordiv` | `quotient`, which cuts toward zero |
| `**`, `pow` | `power` |
| `ceil`, `roundUp` | `ceiling` |
| `min`, `max` of two | `least`, `most` |
| `clamp(low, high)`, `coerceIn` | `within` |
| `&`, `\|`, `^`, `~`, `<<`, `>>` | `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `shift_left`, `shift_right` |
| `toString`, `str`, `toFixed`, `format` | `to_text` |
| `parseInt`, `int(text)` | `Int(text)`, `Int.read(text:, base:)` |
| `parseFloat`, `float(text)` | `Decimal(text)` |
| `trunc`, `toInt` | `whole` |
| `atan2(y, x)` | `Float.angle(up:, across:)` |
| `days` on a number | `add_days` on a `Date` |

## See also

- [Standard library overview](index.md)
- [Text](text.md), for putting numbers into text
- [Bool, Option and comparison](bool-and-option.md), for `Equal` and `Ordered`
- [Time and dates](time.md), for `Duration`
- [Operators](../guide/operators.md)
- [Errors](../guide/errors.md), for `try`, `match` and bugs
