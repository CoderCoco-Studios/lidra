---
title: Patterns
summary: The grammar and meaning of every pattern used by match and is, how names are made, and how the checker proves that a match covers every value.
---

A pattern describes a shape that a value may have, and may give names to parts of the
value. Patterns stand in two places: before `=>` in a branch of a
[`match`](../reference/expressions.md#match), and after
[`is`](../reference/expressions.md#fitting-a-pattern-with-is). A value fits a pattern or it
does not. When it fits, the names the pattern makes hold parts of the value.

## Grammar

```grammar
Pattern       = LonePattern { "|" LonePattern } [ "as" lower_name ] .
LonePattern   = "_" | lower_name | "true" | "false"
              | NumberPattern | RangePattern | TextPattern
              | CasePattern | ListPattern
              | "(" Pattern ")" .
NumberPattern = [ "-" ] number .
RangePattern  = NumberPattern ( "to" | "until" ) NumberPattern .
TextPattern   = text .
CasePattern   = [ upper_name "." ] name [ "(" [ FieldPattern { "," FieldPattern } [ "," ] ] ")" ] .
FieldPattern  = [ lower_name ":" ] Pattern .
ListPattern   = "[" [ Pattern { "," Pattern } ] [ "," ] [ RestPattern [ "," ] ] "]" .
RestPattern   = ".." ( lower_name | "_" ) .
```

A pattern is checked against the type of the value it is fitted to. The checker refuses a
pattern that no value of that type could fit by its kind, such as a list pattern for a
number.

| Pattern | Fits | Names |
| --- | --- | --- |
| `_` | Anything | Nothing |
| `other` | Anything | The whole value |
| `0`, `-3`, `1.5` | A number equal to it | Nothing |
| `1 to 9`, `0 until 10` | A number in that range | Nothing |
| `true`, `false` | That `Bool` | Nothing |
| `"quit"` | A text equal to it | Nothing |
| `"add {title}"` | A text of that form | Each name in braces |
| `Cash`, `Card(last4)`, `Some(n)` | That case | What its field patterns name |
| `Declined(code)` | That error, in a `match` on something that can fail | What its field patterns name |
| `[]`, `[a, b]`, `[first, ..rest]` | A list of that shape | What its item patterns and its rest name |
| `A \| B` | What either fits | Nothing |
| `pattern as name` | What the pattern fits | The whole value |

## Names and wildcards

A name that starts with a small letter is a new name. It fits anything and holds the
value. `_` fits anything and names nothing (`FLOW-003`).

A name that starts with a capital is never a new name. It is a case of the value's type, or
an error. One that is neither is refused, so a misspelled case cannot silently catch
everything (`FLOW-004`).

- A name a pattern makes is new at that place, like any other local name: it differs from
  every parameter, local name, function and constant usable there.
- It is usable in the branch's condition and body, or, for `is`, where
  [the rules of `is`](../reference/expressions.md#fitting-a-pattern-with-is) allow.
- It is used. An unused one is refused, with the advice to write `_`.

```text
x.lid:8:5: count is already a parameter on line 5, and one name means one thing
      count => count
      ^
```

```text
x.lid:11:5: a Payment has no case called Coupon
      Coupon => "coupon"
      ^
```

:::why
The first letter already tells a case from a value everywhere else in Lidra, so patterns
need no extra mark for new names. A case that is misspelled is an unknown case, never a
catch-all that hides the mistake.
:::

## Numbers and ranges

A number pattern fits a value equal to it. A range pattern fits a number from its first
bound to its second, with the second included for `to` and left out for `until`
(`FLOW-005`). The bounds are literals, each with an optional `-`.

A `match` on a number always needs a branch that fits every other number, because no list
of literals and ranges covers them all (`FLOW-017`).

```text
x.lid:6:3: this match has no _ branch for every other number
    match count {
    ^
```

## Text

A text pattern without braces fits a text equal to it, character for character.

A text pattern with braces fits a text that holds the pattern's fixed parts in order
(`FLOW-006`):

- If the pattern starts with a fixed part, the text starts with it. If the pattern ends
  with a fixed part, the text ends with it.
- Each brace holds a new name, or `_`. Nothing else stands in the braces of a pattern.
- Each name takes as little text as it can, and the last name takes what is left. So
  `"{key}={_}"` fitted to `color=red=blue` names `color`.
- A name may take the empty text.
- Two braces do not touch, because nothing would say where one ends (`FLOW-007`).

Every name has the type `Text`. To read a number out of a text, fit the text and then
convert the part, as in `Int(amount)`.

A `match` on a text needs a branch that fits every other text (`APP-055`).

```text
x.lid:7:5: {left} and {right} touch, so nothing says where one ends
      "{left}{right}" => left
      ^
```

```text
x.lid:7:5: braces in a pattern hold a new name, or _
      "{user.name}" => "x"
      ^
```

:::why
A pattern takes a text apart the same way a text literal puts one together. For the simple
commands and formats that most programs read, this replaces regular expressions with
something the checker can test for unreachable branches.
:::

## Cases

A case pattern names a case of a choice type, and may fit the values the case holds. The
type's name may stand before the case with a dot, as in `Payment.Cash`. `Some` and `None`
are the cases of `Option`.

Fields are fitted by name, not by position (`FLOW-008`):

- A plain name fits the field of that name and names its value: `Gift(left)`.
- `field: pattern` fits that field against the pattern: `Gift(left: 0)`, or
  `Gift(left: amount)` to give the value another name.
- The field patterns may come in any order.
- Fields that are not listed fit anything.
- Where the case has exactly one field, one pattern may stand without a field name:
  `Card("0000")`, `Some(0)`, `Card(_)` (`FLOW-009`).
- For a case with two or more fields, a plain name that is not a field, or any other
  pattern without a field name, is refused (`FLOW-010`).
- A case pattern with no parentheses fits the case whatever it holds.

A record type has no cases, so it has no pattern. Fit a record with a name, and read its
fields with a dot.

```text
x.lid:10:10: Gift has no field called name. To name a field something else, write field: name
      Gift(name, amount) => "{name} {amount}"
           ^
```

```text
x.lid:10:10: Gift has 2 fields, so this pattern needs a field's name
      Gift("X", 0) => "empty"
           ^
```

:::why
A pattern that names its fields keeps its meaning when a field is added to the case or the
fields are reordered. A pattern by position would silently start fitting a different
field.
:::

## Errors

In a `match` whose subject can fail, a branch may be for an error (`FLOW-020`). An error
pattern is written like a case pattern: the error's name, and optionally patterns for its
values by name.

- The branches for the value come from the patterns above. The branches for errors name
  errors that the subject can give back.
- Every error the subject can give back has a branch (`ERR-006`).
- `Error as name` gives the error itself a name. The name has the error's fields and
  `message`, its words with its values filled in (`ERR-011`).
- Where `as` follows several errors joined by `|`, the name has the type `Error`, which
  has `message` and no other field (`ERR-013`).
- `fail name` with such a name gives the error back unchanged (`ERR-012`).
- The error of a rule in a type is named by the type and the rule: `Email.has_at`.

```text
x.lid:12:3: this match has no branch for Declined
    match charge(amount) {
    ^
```

## Lists

A list pattern fits a list by its length and its items (`FLOW-011`).

- `[]` fits the empty list.
- `[a, b]` fits a list of exactly as many items as it has patterns, each item fitting its
  pattern.
- `[a, ..rest]` fits a list of at least as many items as there are patterns before `..`.
  `rest` names the list of the other items. `.._` drops them.
- `..` comes last (`FLOW-012`).
- Item patterns are any patterns, including list patterns and text patterns.

A `match` on a list covers every list when it has a branch that fits anything, or both
`[]` and a branch of the shape `[name, ..rest]` (`FLOW-017`).

```text
x.lid:6:3: this match has no branch for longer lists, such as [first, ..rest]
    match numbers {
    ^
```

```text
x.lid:7:6: .. comes last in a list
      [..rest, last] => last
       ^
```

## Alternatives

`A | B` fits what either pattern fits (`FLOW-013`). Because only one of them fits, the
alternatives make no names. To name the value, follow the alternatives with `as`.

```text
x.lid:9:5: patterns joined by | make no names, because only one of them fits
      Cash | Card(last4) => "paid"
      ^
```

## Naming the whole value

`pattern as name` fits what the pattern fits and names the whole value (`FLOW-014`). `as`
applies to everything before it, including alternatives: `Declined | Offline as problem`.
Parentheses limit it: `Gift(left: 0 to 5 as little)` names only the field.

## Covering every value

The branches of a `match` must fit every value of the subject's type (`FLOW-016`). The
checker proves this while checking, so adding a case to a type points at every `match`
that has no answer for it.

| Subject | Covered when |
| --- | --- |
| A choice type, `Option` | Every case has a branch, or a branch fits anything. A case whose branches all fit only some of its values is not covered |
| `Bool` | `true` and `false`, or a branch that fits anything |
| A number, a `Text` | A branch that fits anything |
| A list | A branch that fits anything, or `[]` and `[name, ..rest]` |
| Any other type | A branch that fits anything |
| Something that can fail | Its value as above, and every error it lists |

Two more rules:

- A branch with an `if` condition does not count, because the condition may not hold.
- A branch that no value can reach, because earlier branches without conditions fit all
  that it fits, is refused (`FLOW-018`).

```text
x.lid:8:3: this match has no branch for Card
    match payment {
    ^
```

```text
x.lid:6:3: this match has no branch for Some(false)
    match found {
    ^
```

```text
x.lid:11:5: this branch can never be reached
      Card(_) => "card"
      ^
```

## How a match runs

A `match` works out its subject once. It then tries the branches from the top, and runs
the first whose pattern fits and whose condition, if it has one, holds (`FLOW-002`,
`FLOW-015`). Fitting a pattern has no effect other than making names.

The compiled program does not test the branches one by one where it can do better. A
`match` on a choice type reads which case it is once (`FLOW-022`), and a `match` on a text
compares characters only for fixed texts of the right length (`FLOW-023`). The result is
always the same as trying the branches in order.

## Example

```lidra
goal Shapes "Show every kind of pattern."

module Shapes for Shapes

type Payment = Cash | Card(last4: Text) | Gift(code: Text, left: Decimal)

error Declined(code: Int) "The bank said no: {code}."
error Offline "The bank cannot be reached."

fn size(count: Int) -> Text {
  match count {
    0 => "none"
    1 to 9 => "few"
    -5 until 0 => "owed"
    10 | 11 => "about ten"
    other if other > 1000 => "too many"
    _ => "many"
  }
}

fn command(line: Text) -> Text {
  match line {
    "quit" | "exit" => "bye"
    "add {title}" => "adding {title}"
    "move {item} to {place}" => "{item} goes to {place}"
    "{key}={_}" => "setting {key}"
    _ => "unknown"
  }
}

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Card(last4: "0000") => "a test card"
    Card(last4) => "card {last4}"
    Gift(left: 0) => "an empty gift card"
    Gift(code, left: 0 to 5 as little) => "gift card {code} with only {little}"
    Gift(code: _) as gift => describe(gift)
  }
}

fn describe(payment: Payment) -> Text { if payment is Gift(left) { "a gift card with {left}" } else { "not a gift" } }

fn shape(numbers: List<Int>) -> Text {
  match numbers {
    [] => "empty"
    [only] => "just {only}"
    [first, second] => "{first} and {second}"
    [first, ..rest] => "{first} and {rest.count} more"
  }
}

fn switch(on: Bool, level: Option<Int>) -> Text {
  match level {
    None => "unset"
    Some(0) => "off"
    Some(n) if on => "on at {n}"
    Some(_) => "waiting"
  }
}

fn charge(amount: Int) -> Int fails Declined, Offline {
  if amount > 100 { fail Declined(51) }
  if amount < 0 { fail Offline }
  amount
}

fn outcome(amount: Int) -> Text {
  match charge(amount) {
    paid => "paid {paid}"
    Declined(code: 51) => "not enough money"
    Declined(code) => "declined with {code}"
    Offline as problem => problem.message
  }
}

fn retry(amount: Int) -> Int fails Declined, Offline {
  match charge(amount) {
    paid => paid
    Declined | Offline as problem => fail problem
  }
}

test size(-3) == "owed"
test size(9) == "few"
test size(11) == "about ten"
test command("add milk") == "adding milk"
test command("move tea to top shelf") == "tea goes to top shelf"
test command("color=red=blue") == "setting color"
test said(Card("0000")) == "a test card"
test said(Gift(code: "X1", left: 2.5)) == "gift card X1 with only 2.5"
test said(Gift(code: "X1", left: 20)) == "a gift card with 20"
test shape([4, 5, 6]) == "4 and 2 more"
test switch(on: true, level: Some(3)) == "on at 3"
test outcome(500) == "not enough money"
test outcome(-1) == "The bank cannot be reached."
test retry(-1) fails Offline
```

```console
$ lidra test shapes.lid
OK: 1 goal, 9 functions, 14 tests (14 run)
```

## See also

- [Expressions](../reference/expressions.md)
- [Statements](../reference/statements.md)
- [Types](../reference/types.md)
- [Choosing: if and match](../guide/choosing.md)
- [Errors](../guide/errors.md)
