---
title: "Choosing: if and match"
summary: How if and match pick between alternatives, every kind of pattern, and how the checker makes sure a match covers every case.
---

Lidra has two ways to choose. `if` picks by a condition that is true or false. `match` picks by the shape of a value, and the checker makes sure that every possible value has a branch. Both are expressions: each gives the value of the branch that ran.

## if

```lidra
module Till "Take payment for tea."

fn size(cups: Int) -> Text {
  if cups <= 0 {
    "none"
  } else if cups == 1 {
    "one"
  } else if cups < 6 {
    "a few"
  } else {
    "a tray"
  }
}

fn main(terminal: system.Terminal) {
  const cups = 4
  if cups > 3 { terminal.print("Bring a tray") }
  terminal.print(size(cups))
  terminal.print(size(0))
}
```

```console
$ lidra run till.lid
Bring a tray
a few
none
```

The condition has no parentheses and must be a `Bool`. The braces are always written, and the `{` stands at the end of the line of its `if` or `else`:

```text
till.lid:5:13: { goes at the end of this line
    if cups > 3
              ^
```

`else` is followed by a block or by another `if`, and by nothing else: `expected { or if, but found terminal`.

### if as an expression

An `if` with an `else` gives a value, so it can stand after `=`, as a function's result, or as an argument:

```lidra
const size = if n > 9 { "big" } else { "small" }
```

Both branches must give the same type:

```text
till.lid:5:16: this if gives a Text, but its else gives an Int
    const word = if cups > 3 { "tray" } else { 0 }
                 ^
```

An `if` without an `else` gives nothing, because there would be no value when the condition is false. It can only stand as a statement:

```text
till.lid:5:16: if cups > 3 { "tray" } gives nothing, so there is nothing to name
    const word = if cups > 3 { "tray" }
                 ^
```

A block that does nothing is a problem. `if cups > 3 {} else { ... }` is reported as `this if does nothing`. Turn the condition round instead.

### Testing one shape with is

When you care about one shape of a value and not the others, `if` with [`is`](operators.md#is-for-testing-a-pattern) is shorter than a `match`:

```lidra
if names[1] is Some(second) { terminal.print(second) }
if payment is Card(last4) and last4 != "0000" {
  terminal.print("ends {last4}")
}
```

The names that the pattern makes can be used after `and` and inside the block.

## match

`match` takes a value and a list of branches. Each branch is a pattern, `=>`, and what to do. The first branch whose pattern fits runs, and no other.

```lidra
type Payment = Cash | Card(last4: Text) | Voucher(code: Text, worth: Decimal)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "Paid in cash"
    Card(last4) if last4 == "0000" => "A test card"
    Card(last4) => "Card ending {last4}"
    Voucher(worth: 0, code: _) => "An empty voucher"
    Voucher(code, worth) => "Voucher {code}, worth {worth}"
  }
}

fn main(terminal: system.Terminal) {
  terminal.print(said(Cash))
  terminal.print(said(Card("0000")))
  terminal.print(said(Card("4242")))
  terminal.print(said(Voucher(code: "TEA5", worth: 0)))
  terminal.print(said(Voucher(code: "TEA5", worth: 5)))
}
```

```console
$ lidra run till.lid
Paid in cash
A test card
Card ending 4242
An empty voucher
Voucher TEA5, worth 5
```

After `=>` stands one expression or statement, or a block in braces for more. A `match` used as an expression gives the value of its branch, and every branch must give the same type: `this branch gives an Int, but an earlier one gives a Text`.

### match covers every case

A `match` must have a branch for every value its subject can have. Leave a case out, and the checker names it:

```text
till.lid:6:3: this match has no branch for Voucher
    match payment {
    ^
```

This is the main reason to model alternatives as [cases](types.md#types-with-cases). When you add a case to a type, the checker lists every `match` in the program that has to decide what to do with it. Avoid a `_` branch on your own types where you can: it would silently swallow the new case.

A branch with a condition does not count toward coverage, because the condition may not hold:

```text
till.lid:6:3: this match has no branch for Card
    match payment {
    ^
```

The same check works on shapes that have no finite list of cases. A `match` on a number or a text needs a branch that fits anything, and a `match` on a list needs both the empty list and a branch for longer ones:

```text
till.lid:4:3: this match has no _ branch for every other number
    match score {
    ^
```

```text
till.lid:4:3: this match has no branch for longer lists, such as [first, ..rest]
    match names {
    ^
```

### Branches that can never run

A branch that earlier branches already cover completely is a problem too, since it is either dead code or a mistake in the order:

```text
till.lid:9:5: this branch can never be reached
      Card(last4) => "Card ending {last4}"
      ^
```

## Patterns

A pattern describes a shape and can give names to parts of the value. The same patterns work before `=>` in a `match` and after `is`.

| Pattern | Fits | Makes names |
| --- | --- | --- |
| `0`, `"help"`, `true` | A value equal to it | No |
| `1 to 9`, `50 until 70` | A whole number in the range | No |
| `other` | Anything | `other`, for the whole value |
| `_` | Anything | No |
| `Cash` | That case | No |
| `Card(last4)` | That case | One for each field listed |
| `"add {title}"` | A text of that form | One for each part in braces |
| `[]`, `[only]`, `[first, ..rest]` | A list of that shape | One for each item named, and the rest |
| `A \| B` | What either pattern fits | No |
| `pattern as name` | What the pattern fits | `name`, for the whole value |
| `pattern if condition` | What the pattern fits, when the condition holds | As the pattern |

### Names and cases

A pattern that starts with a small letter is a new name that fits anything. A pattern that starts with a capital is a case, or an error, that must exist. The first letter decides, which is why Lidra [fixes the capitals of names](values.md#how-names-are-spelled). A misspelt case is therefore an unknown name, and never a silent catch-all:

```text
till.lid:7:5: a Payment has no case called Cahs
      Cahs => "Paid in cash"
      ^
  try: Cash
```

A name in a pattern is always new. It cannot reuse a name already visible, so a pattern cannot compare against an existing `const` by naming it. To compare with a value that is not a literal, use a condition: `n if n == limit => ...`.

### Fields of a case

Inside the parentheses of a case, fields are fitted by name, not by position:

| Written | Means |
| --- | --- |
| `Voucher(code, worth)` | Name the fields `code` and `worth` |
| `Voucher(worth: 0, code: _)` | Fit the field `worth` against the pattern `0`, and ignore `code` |
| `Voucher(code: label)` | Name the field `code` as `label`. Fields not listed fit anything |
| `Card(last4)`, `Card("0000")`, `Card(_)` | A case with exactly one field takes one pattern without a field name |

A plain name that is not a field is a problem:

```text
till.lid:8:13: Voucher has no field called a. To name a field something else, write field: a
      Voucher(a, b) => "Voucher {a}, worth {b}"
              ^
```

:::why
Fitting fields by name means that a pattern keeps its meaning when a field is added to the case or moved. With positions, adding a field in the middle would quietly change what every pattern binds.
:::

Patterns nest. A field can be fitted against any pattern, including another case, a range, or a pattern with `as`:

```lidra
type Payment = Cash | Card(last4: Text)

type Sale = Paid(how: Payment, cents: Int) | Refund(cents: Int)

fn describe(sale: Sale) -> Text {
  match sale {
    Paid(how: Card(last4), cents) => "{cents} by card {last4}"
    Paid(how: Cash, cents: 0 to 99 as small) => "{small} in coins"
    Paid(cents, how: _) => "{cents} in cash"
    Refund(cents) as whole => {
      const back = -cents
      if whole == Refund(0) { "nothing back" } else { "{back}" }
    }
  }
}
```

Records have no pattern of their own. Read a record's fields with a dot, and match on the field that has cases.

### Numbers and ranges

```lidra
fn grade(score: Int) -> Text {
  match score {
    0 => "nothing"
    1 to 49 => "fail"
    50 until 70 => "pass"
    70 | 71 | 72 => "just a merit"
    n if n > 100 => "impossible"
    _ => "merit"
  }
}

fn main(terminal: system.Terminal) {
  for score in [0, 30, 50, 71, 90, 101] { terminal.print(grade(score)) }
}
```

```console
$ lidra run till.lid
nothing
fail
pass
just a merit
merit
impossible
```

Branches are tried from the top, so `101` reaches the branch with the condition before the final `_`.

### Text patterns

A text pattern with parts in braces fits a text that holds the fixed parts in order, and names what stands between them:

```lidra
fn reply(line: Text) -> Text {
  match line {
    "help" | "?" => "Type: add <title>, or done <number>"
    "add {title}" => "Added {title}"
    "move {title} to {place}" => "Moved {title} to {place}"
    "{name}@{host}" => "Mail for {name} at {host}"
    "" => "Type something"
    other => "Did not understand {other}"
  }
}

fn main(terminal: system.Terminal) {
  terminal.print(reply("help"))
  terminal.print(reply("add buy tea"))
  terminal.print(reply("move buy tea to tomorrow to see"))
  terminal.print(reply("ann@example.com"))
  terminal.print(reply("dance"))
}
```

```console
$ lidra run till.lid
Type: add <title>, or done <number>
Added buy tea
Moved buy tea to tomorrow to see
Mail for ann at example.com
Did not understand dance
```

The rules of fitting:

- The text must start with the pattern's first fixed part if the pattern starts with one, and end with its last fixed part if it ends with one.
- Each named part takes as little text as it can, and the last named part takes what is left. In the third call, `title` is `buy tea` and `place` is `tomorrow to see`.
- Two named parts cannot touch, because nothing would say where one ends: `{a} and {b} touch, so nothing says where one ends`.

Text patterns, together with `split`, `after` and `before` on a `Text`, do the work that regular expressions do elsewhere. Lidra has no regular expressions of its own.

### List patterns

```lidra
fn shape(names: List<Text>) -> Text {
  match names {
    [] => "nobody"
    [only] => "only {only}"
    [first, second] => "{first} and {second}"
    [first, ..rest] => "{first} and {rest.count} others"
  }
}
```

```console
$ lidra run till.lid
nobody
only Ann
Ann and Bo
Ann and 2 others
```

`[a, b]` fits a list of exactly two items. `[first, ..rest]` fits a list of at least one item and names the list of the others `rest`. Write `.._` to drop them. The `..` part comes last: `.. comes last in a list`. Items can themselves be patterns, as in `[Digits(value), ..rest]`.

### Either of two patterns

`A | B` fits what either side fits. Because only one side fits, neither side can make a name:

```text
till.lid:8:5: patterns joined by | make no names, because only one of them fits
      Card(last4) | Gift(last4) => last4
      ^
```

### Conditions on a branch

`if condition` after a pattern adds a test that can use the names the pattern made. When the pattern fits and the condition does not hold, the next branch is tried.

## match as a statement

A `match` can stand on a line of its own, with branches that do something and give nothing. `{}` is allowed after `=>` as a branch that does nothing, which is the one place an empty block may stand:

```lidra
  for sale in sales {
    terminal.print(describe(sale))
    match sale {
      Paid(how: Cash, cents) => cash += cents
      Paid(how: Card(_), cents) => cards += cents
      Refund(_) => {}
    }
  }
```

An `Option` and a `Bool` are matched like any type with cases:

```lidra
  match note {
    Some(text) => terminal.print(text)
    None => terminal.print("no note")
  }
  match cash > cards {
    true => terminal.print("mostly cash")
    false => terminal.print("mostly cards")
  }
```

## Matching on something that can fail

When the subject of a `match` is a call that can fail, the branches cover the result and each error the call lists:

```lidra
  const number = match Int(typed) {
    n => n
    NotANumber => 0
  }
```

[Errors](errors.md#dealing-with-an-error-match) covers this form.

## How a match runs

A `match` on a type with cases reads which case it is once, whatever the number of branches, and a `match` on a text compares letters only for fixed texts of the right length. A long `match` is not a chain of comparisons, so there is no reason to order branches for speed.

## See also

- Next: [Repeating: for and while](repeating.md)
- [Types](types.md#types-with-cases), declaring types with cases
- [Operators](operators.md#is-for-testing-a-pattern), `is` and `else`
- [Errors](errors.md), matching on errors
- [Patterns](../reference/patterns.md), the exact grammar and rules
- [Statements](../reference/statements.md), `if` and `match` in full
