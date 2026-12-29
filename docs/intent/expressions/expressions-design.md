---
prefix: EXPR
---
# Expressions

Status: approved by the owner.

## Context and Design Philosophy

An expression is code that gives a value. This is one of seven designs that make up
phase 3 of the [high-level design](../../high-level-design.md); the
[list of constructs](../constructs.md) shows how they cover other languages. Signs
are used where everyone knows them from school or from every language. Anything
rarer is a word, so nobody has to look a sign up.

## Values written in code

| Value | Written |
|---|---|
| Numbers | `42`, `1_000_000`, `0xFF`, `0b1010`, `0.1`, `1.5e9` |
| Yes or no | `true`, `false` |
| Text | `"Hello, {name}"`, or `"""` for several lines |
| List | `[1, 2, 3]`, `[]` |
| Map | `["apples": 3, "pears": 5]`, `[:]` |
| Range | `1 to 10` includes 10; `0 until 10` stops at 9 |
| Record, case, error | `Line(item: Tea, price: 4.50, quantity: 2)` |
| Function | `fn(order) { order.total }` |

A `"""` text starts on the line after the marks and ends before the closing marks.
Spaces that every line shares at its start are dropped. Braces in a text hold an
expression that gives `Text` or a number, cannot fail, and has no quotes or braces
of its own. The escapes are `\"`, `\\`, `\n`, `\t`, `\r`, `\{`, `\}` and
`\u{1F600}`.

`[]`, `[:]` and `None` take their type from their place, or from the name:
`var basket: List<Line> = []`.

## Operators

Tightest first:

| Signs | Does | Several in a row |
|---|---|---|
| `a.b` `a(b)` `a[b]` | Uses a part, calls, looks up | Left to right |
| `-a` | Negative | |
| `*` `/` | Times, divided by | Left to right |
| `+` `-` | Plus, minus | Left to right |
| `to` `until` | A range | Not allowed |
| `==` `!=` `<` `<=` `>` `>=` `is` | Compares; fits a pattern | Not allowed |
| `not` | The opposite | |
| `and` `or` | Both, either | One kind only |
| `else` | What to use when there is nothing | Right to left |

- Comparisons do not chain. `0 < n < 10` is an error that suggests
  `0 < n and n < 10`.
- `and` and `or` cannot be mixed without parentheses, because people misremember
  which comes first. Both stop as soon as the answer is known.
- Conditions take only a `Bool`; no number or text counts as true.

**Words that take a whole expression.** `try`, `fail`, `bug`, `if` and `match`
stand only where an expression starts: at the start of a statement, after `=`, `=>`,
`return`, `in`, `if`, `while` or `match`, as one value in a call, list or map, or
just inside parentheses. `1 + if ...` is an error that suggests parentheses. `try`
covers everything that can fail up to the end of its expression, but nothing inside
braces. A `try` with nothing to cover, or inside another's reach, is an error.

**Three-part choice.** `if` gives a value, so there is no `? :`:
`const label = if count == 1 { "item" } else { "items" }`.

**When there is nothing.** `else` after an `Option` gives what to use for `None`.
Its right side is worked out only when needed. It is a value of the type inside the
`Option`, or a way out: `fail`, `bug`, `return`, `break` or `continue`.

```
const name = customer.nickname else customer.name
const order = orders[id] else fail NoSuchOrder(id)
counts[word] = (counts[word] else 0) + 1
```

It handles only a missing value; a call that can fail needs `try` or `match`. An
`if`'s own `else` is always followed by `{` or `if`, so the two cannot be confused.

**Fitting a pattern.** `value is pattern` gives a `Bool`, with the patterns of the
[flow design](../flow/flow-design.md). Its names can be used after `and` in the
same condition and in the block that follows:

```
if payment is Card(last4) and last4 != "0000" { charge(last4) }
```

**Comparing.** `==` compares contents, all the way down. It works for all data
except `Float`; two `Float` values are compared with `a.near(other: b, within:
0.001)`. `<` and the rest work on numbers, `Text`, and named types made from
either. `Text` is ordered by Unicode code point, the same on every machine.

**Words in place of rarer signs.** Each is a function on the number. `7.quotient(2)`
divides whole numbers, cut toward zero. `7.remainder(2)` is the remainder, with the sign
of the first number. `a.power(2)` is a power. The bit operations are `bit_and`,
`bit_or`, `bit_xor`, `bit_not`, `shift_left` and `shift_right`.

## Changing a name's value

`=` gives a `var`, a state, or one part of either a new value. `+=`, `-=` and `*=`
do a sum first, and so does `/=` when the checker can see the divisor is not zero.
The formatter turns `n = n + 1` into `n += 1`. Each is a line of its own and gives
no value, so it cannot hide in a condition.

## Calls

Functions, actions, records, cases, errors and views all take their values the
same way: named, in the order declared, and worked out from left to right.

```
resize(photo, width: 800, height: 600)
Line(item: Tea, price: 4.50, quantity: 2)
total(order)
```

The names are there so that a call can be read without opening the function.

- A function with only one value that must be given takes it without a name.
- A parameter can have a value to use when none is given, `quality: Int = 80`. Such
  parameters come last, are always named, and their values are known while building.
- A value whose own name is the parameter's is written once: `photo` above stands for
  `photo: photo`.

Leaving a name out anywhere else is an error that shows the call with its names. One
name means one function: there are no two versions with different parameters.

A function of a standard library type is called on its value, `names.sorted()`. A
function in a program is called by its name, `total(order)`. `courier.send(text)`
calls the function held in a record's field.

## Functions as values

`fn(order) { order.total }` makes a function on the spot. Parameter types are left
out where its place says them. Its result and its errors are worked out from its
body. A named function is given by its name alone:

```
const paid = orders.filter(is_paid).map(fn(order) { order.total })
```

It can use the parameters and `const` values around it, access included. It cannot
use a `var`, an app's state, or its own name. Its type is written `fn(Order) ->
Decimal fails NoPrice`. With two or more parameters the type names them,
`fn(order: Order, count: Int) -> Decimal`, and a call uses those names.

## Lines

A line break ends a statement. It does not inside `( )` or `[ ]`, or when the next
line starts with `.` or `|`:

```
counts.entries()
  .sorted_by(
    fn(entry) { entry.value },
    largest_first: true,
  )
  .take(10)
```

`{` always opens a block. The [language design](../language/language-design.md)
fixes the layout.

A value nobody uses is an error. `const _ = ...` drops one on purpose.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Logic | `and`, `or`, `not` | `&&`, `\|\|`, `!` | One missed `&` changes the meaning in C, and `!` is easy to overlook. Both forms are one token in three public tokenizers |
| Comparisons | Signs | `eq`, `not eq`, `lt`, `gt` | Everyone knows the signs, and each is one token. `not eq` and `lte` are two |
| Whole-number division | `quotient` | `div`, `//` | A reader of `div` may expect a decimal point in the answer |
| Remainder | `remainder` | `%` | `-7 % 3` is 2 in Python and -1 in C, Java and JavaScript. A word can say which |
| Missing value | `else` | `??`, `?.` | Reads aloud, and takes `fail` or `return` on its right. `?.` hides how many things may be missing |
| Pattern test | `is` | Only `match` | Using a value only when it is there would cost a `match` with an empty branch |
| Names in a call | Always, unless there is only one value | Only where two could be swapped; never | The call says what each value is, so an agent need not open the function. One rule covers records too |
| `==` on `Float` | Error | As IEEE 754 | `Float(0.1) + Float(0.2) == Float(0.3)` is false, and nearly always a bug |
| Reach of `try` | Not into braces | Into blocks and function values | Code in braces may run later, or not at all |
| Joining text | Braces | `+` | `+` is only ever a sum |

## Open Questions & Future Decisions

### Deferred
1. Giving a program's own type a meaning for `+` or `<`. Left out until a real
   program needs it.
