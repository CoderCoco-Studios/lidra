---
title: Types
summary: The built-in types, and how to declare records, types with cases, named types and types with rules that the program checks.
---

Every value in Lidra has a type, known before the program runs. The built-in types cover numbers, text, truth values and collections. You declare your own types with one word, `type`, in three shapes: a record with fields, a type that is one of several cases, and a named type that wraps another type. Any of the three can carry rules that the program checks each time a value is made.

Lidra has no classes, no null and no untyped value. This page shows what stands in their place.

## The built-in types

| Type | Holds | Written |
| --- | --- | --- |
| `Int` | Whole numbers, 64 bits | `42` |
| `Decimal` | Exact decimal numbers, 34 significant digits | `2.50` |
| `Float` | Binary floating-point numbers, 64 bits | `const f: Float = 0.1` |
| `Int8`, `Int16`, `Int32`, `UInt8`, `UInt16`, `UInt32`, `UInt64`, `Float32` | Numbers of a fixed smaller size | `const b: UInt8 = 200` |
| `Bool` | `true` or `false` | `true` |
| `Text` | Unicode text | `"tea"` |
| `Bytes` | Raw bytes | See [Bytes](../library/bytes.md) |
| `List<T>` | Items in order | `["a", "b"]` |
| `Map<K, V>` | Values looked up by key | `["tea": 3]`, empty `[:]` |
| `Set<T>` | Each item once | `Set([1, 2])` |
| `Option<T>` | A value that may be missing | `Some("note")` or `None` |

The [standard library](../library/index.md) adds types such as `Date`, `Duration` and `Json`, all declared with the forms on this page.

## Numbers

```lidra
module Shop "Take orders for tea."

fn run(terminal: system.Terminal, settings: system.Settings)
  fails DivideByZero, TooBig
{
  const people = settings.words.count + 2
  const whole = 7
  const exact = 0.1 + 0.2
  const quick: Float = 0.1
  const sum = quick + 0.2
  const half = 7 / 2
  const each = try 7 / people
  const small: Int8 = 100
  const wider = small + small
  const byte = try UInt8(people)
  const level: UInt8 = (people * 200).clamp()
  terminal.print("{whole} {exact} {sum} {half} {each} {wider} {byte} {level}")
  terminal.print("{7.quotient(2)} {7.remainder(2)} {2.power(10)}")
  const as_float = Float(whole)
  const back = try 2.75.whole()
  const mixed = whole + 0.5
  terminal.print("{as_float} {back} {mixed}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    DivideByZero | TooBig as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run shop.lid
7 0.3 0.30000000000000004 3.5 3.5 200 2 255
3 1 1024
7 2 7.5
```

The output shows the main facts about numbers.

**`Decimal` is the default for a number with a point.** `0.1 + 0.2` is exactly `0.3`. Sums, differences and products of `Decimal` values are exact while the result fits in 34 digits, and rounded to the nearest, ties to even, beyond that. `Float` is there for speed and for libraries that need it, and you ask for it by type. The `Float` sum above shows the usual binary rounding.

**`/` always gives a `Decimal`.** `7 / 2` is `3.5`, not `3`. Whole-number division is `7.quotient(2)`, and the remainder is `7.remainder(2)`.

**Division can fail.** Dividing by a value that the checker cannot see is not zero can give back the error `DivideByZero`, so it needs `try` or a `match`. Dividing by a written number other than zero cannot fail and takes no `try`. [Errors](errors.md) explains `try`.

**`Int` never wraps.** A sum, difference or product too large for an `Int` is a bug: the program stops and reports the line.

```console
$ lidra run shop.lid
shop.lid:5:3: big += big is too big for an Int
  module Shop: Take orders for tea.
```

Where overflow is a real possibility that you want to handle, `a.plus(b)`, `a.minus(b)` and `a.times(b)` give back the error `TooBig` instead.

**Number types mix only where nothing is lost.** A small whole number widens to `Int`, any whole number widens to `Decimal`, and `Float32` widens to `Float`. So `whole + 0.5` is a `Decimal`. Every other mix needs an explicit conversion:

```text
shop.lid:6:20: + cannot mix a Float and a Decimal. Convert one, such as Float(b)
    terminal.print("{a + b}")
                     ^
```

### Smaller number types

The fixed-size types exist to save space in large lists and to match the types of libraries in other languages. A list of `UInt8` stores one byte for each item.

Arithmetic on the types smaller than 64 bits gives an `Int`, so `small + small` above is `200` and does not overflow an `Int8`. Storing a number in a smaller type is always visible:

```text
shop.lid:5:24: small holds a UInt8, but this gives an Int
    const small: UInt8 = count
                         ^
  try: try UInt8(count)
```

| Write | Effect |
| --- | --- |
| `try UInt8(n)` | Gives back the error `TooBig` when `n` does not fit |
| `const level: UInt8 = n.clamp()` | Stores the nearest value the type can hold |

A literal that fits, such as `const small: Int8 = 100`, needs neither.

:::why
Adding two bytes is a common way to overflow by accident, so small-number arithmetic gives an `Int` and the check happens once, where the result is stored. Wrapping round silently gives wrong answers without saying so.
:::

### Comparing a Float

`==` and `!=` do not accept a `Float`, or a value that holds one:

```text
shop.lid:6:21: == cannot compare a Float, because two sums that should be equal rarely are. Use near
    terminal.print(if a + b == 0.3 { "same" } else { "different" })
                      ^
  try: a.near(other: b, within: 0.001)
```

[Numbers](../library/numbers.md) lists everything each number type can do.

## Text

A `Text` holds Unicode. It has two lengths, and you choose one by name:

```lidra
fn main(terminal: system.Terminal) {
  const word = "naïve 👍🏽"
  terminal.print("{word.characters.count} {word.bytes.count}")
}
```

```console
$ lidra run shop.lid
7 15
```

`characters` counts what a reader sees (grapheme clusters, so the thumbs-up with a skin tone is one), and `bytes` counts UTF-8 bytes. There is no plain `length`:

```text
shop.lid:5:25: a Text has no length, because languages count it differently. Use characters.count for what a reader sees, or bytes.count
    terminal.print("{word.length}")
                          ^
```

[Names and values](values.md#text) covers how text is written, and [Text](../library/text.md) what it can do.

## Reading a number from text

A type's name called with a `Text` reads a value from it, and can fail:

```lidra
fn main(terminal: system.Terminal) {
  const typed = "42"
  const number = match Int(typed) {
    n => n
    NotANumber => 0
  }
  terminal.print("{number}")
}
```

`Int(text)` and `Decimal(text)` give back the error `NotANumber` for text that is not a number. The `match` has one branch for the value and one for the error. Conversions between number types use the same form: `Float(whole)` cannot fail, `UInt8(n)` can, and a `Decimal` becomes an `Int` with `.whole()`, which drops the part after the point.

## Lists, maps, sets and options

```lidra
fn main(terminal: system.Terminal) {
  const names = ["Ann", "Bo"]
  const stock = ["tea": 3, "cake": 12]
  const seen = Set([1, 2, 2, 3])
  const note: Option<Text> = Some("no sugar")
  const first = names[0] else "nobody"
  const ninth = names[9] else "nobody"
  const teas = stock["tea"] else 0
  const said = note else "nothing"
  terminal.print("{names.count} {stock.count} {seen.count}")
  terminal.print("{first} {ninth} {teas} {said}")
}
```

```console
$ lidra run shop.lid
2 2 3
Ann nobody 3 no sugar
```

A list and a map are both written in square brackets. A map has a colon between each key and value, and the empty map is `[:]`. Positions in a list count from 0. A map and a set keep their keys and items in the order they were first added. Keys of a map and items of a set must be types that `==` works on.

### Nothing is an Option

Lidra has no null. A value that may be missing has the type `Option<T>`, which is either `Some(value)` or `None`. Looking up a position in a list or a key in a map gives an `Option`, because the item may not be there. The checker does not let you use the inside of an `Option` without saying what happens when it is `None`. There are three ways to say it:

| Form | Use it when |
| --- | --- |
| `names[0] else "nobody"` | A fallback value will do. The right side can also be `fail`, `bug`, `return`, `break` or `continue` |
| `if names[0] is Some(first) { ... }` | You need the value only when it is there |
| `match found { Some(name) => ...  None => ... }` | Both cases need code |

[Operators](operators.md#else-for-a-missing-value) covers `else`, and [Choosing](choosing.md) covers `is` and `match`.

## Records

A record has named fields.

```lidra
type Payment = Cash | Card(last4: Text) | Voucher(code: Text, worth: Decimal)

type Order {
  buyer: Text
  note: Option<Text>
  payment: Payment
}

fn describe(order: Order) -> Text {
  const how = match order.payment {
    Cash => "cash"
    Card(last4) => "card ending {last4}"
    Voucher(code, worth) => "voucher {code} worth {worth}"
  }
  "{order.buyer} pays by {how}"
}

fn main(terminal: system.Terminal) {
  const first = Order(buyer: "Ann", note: None, payment: Cash)
  const second = Order(
    buyer: "Bo",
    note: Some("No sugar"),
    payment: Card("4242"),
  )
  const third = Order(
    buyer: "Cy",
    note: None,
    payment: Voucher(code: "TEA5", worth: 5),
  )
  terminal.print(describe(first))
  terminal.print(describe(second))
  terminal.print(describe(third))
  terminal.print(if first == second { "same" } else { "different" })
  terminal.print(second.note else "no note")
}
```

```console
$ lidra run shop.lid
Ann pays by cash
Bo pays by card ending 4242
Cy pays by voucher TEA5 worth 5
different
No sugar
```

You make a record by calling its type's name with a value for every field, named and in order, by the same rule as [a function call](functions.md#arguments-carry-names). You read a field with a dot. Two records are equal when all their fields are equal.

Every field must be given:

```text
shop.lid:9:17: Order needs a value for note
    const first = Order(buyer: "Ann")
                  ^
```

A field cannot declare a default value:

```text
shop.lid:5:16: a field has no value of its own, so that every place that makes a record decides
    count: Int = 1
                 ^
```

:::why
When you add a field to a record, the checker points at every place that makes one. A default would let those places compile unchanged, with a value nobody chose for them.
:::

A record has no methods. A function that works on an `Order` takes it as a parameter, as `describe` does. To change a record, see [Changing data](changing-data.md). To share fields between records, see [Reusing types](reusing-types.md).

## Types with cases

A type with cases is exactly one of the alternatives it lists. It is called a sum type, a tagged union or an enum with data elsewhere.

```lidra
type Payment = Cash | Card(last4: Text) | Voucher(code: Text, worth: Decimal)
```

A case with no fields is written by its name alone: `Cash`. A case with fields is made like a record: `Voucher(code: "TEA5", worth: 5)`, or `Card("4242")` when there is one field. A long list of cases can start each on its own line with a leading `|`.

You take a case apart with `match`, which must cover every case. Add a fourth kind of payment, and the checker points at every `match` that does not handle it. [Choosing](choosing.md#match-covers-every-case) shows the message.

Cases are how Lidra models "one of several kinds of thing". There are no interfaces to implement and no subclasses: the type lists every kind in one place, and each function decides what to do for each.

### Cases with the same name

Two types can each have a case called `Cash`. Where the place says which type is wanted, the bare name is enough. Otherwise write the type before it:

```lidra
type Payment = Cash | Card(last4: Text)
type Drawer = Cash | Coupons

fn main(terminal: system.Terminal) {
  const paid: Payment = Cash
  const other = Drawer.Cash
  terminal.print(if paid is Cash { "cash" } else { "card" })
  terminal.print(if other is Coupons { "coupons" } else { "cash" })
}
```

```text
shop.lid:7:16: Cash is a case of Payment and of Drawer
    const paid = Cash
                 ^
  try: Payment.Cash or Drawer.Cash
```

### Types that contain themselves

A case can hold the type it belongs to. That is how trees are written:

```lidra
type Tree<T> = Leaf | Branch(left: Tree<T>, item: T, right: Tree<T>)
```

A type may contain itself through a case, an `Option` or a collection, and it needs at least one case that does not, so that a value can end. A record that directly holds itself could never be made:

```text
shop.lid:3:6: a Station would hold another Station without end. Let it end with an Option, a list or a case
  type Station {
       ^
```

Functions over such types call themselves, which [Repeating](repeating.md#functions-that-call-themselves) covers. Things that point at each other in a circle, such as stations on a map, use a [Pool](pointers.md).

## Named types

A named type gives a new name, and a meaning, to an existing type. It is called a newtype elsewhere.

```lidra
type Cents: Int "Money, in whole cents."
type Grams: Int "The weight of loose tea."

fn total(price: Cents, count: Int) -> Cents { Cents(price.value * count) }
```

The sentence in quotes is the type's goal. You make a value with `Cents(250)` and reach the inside with `.value`.

A named type is a different type from the one it wraps and from every other named type. That is its purpose: the checker stops a weight from being used as a price, and prints what each type was declared to mean.

```text
shop.lid:10:33: total needs a Cents for price, but got a Grams
    terminal.print("{total(price: bag, count: 2).value}")
                                  ^
  Cents: Money, in whole cents.
  Grams: The weight of loose tea.
```

A plain number is not accepted either, even a literal:

```text
shop.lid:8:33: total needs a Cents for price, but got an Int
    terminal.print("{total(price: 250, count: 2).value}")
                                  ^
  try: Cents(250)
```

Two values of one named type made from a number or a text can be compared with `<` and `>`. Arithmetic works on the inside: write `Cents(a.value + b.value)`, because `+` on two `Cents` is refused with `+ needs numbers, but got a Cents`.

Lidra has no type aliases. A second name for the same type would let the two be mixed, and keeping them apart is the reason to name them.

## Types with rules

A type can state a rule with code. The program runs the rule each time a value of the type is made, so a value that breaks it cannot exist.

```lidra
type Email: Text "Where a receipt goes."
  rule has_at "An email address has an @." { value.contains("@") }

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

fn send(terminal: system.Terminal, typed: Text) {
  match Email(typed) {
    email => terminal.print("Sent to {email.value}")
    Email.has_at as problem => terminal.print(problem.message)
  }
}
```

```console
$ lidra run shop.lid
...
Sent to ann@example.com
An email address has an @.
```

In a named type the rule's code refers to the wrapped value as `value`. The code in braces gives a `Bool`.

Making a value of a type with rules can fail. The error is named `Type.rule`, here `Email.has_at`, and its message is the rule's sentence. You handle it like any other error: with a branch in a `match`, as above, or by passing it on with `try` and listing it after `fails`:

```lidra
fn run(terminal: system.Terminal, settings: system.Settings)
  fails Percent.in_range
{
  const share = try Percent(settings.words.count + 200)
  terminal.print("{share.value}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    Percent.in_range as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run shop.lid
From 0 to 100.
```

Ignoring the possibility is a problem: `Percent(settings.words.count) can fail with Percent.in_range, and main does not list it`.

### Rules checked while building

When every value given is written in the code, or is a `const` worked out during the build, the checker runs the rules itself. A value that passes cannot fail and needs no `try`: `Percent(50)` is an ordinary expression. A value that breaks a rule never reaches a running program:

```text
shop.lid:7:17: this breaks rule in_range of Percent: From 0 to 100.
    const share = Percent(150)
                  ^
```

### Rules in a record

A record's rules stand after its fields and can use every field by name:

```lidra
type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
  rule not_long "A trip lasts at most 30 days." { to_day - from_day <= 30 }
}

fn plan(from_day: Int, to_day: Int) -> Text {
  match Trip(from_day, to_day) {
    trip => "Away for {trip.to_day - trip.from_day} days"
    Trip.in_order as problem => problem.message
    Trip.not_long => "Too long"
  }
}

fn main(terminal: system.Terminal) {
  terminal.print(plan(from_day: 3, to_day: 9))
  terminal.print(plan(from_day: 9, to_day: 3))
  terminal.print(plan(from_day: 1, to_day: 90))
}
```

```console
$ lidra run shop.lid
Away for 6 days
A trip never ends before it starts.
Too long
```

The rules run in the order written, and making the record fails with the first one that does not hold. The same rules run when the record is [copied with a change](changing-data.md#copy-with-a-change).

:::why
A rule about a value belongs in the value's type because the type is the one thing every use of the value passes through. A function that receives an `Email` does not check it again, and cannot forget to. This is also why a `const` or `var` takes no `rule` of its own.
:::

## Types with type parameters

A record or a type with cases can leave a type open, named in angle brackets:

```lidra
type Page<T> {
  items: List<T>
  number: Int
}

type Tree<T> = Leaf | Branch(left: Tree<T>, item: T, right: Tree<T>)

fn main(terminal: system.Terminal) {
  const page = Page(items: ["tea", "cake"], number: 1)
  const tree: Tree<Int> = Branch(left: Leaf, item: 3, right: Leaf)
  terminal.print("{page.items.count} on page {page.number}")
  terminal.print(if tree is Leaf { "empty" } else { "not empty" })
}
```

The type is written with its parameters where a type is expected (`Tree<Int>`), and never in the expression that makes a value. [Functions for many types](functions.md#functions-for-many-types) covers the same idea for functions.

## Reasons on a type

A type can carry intent of its own between its first line and its brace: a `goal`, `rule` and `choice` lines, and `keeps`. A named type takes `choice` lines after its sentence. [Intent](intent.md#where-a-reason-can-stand) lists what each place takes.

## Data and what is not data

Most values are data: they can be compared, stored in an app's state, put in a queue, and worked out at build time. A few kinds of value are not data: a function, a view, an access such as `system.Files`, a queue, a value that must be closed, and any record or case with a field that is one of those. The checker names the field that is the reason when something that must be data is not.

## See also

- Next: [Reusing types](reusing-types.md)
- [Changing data](changing-data.md), giving a record or collection a new value
- [Choosing](choosing.md), taking cases apart with `match` and `is`
- [Types](../reference/types.md), the exact rules for every type
- [Declarations](../reference/declarations.md), the grammar of `type`
- [Standard library overview](../library/index.md), the types the library adds
