---
title: Expressions
summary: The grammar, precedence, typing and meaning of every expression, from literals and calls to try, else, is, if, match, with and together.
---

An expression is code that is worked out to give a value, or that leaves the place where it
stands. This page gives the grammar of every expression, the rules the checker applies to
it, and what it does when the program runs. [Evaluation, errors and
bugs](../reference/evaluation.md) specifies the order in which the parts of an expression
are worked out.

## Overview

```grammar
Expression = TryExpr | FailExpr | BugExpr | JumpExpr
           | IfExpr | MatchExpr | WithExpr | TogetherExpr
           | ElseExpr .
```

The first eight alternatives each begin with a keyword that takes everything after it.
They stand only where an expression starts: at the start of a statement, after `=`, after
`=>`, after `else`, as an argument, as an item of a list, or inside parentheses. Anywhere
else, such as on the right of `+`, the checker asks for parentheses (`EXPR-020`).

```text
x.lid:9:40: try goes at the start of a value, or in parentheses
  fn next(n: Int) -> Int fails Bad { 1 + try half(n) }
                                         ^
```

`JumpExpr` (`return`, `break` and `continue`) is specified with the
[statements](../reference/statements.md#return-break-and-continue), because it gives no
value. It is an expression in the grammar so that it can stand on the right of `else` and
as the body of a `match` branch.

Every expression has a type, worked out by the checker. Three kinds of expression have no
value at all and fit wherever a value of any type is expected: `fail`, `bug`, and the jump
expressions (`ERR-009`, `FLOW-061`).

## Operator precedence

Operators group in this order, tightest first (`EXPR-010`). Parentheses override it.

| Level | Operators | Grouping |
| --- | --- | --- |
| 1 | `.name`, call `( )`, lookup `[ ]` | Left to right |
| 2 | `-` before a value | Prefix, repeats |
| 3 | `*` `/` | Left to right |
| 4 | `+` `-` | Left to right |
| 5 | `to` `until` | One in an expression |
| 6 | `==` `!=` `<` `<=` `>` `>=` `is` | One in an expression |
| 7 | `not` | Prefix, repeats |
| 8 | `and`, `or` | Left to right, and never mixed |
| 9 | `else` | Right to left |
| 10 | `try`, `fail`, `bug`, `return`, `if`, `match`, `with`, `together` | Take all that follows |

```grammar
ElseExpr   = LogicExpr [ "else" Expression ] .
LogicExpr  = NotExpr { "and" NotExpr } | NotExpr { "or" NotExpr } .
NotExpr    = "not" NotExpr | Comparison .
Comparison = RangeExpr [ CompareOp RangeExpr | "is" Pattern ] .
CompareOp  = "==" | "!=" | "<" | "<=" | ">" | ">=" .
RangeExpr  = Sum [ ( "to" | "until" ) Sum ] .
Sum        = Term { ( "+" | "-" ) Term } .
Term       = Unary { ( "*" | "/" ) Unary } .
Unary      = "-" Unary | Postfix .
```

Consequences of the table that differ from other languages:

- A unary `-` binds less tightly than a call. `-2.power(2)` is `-(2.power(2))`, which is
  `-4`. Write `(-2).power(2)` for `4`.
- `not` binds less tightly than a comparison. `not a == b` is `not (a == b)`.
- Comparisons do not chain, and a range has one start and one end (`EXPR-012`).
- `and` and `or` at one level are refused. Parentheses say which is meant (`EXPR-013`).
- The right side of `else` is a whole expression. `count else 1 + 1` gives `count`'s value
  when there is one, and `2` when there is none.

```lidra
goal Operators "Show how operators group."

module Operators for Operators

test 2 + 3 * 4 == 14
test (2 + 3) * 4 == 20
test 10 - 4 - 3 == 3
test 24 / 4 / 2 == 3
test -2 + 3 == 1
test 2 * -3 == -6
test -2.power(2) == -4
test (-2).power(2) == 4
test 7 / 2 == 3.5
test 7.quotient(2) == 3
test (-7).remainder(2) == -1
test not 1 == 2
test 1 + 1 == 2 and 2 < 3
test (1 > 2 and 2 > 1) or 3 > 2
test 1 + 2 to 2 + 3 is _
```

```text
x.lid:5:74: and and or do not mix. Put parentheses around one of them
  fn open(member: Bool, paid: Bool, guest: Bool) -> Bool { member and paid or guest }
                                                                           ^
```

```text
x.lid:5:38: comparisons do not chain
  fn teen(age: Int) -> Bool { 12 < age < 20 }
                                       ^
  try: 12 < age and age < 20
```

### Operators and line breaks

A line break ends an expression (`EXPR-090`). An operator of levels 3 to 9 therefore stands
on the line of its left operand. An expression continues on the next line only in these
cases:

- Inside `( )` or `[ ]`, where line breaks do not count.
- When the next line starts with `.`, which continues a chain of calls.
- After an operator at the end of a line, because its right operand is still missing.

The `(` of a call and the `[` of a lookup stand on the line of what they follow. A line
that starts with `+`, `*`, `/` or a comparison is refused with a message that says so. A
line that starts with `-` is a new statement that begins with a negative value.

### Signs that Lidra does not have

Lidra has no `%`, `**`, `++`, `--`, `&&`, `||`, `!`, `? :`, `??`, `&`, `^`, `~`, `<<` or
`>>`. The lexer refuses each one and names what to write (`EXPR-017`).

| Sign | Lidra writes |
| --- | --- |
| `a && b`, `a \|\| b`, `!a` | `a and b`, `a or b`, `not a` |
| `a % b` | `a.remainder(b)` |
| `a ** b` | `a.power(b)` |
| `n++`, `n--` | `n += 1`, `n -= 1` |
| `a ?? b` | `a else b` |
| `a ? b : c` | `if a { b } else { c }` |
| `a & b`, `a ^ b`, `~a` | `a.bit_and(b)`, `a.bit_xor(b)`, `a.bit_not()` |
| `a << b`, `a >> b` | `a.shift_left(b)`, `a.shift_right(b)` |

```text
x.lid:5:28: Lidra writes a % b as a.remainder(b)
  fn odd(n: Int) -> Bool { n % 2 == 1 }
                             ^
```

:::why
Words for logic cannot be mistyped into another operator the way `&` and `&&` can, and a
word such as `remainder` says which of the two common meanings of `%` it has. Every
operator that remains is one that all readers agree on.
:::

## Primary expressions

```grammar
Primary   = number | text | "true" | "false" | name
          | ParenExpr | ListLiteral | MapLiteral | FunctionValue .
ParenExpr = "(" Expression ")" .
```

### Literals

The tokens `number` and `text` are defined in
[Lexical structure](../reference/lexical-structure.md).

- A whole-number literal has the number type that its place expects, and `Int` when its
  place expects none (`TYPE-001`).
- A literal with a decimal point or an exponent has the type its place expects when that is
  `Decimal`, `Float` or `Float32`, and `Decimal` otherwise (`TYPE-002`).
- A literal that does not fit the type its place expects is refused while checking.
- `true` and `false` have the type `Bool`.
- A text literal has the type `Text`. See [Text with values in it](#text-with-values-in-it).

A place expects a type when a type is written on the name being declared, when the value
is an argument for a typed parameter, a field, an item of a typed list, or the result of a
function.

### Names

A `name` used as an expression means what the nearest declaration of that name says: a
local `const` or `var`, a parameter, a state inside an action, a `const` of the file, an
imported name, a case that holds nothing (such as `Cash` or `None`), or a name of the
standard library. A name that nothing declares is refused (`LANG-020`).
[Names and scopes](../reference/names-and-scopes.md) gives the rules.

The name of a function, alone, is a value only where a function type is expected
(`EXPR-080`). Elsewhere the checker reports that it needs parentheses.

### Parentheses

`( Expression )` has the type and value of what it holds. Parentheses are the way to use
an expression of level 10 inside a larger one, and to put a line break inside an
expression.

### Lists and maps

```grammar
ListLiteral = "[" [ Expression { "," Expression } [ "," ] ] "]" .
MapLiteral  = "[" ":" "]" | "[" Pair { "," Pair } [ "," ] "]" .
Pair        = Expression ":" Expression .
```

A list literal gives a `List<T>` and a map literal a `Map<K, V>`. The first item decides
which of the two a bracket is: if a `:` follows it, every item is a pair.

- The items share one type. It is the type the place expects, or else the type of the first
  item, widened to hold the numbers after it: `[1, 2.5]` is a `List<Decimal>`.
- An item of another type is refused.
- A map's key type supports `==`: it is data and holds no `Float`.
- `[]` and `[:]` need a type from their place, such as a type on the name (`EXPR-005`).
- A comma may follow the last item.

```lidra
goal Literals "Show the values written in code."

module Literals for Literals

fn kinds() -> Text {
  const whole = 1_000
  const exact = 0.25
  const quick: Float = 0.25
  const small: UInt8 = 255
  const mask = 0xFF
  const bits = 0b1010
  const large = 1.5e3
  "{whole} {exact} {quick} {small} {mask} {bits} {large}"
}

fn collections() -> Decimal {
  const names = ["Ann", "Bo"]
  const mixed = [1, 2.5]
  const ages = ["Ann": 31, "Bo": 27]
  const none: List<Text> = []
  const empty: Map<Text, Int> = [:]
  const first = mixed[0] else 0
  const age = ages["Ann"] else 0
  names.count + none.count + empty.count + age + first
}

fn letter(name: Text) -> Text {
  """
  Dear {name},
    thank you \{twice\}.
  """
}

test kinds() == "1000 0.25 0.25 255 255 10 1500"
test collections() == 34
test letter("Ann") == "Dear Ann,\n  thank you \{twice\}."
test "\u{41}\t{ 1 + 1 }" == "A\t2"
```

```text
x.lid:6:17: nothing here says what this list holds. Give the name a type, such as const names: List<Text> = []
    const names = []
                  ^
```

### Text with values in it

A text literal may hold expressions in braces. When the text is worked out, each
expression is worked out in order and its value is written in its place (`LANG-030`).

- The expression has the type `Text` or a number type. Any other type is refused, with a
  hint where the type has `to_text()`, `message` or `join` (`LANG-031`).
- The expression holds no quote and no brace, so it cannot hold a text literal, a block or
  another text with braces.
- A call in braces that can fail is refused. Work the value out on a line before, where a
  `try` or a `match` can deal with the error (`EXPR-004`).
- A `Decimal` is written without an exponent and without zeros at the end of its decimal
  places (`APP-051`).
- A plain brace is written `\{` or `\}`.

```text
x.lid:5:39: only a Text or a number can go in braces, and done is a Bool
  fn show(done: Bool) -> Text { "Done: {done}" }
                                        ^
```

Joining texts is done with braces, never with `+`:

```text
x.lid:5:32: + adds numbers, but got a Text. To join texts, put them in braces
  fn greet(name: Text) -> Text { "Hello, " + name }
                                 ^
  try: "Hello, {name}"
```

## Postfix expressions

```grammar
Postfix   = Primary { "." word | Arguments | "[" Expression "]" } .
Arguments = "(" [ Argument { "," Argument } [ "," ] ] ")" .
Argument  = [ word ":" ] [ "shared" ] Expression .
```

After a `.`, any word is read, including a keyword: `Request.to(address)` is a call of the
library function `to`.

### Fields and properties

`value.name` reads a field of a record, a field of an error (and its `message`), a state
through a value of the app's type, or a property that the standard library declares
without parentheses, such as `names.count` or `text.characters`. A property is read, not
called: `names.count()` is refused.

`Type.name` names something that belongs to a type and not to one value of it: a case
(`Payment.Cash`), a function of the type (`Files.mock`, `Bytes.from_hex`), or the error of
a type's rule (`Email.has_at`).

A field of a value cannot be given a new value through an expression. See
[Assignment](../reference/statements.md#assignment).

### Calls

A call applies one of the following to its arguments (`EXPR-070`).

| Called | Written | Gives |
| --- | --- | --- |
| A function | `price(tea, count: 2)` | Its result |
| A library function of a value | `names.add("Bo")` | Its result |
| A library function of a type | `Files.mock()` | Its result |
| A record type | `Line(tea: "green", count: 2)` | A record |
| A case that holds values | `Card("1234")` | A value of the choice type |
| A type made of another | `Percent(40)` | A value of that type, or its rule's error |
| An error | `BadDay(8)` | An error, for `fail` or a test |
| An action | `put(5)` | An `Action`, and nothing runs |
| A view | `Words("Hello")` | A `View` |
| A function value | `work(3)`, `adder(2)(3)` | Its result |

Arguments follow one rule for all of these.

- Arguments stand in the order the parameters are declared. A named argument out of order,
  for a parameter that does not exist, or for one that already has a value, is refused
  (`EXPR-073`).
- Where exactly one parameter must be given, its argument needs no name (`EXPR-074`).
- Where two or more must be given, each argument is written `name: value`. The name may be
  left out only when the value is itself a name spelled like the parameter: `price(tea,
  count: 2)` (`EXPR-071`).
- A parameter that has a value to use when none is given may be left out. If it is given,
  it is given with its name (`EXPR-072`, `EXPR-075`).
- An argument for a `shared` parameter is written with `shared` before a `var`, or a part
  of one. The call may give that variable a new value. `shared` before anything else is
  refused.
- A call does not write type arguments. `List<Int>()` is refused; the types come from the
  arguments and from the place of the call.
- A function of the program is called by its name: `double(point)`. The form
  `point.double()` is for the standard library and for libraries in other languages
  (`EXPR-078`).
- `main` is called by nothing in the program (`LANG-041`).

A call's value that nothing uses is refused, unless the function gives nothing
(`LANG-025`).

```lidra
goal Calls "Show how calls name their values."

module Calls for Calls

type Line {
  tea: Text
  count: Int
}

fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }

fn label(count: Int) -> Text { if count == 1 { "item" } else { "items" } }

fn apply(work: fn(Int) -> Int, to_each: List<Int>) -> List<Int> { to_each.map(work) }

fn double(n: Int) -> Int { n * 2 }

fn raise(shared total: Int, by: Int) { total += by }

fn lines() -> Int {
  const tea = "green"
  const count = 2
  const line = Line(tea, count)
  var total = 0
  raise(shared total, by: line.count)
  raise(total: shared total, by: 1)
  total
}

test price(2) == 2
test price(tea: 2.5, count: 2) == 5
test label(1) == "item"
test apply(work: double, to_each: [1, 2]) == [2, 4]
test apply(work: fn(n) { n + 1 }, to_each: [1, 2]) == [2, 3]
test lines() == 3
test "tea".uppercase().characters.count == 3
```

```text
x.lid:7:6: price takes 2 values, so each needs its name
  test price(2, 3) == 6
       ^
  try: price(tea: 2, count: 3)
```

```text
x.lid:7:22: tea comes before count in price
  test price(count: 3, tea: 2) == 6
                       ^
```

```text
x.lid:11:20: double is a function of this program, so it is called by its name
  fn four() -> Int { Point(2).double() }
                     ^
  try: double(Point(2))
```

:::why
A call that names its values says what each one is, so a reader, or an agent, does not have
to open the function to know that `2` is a count. One rule covers functions, records,
cases, errors, actions and views.
:::

### Lookups

`value[key]` looks something up in a `List` by its position from 0, in a `Map` by its key,
in `Bytes` by position, or in a `Pool` by a `Ref`. The result is always an `Option`:
`None` when the position or key is not there. A lookup therefore usually continues with
`else`, `is`, or a `match`.

The key has the type the collection is looked up by. A lookup on anything else is refused.

```text
x.lid:5:29: g should give an Int, but its last line gives an Option<Int>
  fn g(a: List<Int>) -> Int { a[0] }
                              ^
  try: a[0] else ...
```

## Arithmetic

`+`, `-`, `*` and `/` work on numbers (`EXPR-016`). The unary `-` gives a number with the
sign changed.

When the two operands have different number types, the checker widens one of them
(`TYPE-003`):

| Operands | Result |
| --- | --- |
| Two of `Int8` to `Int32`, `UInt8` to `UInt32`, with `+`, `-` or `*` | `Int` |
| A whole number and a `Decimal` | `Decimal` |
| `Float32` and `Float` | `Float` |
| `Float` and `Decimal`, or `Float` and a whole number that is not a literal | Refused: convert one, such as `Float(n)` |
| `UInt64` and `Int` | Refused: neither holds every value of the other |
| Two whole numbers with `/` | `Decimal` (`TYPE-008`) |

A number literal takes the type of the other operand when it fits it.

Division of whole numbers gives a `Decimal`, so `7 / 2` is `3.5`. The whole-number
quotient and the remainder are the library functions `quotient` and `remainder`
(`EXPR-018`).

Dividing an `Int` or a `Decimal` by a value that the checker cannot see is not zero is an
expression that can fail with `DivideByZero` (`ERR-020`). The checker sees that a divisor
is not zero when it is a literal other than zero, or when the code is reached only after a
test that rules zero out, such as `if count != 0`, `if count > 0`, or an earlier
`if count == 0 { return 0 }`. Dividing a `Float` never fails: it gives infinity or NaN.

Sums that are too big are bugs, not errors. See
[Numbers at run time](../reference/evaluation.md#numbers).

The standard library gives `+`, `-` and `*` a meaning for lengths of time and moments
(`TIME-003`): two `Duration` values add and subtract, a `Duration` multiplies by a number,
a `Time` plus or minus a `Duration` is a `Time`, two `Time` values subtract to a
`Duration`, and a `Date` plus or minus a `Period` is a `Date`. See
[Time and dates](../library/time.md). A program's own types have no operators.

## Ranges

`a to b` holds every whole number from `a` up to and including `b`. `a until b` leaves `b`
out (`EXPR-006`). Both operands are whole numbers. A range whose start is above its end
holds nothing.

A range is not a list and not data. It can be the collection of a
[`for`](../reference/statements.md#for), stand in a
[pattern](../reference/patterns.md#numbers-and-ranges), be the source of values in a
[`for any` test](../reference/tests.md#for-any), and be given to a library function that
takes one. It cannot be compared, stored in a record or given a name's type.

## Comparison

`==` and `!=` compare the contents of two values of the same type, all the way down
(`EXPR-050`). `<`, `<=`, `>` and `>=` compare by order. Every comparison gives a `Bool`.

- Both operands have the same type, after the widening of numbers described above. An
  `Int` and a `Text` are never equal: the comparison is refused (`APP-058`).
- `==` and `!=` need data that holds no `Float`. A function, a `View`, a range and an
  access are not data. For a `Float`, use `near` (`EXPR-051`).
- `<`, `<=`, `>` and `>=` take two numbers, two texts, two values of one type made from a
  number or a text, or two values of one of the time types (`EXPR-052`). Any `Float` may be
  ordered.
- Texts are ordered by their Unicode code points. The first difference decides, and a text
  comes before any longer text that starts with it (`EXPR-053`).
- A generic type is compared only when it promises `Equal`, and ordered only when it
  promises `Ordered`.

```text
x.lid:5:39: == cannot compare a Float, because two sums that should be equal rarely are. Use near
  fn same(a: Float, b: Float) -> Bool { a == b }
                                        ^
  try: a.near(other: b, within: 0.001)
```

[Equality](../reference/evaluation.md#equality) says exactly when two values are equal.

## Fitting a pattern with is

`value is Pattern` gives `true` when the value fits the pattern and `false` otherwise
(`EXPR-040`). The patterns are those of `match`, specified in
[Patterns](../reference/patterns.md).

A pattern may make names. Those names are usable only where the checker knows the pattern
fitted (`EXPR-041`, `EXPR-042`):

- The `is` stands in the condition of an `if` or a `while`, alone or joined to other
  conditions by `and`.
- The names are then usable in the conditions after that `and`, and in the block of the
  `if` or `while`. They are not usable in the `else` block.
- An `is` whose pattern makes a name is refused under `not`, beside `or`, and anywhere
  outside such a condition.

```text
x.lid:6:17: n is Some(value) may not fit, so value could not be used here. Use it in the condition of an if or while, joined by and
    const found = n is Some(value)
                  ^
```

## Logic

`not`, `and` and `or` take `Bool` operands and give a `Bool` (`EXPR-015`). There is no
conversion from numbers, texts or options to `Bool`.

`and` and `or` work out their left operand first. When the left of `and` is `false`, or the
left of `or` is `true`, the right operand is not worked out (`EXPR-014`).

## Else for a missing value

`option else other` gives the value inside the option when there is one, and otherwise
works out `other` (`EXPR-030`, `EXPR-031`).

- The left operand is an `Option<T>`. Anything else is refused, because it is always
  there (`EXPR-032`).
- The right operand is a `T`, or one of the expressions that leave: `fail`, `bug`,
  `return`, `break` or `continue`.
- The result has the type `T`.
- `else` groups from right to left, so `typed else saved else "nobody"` tries each in turn
  (`EXPR-033`).
- When there is a value, the right operand is not worked out.
- `else` stands on the line of its left operand.

```text
x.lid:5:26: else gives what to use for None, but n is an Int, which is always there
  fn next(n: Int) -> Int { n else 0 }
                           ^
```

This `else` is an operator. The `else` of an `if` is part of the `if` and is followed by a
block or another `if`.

## Errors: try, fail and bug

```grammar
TryExpr  = "try" Expression .
FailExpr = "fail" Postfix .
BugExpr  = "bug" text .
```

### try

A call that can fail gives either its value or one of the errors after its function's
`fails`. Outside a test, every such call is under a `try` or is the subject of a `match`
(`ERR-004`).

`try expression` has the type and value of the expression. If a call in it gives back an
error, the function that holds the `try` ends at once and gives back the same error
(`ERR-005`).

- One `try` covers every call in the expression that follows it (`ERR-048`).
- It does not reach into braces: not into the block of an `if`, a `match`, a function value
  or a `with`, and not into the braces of a text. Code in braces may run later or not at
  all, so it has its own `try`.
- Each error that a `try` passes on is listed after `fails` on the function around it
  (`ERR-002`).
- A `try` that covers nothing that can fail, or that stands under another `try`, is refused
  (`EXPR-021`).
- A function value that uses `try` can itself fail, with the errors it passes on
  (`EXPR-082`).

```text
x.lid:5:26: nothing after this try can fail
  fn next(n: Int) -> Int { try n + 1 }
                           ^
```

### fail

`fail` is followed, on the same line, by the name of an error, with its values if it holds
any. The function ends and gives back that error (`ERR-001`). The error is listed after
`fails` on the function.

`fail` may also be given a name that `as` made in a `match` on an error. The function then
gives back that error unchanged (`ERR-012`).

### bug

`bug "why"` says that this code should be impossible to reach. Its text is a reason, is
not empty, and may hold values in braces (`FLOW-062`). When it runs, the program treats it
as a bug: see [Bugs](../reference/evaluation.md#bugs). `lidra intent` lists every `bug`
with its reason (`FLOW-063`).

```lidra
goal Failing "Show try, fail, bug and else."

module Failing for Failing

error BadDay(day: Int) "Day {day} is not in the week."

fn name(day: Int) -> Text fails BadDay {
  const names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
  names[day - 1] else fail BadDay(day)
}

fn span(start: Int, finish: Int) -> List<Text> fails BadDay {
  try [name(start), name(finish)]
}

fn shown(day: Int) -> Text {
  match name(day) {
    text => text
    BadDay as problem => problem.message
  }
}

fn weekend(day: Int) -> Bool {
  const text = match name(day) {
    found => found
    BadDay => return false
  }
  text == "Sat" or text == "Sun"
}

fn opening(names: List<Text>) -> Text { names.first() else bug "The week is never empty." }

fn either(typed: Option<Text>, saved: Option<Text>) -> Text { typed else saved else "nobody" }

test name(2) == "Tue"
test name(8) fails BadDay(8)
test span(start: 1, finish: 2) == ["Mon", "Tue"]
test span(start: 1, finish: 9) fails BadDay
test shown(0) == "Day 0 is not in the week."
test weekend(6)
test opening(["Mon"]) == "Mon"
test either(typed: None, saved: Some("Bo")) == "Bo"
```

:::why
Errors are values that a function gives back and lists, never exceptions that pass through
code unseen. `try` marks each place where a function may end early, and the `fails` list
says to every caller what can come out.
:::

## If

```grammar
IfExpr = "if" Expression Block [ "else" ( IfExpr | Block ) ] .
```

The condition is a `Bool` (`EXPR-015`). When it holds, the first block runs. Otherwise the
`else` part runs, if there is one (`APP-056`, `FLOW-001`).

- An `if` with an `else` whose blocks give the same type is an expression of that type. Its
  value is the value of the block that runs (`APP-057`). Numbers of different types are
  widened as in arithmetic.
- An `if` without an `else` gives nothing. It is a statement, and a block of it that ends
  in a value is refused as unused.
- A block that leaves, by `return`, `fail`, `bug`, `break` or `continue`, fits any type.
- `else` stands on the line of the `}` before it, and is followed by `{` or `if`
  (`EXPR-034`).
- The `{` of each block stands on the line of what it belongs to (`EXPR-092`).
- An empty block is refused.
- `=` in a condition is refused with a hint to use `==`.

```text
x.lid:6:16: if n > 9 { "big" } gives nothing, so there is nothing to name
    const word = if n > 9 { "big" }
                 ^
```

## Match

```grammar
MatchExpr = "match" Expression "{" { Branch } "}" .
Branch    = Pattern [ "if" Expression ] "=>" ( Block | Statement ) .
```

A `match` works out its subject once, then runs the first branch whose pattern fits, and
no other (`FLOW-002`). Each branch starts a line. After `=>` comes one statement or a
block. `{}` there is a branch that does nothing (`FLOW-019`).

- Where a branch has `if condition`, the branch is taken only when the pattern fits and the
  condition holds. Otherwise the next branch is tried (`FLOW-015`). The names the pattern
  makes are usable in the condition.
- The branches together fit every value of the subject's type. A branch with a condition
  does not count toward that. The checker shows what is missing (`FLOW-016`,
  `FLOW-017`).
- A branch that no value can reach is refused (`FLOW-018`).
- When every branch gives the same type, the `match` is an expression of that type
  (`APP-057`). A branch that leaves fits any type.
- A `match` on an expression that can fail has a branch for each error it can give back,
  beside the branches for its value (`ERR-006`, `FLOW-020`). The errors are dealt with
  there, so no `try` is written and they are not listed after `fails`.
- A `match` on a call that gives no value has branches for its errors only (`FLOW-021`).

[Patterns](../reference/patterns.md) specifies each kind of pattern, and what it means for
the branches to fit every value.

```lidra
goal Choosing "Show if, match and is as expressions."

module Choosing for Choosing

type Payment = Cash | Card(last4: Text)

fn size(count: Int) -> Text { if count > 9 { "big" } else if count > 0 { "small" } else { "none" } }

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "Paid in cash"
    Card(last4) if last4 == "0000" => "A test card"
    Card(last4) => "Card ending in {last4}"
  }
}

fn second(names: List<Text>) -> Text {
  if names[1] is Some(name) and name != "" { name } else { "nobody" }
}

fn total(prices: List<Int>) -> Int {
  var rest = prices
  var sum = 0
  while rest is [next, ..others] {
    sum += next
    rest = others
  }
  sum
}

test size(12) == "big"
test said(Card("0000")) == "A test card"
test second(["Ann", "Bo"]) == "Bo"
test total([1, 2, 3]) == 6
test Card("1234") is Card(_)
test 7 is 1 to 9
```

## Function values

```grammar
FunctionValue = "fn" "(" [ ValueParams ] ")" Block .
ValueParams   = ValueParam { "," ValueParam } [ "," ] .
ValueParam    = [ "shared" ] lower_name [ ":" Type ] .
```

`fn(names) { body }` is a function without a name. Its type is a function type, written
`fn(Int) -> Int` (see [Types](../reference/types.md)).

- A parameter's type is written, or is taken from the function type that the place
  expects. If neither says it, the function value is refused (`EXPR-080`, `EXPR-081`).
- The result type is never written. The checker works out the result, and the errors the
  function can give back, from the body (`EXPR-082`).
- The body may use every `const`, parameter and function around it. It does not use a
  `var`, a state, or the name that it is being given to (`EXPR-083`). When it is called,
  those names have the values they had when it was made (`EXPR-084`).
- `return` inside it ends the function value, not the function around it (`FLOW-040`).
  `break` and `continue` do not reach a loop outside it (`FLOW-036`).
- A function type with two or more parameters names them, and a call through it names its
  arguments by the rule for all calls (`EXPR-085`).
- A function value is not data. It cannot be compared, be a state, or be a key.

A named function, or an action, is given as a value by its name alone where a function type
is expected.

```lidra
goal Functions "Show functions as values."

module Functions for Functions

fn twice(work: fn(Int) -> Int, start: Int) -> Int { work(work(start)) }

fn join(pick: fn(left: Text, right: Text) -> Text) -> Text { pick(left: "a", right: "b") }

fn adder(by: Int) -> fn(Int) -> Int { fn(n: Int) { n + by } }

fn first_big(numbers: List<Int>) -> Int {
  const pick = fn(n: Int) {
    if n > 100 { return n }
    0
  }
  numbers.map(pick).sum()
}

fn share(people: Int) -> Int fails DivideByZero { try 12.quotient(people) }

fn shares(groups: List<Int>) -> List<Int> fails DivideByZero { try groups.map(share) }

test twice(work: fn(n) { n * 3 }, start: 2) == 18
test join(fn(left, right) { "{right}{left}" }) == "ba"
test adder(2)(3) == 5
test first_big([5, 500]) == 500
test shares([4, 6]) == [3, 2]
test shares([4, 0]) fails DivideByZero
```

```text
x.lid:7:33: seen is a var, so a function value cannot use it. Give its value to a const first
    const bump = fn(n: Int) { n + seen }
                                  ^
```

```text
x.lid:6:28: a function without a name does not say what it gives. Lidra works it out
    const twice = fn(n: Int) -> Int { n * 2 }
                             ^
  try: take -> and the type out
```

## With

```grammar
WithExpr = "with" lower_name "=" Expression { "," lower_name "=" Expression } Block .
```

Some values must be closed when the program has finished with them: a `Reader`, a
`Writer`, an `Editor`, and other values of the standard library and of libraries that say
so. A `with` names such values for the length of its block and closes them when the block
ends.

- Each expression after `=` gives a value that must be closed. A `with` for anything else
  is refused, with a hint to use `const`.
- Such a value is named only by a `with`. It is not named by `const` or `var`, and not put
  in a record, list, map or queue (`FLOW-052`). A function whose result must be closed is
  called only at the head of a `with`, or as the result of another such function
  (`FLOW-053`).
- The names are usable in the block and nowhere after it.
- A `with` gives the value of its block (`FLOW-056`).
- A `with` can fail with every error its opening and its closing can give back
  (`FLOW-054`). It is therefore written `try with ...`, or is the subject of a `match`.
  A `try` before `with` covers the opening expressions and the closing, not the block.

At run time:

1. The opening expressions are worked out in order.
2. The block runs.
3. What the `with` named is closed, the last opened first (`FLOW-050`). This happens
   however the block is left: by its end, by `return`, `break` or `continue`, by an error,
   by a stopped task or by a bug (`FLOW-051`).
4. When both the block and the closing give back an error, the `with` gives back the
   block's (`FLOW-055`).

```text
x.lid:6:3: file holds a Reader, which must be closed, so only a with can name it
    const file = try files.open("a.txt")
    ^
```

## Together

```grammar
TogetherExpr = "together" Block .
```

A `together` block starts each of its statements as a task, and the program goes on past
the block only when every task has ended (`TOG-001`). It gives no value itself.

- Each statement of the block is a `const`, or a call that gives nothing (`TOG-003`).
- A name made by a `const` in the block is usable after the block, and not by the other
  statements of the block (`TOG-002`, `TOG-004`).
- A statement does not give a new value to a `var` from outside the block. One that reads
  such a `var` sees the value it had when the block began (`TOG-005`).
- `return`, `break` and `continue` do not leave the block (`TOG-006`).
- A statement that can fail is written with `try`, and the block gives back the error of
  the failing statement that comes first in the code.

[Tasks and shared values](../reference/concurrency.md) specifies how tasks run, stop and
share values.

```lidra
goal Opening "Show with and together."

module Opening for Opening

fn longest(files: Files, name: Text) -> Int fails NoSuchFile, FileError {
  try with file = files.open(name) {
    var longest_yet = 0
    for line in try file.lines() { longest_yet = most(a: longest_yet, b: line.characters.count) }
    longest_yet
  }
}

fn copy(files: Files, from_name: Text, to_name: Text) fails NoSuchFile, FileError {
  try with source = files.open(from_name), target = files.create(to_name) {
    for line in try source.lines() { try target.write_line(line) }
  }
}

fn sizes(files: Files) -> Int fails NoSuchFile, FileError {
  together {
    const first = try longest(files, name: "a.txt")
    const second = try longest(files, name: "b.txt")
  }
  first + second
}

test {
  const files = Files.mock(["a.txt": "one\nthree", "b.txt": "two"])
  try copy(files, from_name: "a.txt", to_name: "c.txt")
  sizes(files) == 8 and files.read_text("c.txt") == "one\nthree\n"
}
```

```text
x.lid:8:18: sum is made by another line of this together, so it may not be there yet. Put this line after the block
      const more = sum + 1
                   ^
```

## See also

- [Statements](../reference/statements.md)
- [Patterns](../reference/patterns.md)
- [Evaluation, errors and bugs](../reference/evaluation.md)
- [Types](../reference/types.md)
- [Operators](../guide/operators.md)
- [Errors](../guide/errors.md)
