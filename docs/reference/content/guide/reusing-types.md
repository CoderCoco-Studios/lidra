---
title: Reusing types
summary: How records share fields and rules with include, how one function works on every record that includes a part, and why Lidra has no inheritance.
---

Many records share a group of fields. An invoice, a letter and a contract each have a date they were made and a date they last changed. Lidra lets you write that group once, as a record of its own, and `include` it in each record that needs it. A function can then be written once for every record that includes the part.

This is Lidra's replacement for inheritance. A record gains fields and rules from its parts, and nothing is ever overridden.

## Including a part

A part is an ordinary record. `include Name`, on a line of its own inside another record, puts the part's fields in that place, in their order:

```lidra
goal Office "Keep the paperwork of a small office."

module Office for Office

type Dated {
  made: Date
  changed: Option<Date>
  rule in_order "Nothing changes before it is made." {
    (changed else made) >= made
  }
}

type Addressed {
  street: Text
  city: Text
}

type Invoice {
  include Dated
  total: Decimal
  rule asks "An invoice asks for something." { total > 0 }
}

type Letter {
  include Dated
  include Addressed
  greeting: Text
}
```

An `Invoice` has three fields: `made`, `changed` and `total`. A `Letter` has five. They are plain fields of the record, made and read like any others:

```lidra
const first = Date(year: 2026, month: 3, day: 1)
const tenth = Date(year: 2026, month: 3, day: 10)
const invoice = Invoice(made: tenth, changed: None, total: 120)

const letter = Letter(
  made: first,
  changed: None,
  street: "1 Mill Lane",
  city: "Leeds",
  greeting: "Dear Ann",
)
```

There is no `invoice.dated.made`: the field is `invoice.made`.

What a record gets from a part:

| From the part | In the record that includes it |
| --- | --- |
| Its fields | Fields of the record, at the place of the `include` line |
| Its rules | Rules of the record. A broken one is named after the record: `Invoice.in_order` |
| The parts it includes itself | Included too |

A part can be imported from another file, and a part can include other parts.

### Rules come along

An `Invoice` keeps the rule `in_order` that `Dated` declares, next to its own rule `asks`. When an invoice is made or copied, the rules of its parts run first, then its own, and the first one that does not hold is the error. This program gives values that break both rules:

```lidra
type Dated {
  made: Int
  rule after_start "Day numbers start at 1." { made >= 1 }
}

type Invoice {
  include Dated
  total: Decimal
  rule asks "An invoice asks for something." { total > 0 }
}

fn main(terminal: Terminal, settings: Settings) {
  const zero = settings.words.count
  match Invoice(made: zero, total: zero) {
    invoice => terminal.print("{invoice.total} {invoice.made}")
    Invoice.after_start as problem => terminal.print(problem.message)
    Invoice.asks as problem => terminal.print(problem.message)
  }
}
```

```console
$ lidra run office.lid
Day numbers start at 1.
```

The `match` has a branch for `Invoice.after_start`, although the rule is written in `Dated`. The error belongs to the type that was being made. [Types with rules](types.md#types-with-rules) explains how these errors arise and when the checker can rule them out during the build.

### What cannot be included

Two parts, or a part and the record itself, cannot have a field of the same name:

```text
office.lid:11:3: Invoice has two fields called made, from Dated and its own
    made: Text
    ^
```

The same holds for two rules of the same name. Lidra does not let the last one win, because two things with one name are seldom the same thing.

Only a record can be a part:

```text
office.lid:8:11: only a record can be included, and Payment is a type with cases
    include Payment
            ^
```

And a record cannot include itself, directly or through others:

```text
office.lid:11:11: Dated includes itself, through Invoice
    include Dated
            ^
```

`include` is a word of the language only at the start of a line inside a record and before a type's name. Anywhere else, including as a field name, it is an ordinary name.

## Functions on a part

A function that needs only the fields of a part is written with a type name limited to that part:

```lidra
fn age<T: Dated>(item: T, today: Date) -> Int { today.days_since(item.made) }

fn label<T: Dated + Addressed>(item: T) -> Text {
  "{item.city}, {item.made.year}"
}
```

`<T: Dated>` reads "any type that is `Dated` or includes it". Inside the function, an `item` of type `T` offers the fields of `Dated` and nothing else. `<T: Dated + Addressed>` asks for both parts.

The first lines of `main` use them:

```lidra
  terminal.print("{invoice.made.day} {invoice.total} {letter.city}")
  terminal.print(
    "{age(item: invoice, today: tenth)} {age(item: letter, today: tenth)}",
  )
  terminal.print(label(letter))
```

```console
$ lidra run office.lid
10 120 Leeds
0 9
Leeds, 2026
...
```

`age` is written once and takes an `Invoice` and a `Letter` alike. `label` takes the `Letter`, which includes both parts, and refuses the `Invoice`:

```text
office.lid:22:18: label needs a type that includes Addressed, and Invoice does not
    terminal.print(label(invoice))
                   ^
  try: include Addressed in type Invoice
```

### A record is not its part

An `Invoice` cannot be given where a `Dated` itself is wanted. The checker shows the function written the right way:

```text
office.lid:18:28: made_on needs a Dated for item, but got an Invoice
    terminal.print("{made_on(invoice)} {invoice.total}")
                             ^
  try: fn made_on<T: Dated>(item: T), which takes whatever includes Dated
```

:::why
If an `Invoice` could be passed as a `Dated`, the function would receive only the dated part, and anything it gave back would be a `Dated` with the total cut off. With `<T: Dated>` the function receives the whole invoice, and can give a whole invoice back.
:::

### Changing a part and giving back the whole

Because `T` stands for the caller's own type, a function on a part can change the part's fields and give back the same type it was given, with every other field as it was:

```lidra
fn touch<T: Dated>(item: T, today: Date) -> T fails T {
  try item.copy(changed: Some(today))
}
```

`copy` gives a new record with the named fields replaced. [Changing data](changing-data.md#copy-with-a-change) covers it. Given an `Invoice`, `touch` gives back an `Invoice` with its `total` untouched.

The function says `fails T`. A copy runs the rules of the record, and `touch` cannot know which rules the caller's type has. After `fails`, a type name limited to a part stands for every rule that the given type can break, and for nothing if it has none. At each call the checker fills it in. The rest of `main`:

```lidra
  match touch(item: letter, today: tenth) {
    touched => terminal.print(
      "{touched.greeting}, changed after {age(item: touched, today: tenth)} days",
    )
    Letter.in_order as problem => terminal.print(problem.message)
  }
  match touch(item: invoice, today: first) {
    _ => terminal.print("changed")
    Invoice.in_order as problem => terminal.print(problem.message)
    Invoice.asks as problem => terminal.print(problem.message)
  }
```

```console
$ lidra run office.lid
...
Dear Ann, changed after 9 days
Nothing changes before it is made.
```

For a `Letter`, `touch` can fail with `Letter.in_order`. For an `Invoice` it can fail with `Invoice.in_order` or `Invoice.asks`, and the `match` must cover both. The second call fails because March 1 is before the day the invoice was made.

Leaving out `try` or `fails T` is a problem:

```text
office.lid:16:48: item.copy(changed: today) can fail with T, and touch does not list it
  fn touch<T: Dated>(item: T, today: Int) -> T { item.copy(changed: today) }
                                                 ^
```

## Seeing what a part offers

In your program's folder, `lidra guide` with the name of a part prints its fields, its rules, each function limited to it, and the records that include it:

```console
$ lidra guide Dated
type Dated {
  made: Date
  changed: Option<Date>
  rule in_order "Nothing changes before it is made." {
    (changed else made) >= made
  }
}

fn age<T: Dated>(item: T, today: Date) -> Int
fn touch<T: Dated>(item: T, today: Date) -> T fails T
fn label<T: Dated + Addressed>(item: T) -> Text

Included by Invoice, Letter
```

Run it before adding a function over a part: the function may exist already.

## Records that look alike

Fields written twice are a common result of generated code. `lidra check` warns when two records of a program have three or more fields of the same names and types that no part gives them:

```console
$ lidra check office.lid
office.lid:11:6: warning: Loan and Hold both have reader, made and due. Put them in a type and include it
  type Hold {
       ^
  or, if they only look alike, say so with a choice under the goal, and keeps with its name after the type's name
  goal Office: Keep the paperwork of a small office.
OK: 1 goal, 1 function, 0 tests
```

It is a warning, and the check carries on. There are two answers.

If the fields mean the same thing in both records, move them to a part and include it.

If the records only look alike, say so. Write a `choice` that gives the reason, and put `keeps` with its name on one of the two types:

```lidra
goal Office "Keep the paperwork of a small office."
  choice apart "A loan and a hold look alike. They are kept apart: a hold has no due date in law."

module Office for Office

type Loan {
  reader: Text
  made: Int
  due: Int
}

type Hold keeps apart {
  reader: Text
  made: Int
  due: Int
  shelf: Text
}
```

The warning is gone, and the next reader learns that the repetition is deliberate.

## Why parts and not inheritance

| Alternative | Why Lidra does not use it |
| --- | --- |
| Inheritance, as in `Invoice extends Document` | One parent rarely fits, a change to it reaches far, and overriding means that a call does not say which code runs |
| A field that holds the part, as in `invoice.dates.made` | It works in Lidra, and is sometimes right. Each function on the part must then be called on the field, and gives back only the part |
| Traits or interfaces | They name functions that each type writes again. The need here is to write the fields and the functions once |

With parts, nothing is replaced. Every field of a record is listed in the record or in a part that it names, and a function limited to a part is one function with one body. A reader can find what runs without knowing which concrete type arrives.

When several kinds of thing need different behavior, not shared fields, use a [type with cases](types.md#types-with-cases) and `match`, or a [record of functions](functions.md#function-types).

## See also

- Next: [Changing data](changing-data.md)
- [Types](types.md), records and rules
- [Functions and calls](functions.md#functions-for-many-types), type names in angle brackets
- [Errors](errors.md), `fails`, `try` and matching on errors
- [Declarations](../reference/declarations.md), the grammar of `type` and `include`
- [Intent](intent.md), `choice` and `keeps`
