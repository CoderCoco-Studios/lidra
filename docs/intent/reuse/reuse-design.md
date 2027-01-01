---
prefix: REUSE
---
# Reusing data types

Status: approved by the owner and built.

## Context and Design Philosophy

Many records share a part: when a thing was made, who owns it, where it goes. Without
a way to share it, an agent writes the same fields and functions again for each, and they
drift apart. In Lidra a type is built out of parts, and a function written for a part
works on every type that has it. There is no parent and no overriding, so what a
type is and does can be read in one place.

## Building a type from parts

```
type Dated {
  made: Date
  changed: Option<Date>
  rule in_order "Nothing changes before it is made." { (changed else made) >= made }
}

type Addressed { street: Text, city: Text }

type Invoice {
  include Dated
  include Addressed
  total: Decimal
}
```

An `Invoice` has five fields: `made`, `changed`, `street`, `city` and `total`. They are its own,
so `invoice.city` reads one, making one names all five, and JSON holds them side by side.

- **Rules come along.** An `Invoice` that breaks `in_order` cannot be made; the error is
  `Invoice.in_order`, with the rule's words.
- **Any record can be a part**, also one from another file, and one that has parts itself.
- **Two parts with a field of the same name are an error**, which names both. Nothing is hidden or
  renamed.
- **A field added to a part is added everywhere**, and the checker then points at every place
  that makes such a value.

## Functions that work on a part

```
fn age<T: Dated>(item: T, today: Date) -> Int { today.days_since(item.made) }

fn touched<T: Dated>(item: T, today: Date) -> T fails T {
  try item.copy(changed: Some(today))
}
```

`T: Dated` means any type that includes `Dated`, and `Dated` itself. The function can use that part's fields
and nothing else. It gives back the type it was given: `touched` of an `Invoice` is an
`Invoice`, with its total untouched. `T: Dated + Addressed` asks for both.

After `fails`, `T` stands for the rules that a `T` can break. For an `Invoice` that
is `Invoice.in_order`, and for a type with no rules it is nothing, so no `try` is needed.

`fn age(item: Dated)` takes only a `Dated`. Giving it an `Invoice` is an error, and the
message shows the form with `T: Dated`.

## When things differ in kind

| Wanted | Write |
|---|---|
| Some fields in common, and the same functions | `include` |
| One list of several kinds | A type with cases: `type Paper = Bill(it: Invoice) \| Note(it: Letter)`, and `match` |
| Fields that every case shares | A record with the shared part and the case: `type Payment { include Dated, how: Method }` |
| Each kind does something in its own way | `match`, or a record of functions, as the [data design](../data/data-design.md) says |

## What an agent sees

`lidra check` warns when two records in a program share three or more fields of the same names and types:
`Invoice and Letter both have made, changed and city. Put them in a type and include it`. A
`choice` under the module line, named by `keeps` on one of the types, answers it where the likeness is an
accident. `lidra guide Dated` lists what a part offers: its fields, its rules, and each function
that takes `T: Dated`.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Sharing fields | Parts, included | Inheritance: `Invoice extends Document` | One parent rarely fits, a change to it reaches far, and overriding means that a call does not say what runs |
| | | A field that holds the part: `invoice.dates.made` | It works today, but each function on the part must be called on the field, and gives back only the part |
| | | Traits or interfaces | They name functions that each type writes again. The need here is to write them once |
| Giving an `Invoice` where a `Dated` is wanted | An error that shows `T: Dated` | The rest is cut off quietly | The result would be a `Dated`, and the total would be lost |
| Same field in two parts | An error | The last one wins | Two things with one name are seldom the same thing |
| Word | `include` | `..Dated`, `with Dated` | It says what happens; `with` already closes files |

## Open Questions & Future Decisions

### Deferred
1. Parts for views and apps. A view is already reused by calling it.
2. Including a part in a type with a type of its own inside, such as `Page<T>`.
