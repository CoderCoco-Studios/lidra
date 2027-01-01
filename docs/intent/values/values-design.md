---
prefix: VAL
---
# Values

Status: approved by the owner.

## Context and Design Philosophy

The standard library is what every Lidra program can use without importing it. It
has five parts: the functions on values here, [time](../time/time-design.md),
[JSON](../json/json-design.md), what lies [outside](../outside/outside-design.md)
the program, and the elements of [screens](../screens/screens-design.md).

An agent new to Lidra guesses a function's name before it looks one up. So a name
is the plain word a reader would say, one job has one name on every type, and a
wrong guess gets a message that gives the right one. The library stays small: what
one line of a loop says as clearly is left out.

It is written in Lidra wherever that is quick enough, and in C where it is not.

## Names

**Nothing needs an import.** Most programs use a few of these names, and a list of
imports for them would say nothing.

**A program's own name wins.** `Date`, `Page` or `Request` is a likely name for a
program's own type. Where a file declares or imports such a name, it means the
file's own there. A few names mean the same in every file and cannot be reused:

- the basic types, `Option`, `List`, `Map` and `Set`;
- the kinds of access, such as `system.Files` and `system.Clock`;
- the errors that access gives back, such as `FileError`.

**One job, one name.**

| Job | Name | On |
|---|---|---|
| How many | `count` | `List`, `Map`, `Set`, `Bytes` |
| Whether one is there | `contains` | `List`, `Set`, `Map` by key, `Text` |
| One more | `add` | `List`, `Set` |
| Make text to read | `to_text` | Numbers, dates, `Bytes` |
| Read text | The type's name: `Int(text)`, `Date.read(text)` | Numbers; types whose name already takes fields |
| Change a copy in one place | `replace` | `List`, `Text` |
| First few, all but the first few | `take`, `drop` | `List` |

A function never changes the value it is called on. It gives a new one, which costs
no copy when nobody else holds the old, as the [memory
design](../memory/memory-design.md) says.

**Guesses from other languages.** The tool holds the common names of other
languages for each job here. `names.push(x)` gives: `a List cannot push. try:
add`. The same goes for `length`, `append`, `reduce`, `toString` and the rest. The
list grows with each mistake seen in the agent trial.

## Text

| Function | Gives |
|---|---|
| `characters`, `bytes` | A list of what a reader would count; the text as `Bytes` |
| `words()`, `lines()`, `split(by:)` | Its parts |
| `trimmed()`, `lowercase()`, `uppercase()` | A tidied copy |
| `contains`, `starts_with`, `ends_with`, `is_empty` | `Bool` |
| `replace(each:, with:)` | Every place changed |
| `after(part)`, `before(part)` | `Option<Text>`: what follows or comes before the first place |
| `padded(to:, with:)`, `padded_end(to:, with:)` | At least that many characters |
| `is_digit()`, `is_letter()`, `is_space()` | Whether every character is one |

Text patterns in a `match`, such as `"add {title}"`, do most of what other
languages use regular expressions for.

## Numbers

| Function | On | Gives |
|---|---|---|
| `quotient`, `remainder`, `power` | Whole numbers, `Decimal` | As the [expressions design](../expressions/expressions-design.md) says |
| `round(places:)`, `floor()`, `ceiling()` | `Decimal`, `Float` | `round` takes a half to the even digit, as banks do |
| `whole()` | `Decimal`, `Float` | An `Int`, with what follows the point dropped, or `fail TooBig` |
| `size()` | All | The number without its sign |
| `least(a:, b:)`, `most(a:, b:)` | All with an order | One of the two |
| `within(low:, high:)` | All | The nearest number in that range |
| `to_text(places:, grouped:)` | All | `1,234.50` |
| `to_text(base:)`, `Int.read(text:, base:)` | `Int` | Hexadecimal and others |
| `sqrt`, `sin`, `cos`, `tan`, `exp`, `log`, `Float.angle(up:, across:)` | `Float` | `sqrt` also on `Decimal`, to 34 digits |

`Float` functions may differ in the last digit between systems unless Lidra
brings its own, so it does: G5 asks for the same results everywhere.

## Collections

| Function | On | Gives |
|---|---|---|
| `first()`, `last()`, `list[at]` | `List` | `Option<T>` |
| `take(n)`, `drop(n)`, `reversed()`, `joined(other)` | `List` | A list |
| `insert(at:, item:)`, `remove(at:)`, `replace(at:, by:)` | `List` | A list, or `fail NoSuchItem` |
| `map`, `filter`, `sorted`, `sorted_by` | `List` | A list |
| `find(fn)`, `place_of(item)` | `List` | `Option` of the item, or of its position |
| `any(fn)`, `all(fn)` | `List` | `Bool` |
| `sum()`, `largest()`, `smallest()` | Lists of numbers, or of things with an order | `0` for an empty sum; otherwise `Option` |
| `grouped_by(fn)` | `List` | `Map<K, List<T>>` |
| `without_repeats()` | `List` | The first of each |
| `pieces(of:)` | `List` | Lists of at most that many |
| `paired(with:)` | `List` | `List<Pair<A, B>>`, or a bug where the counts differ |
| `flat()` | `List<List<T>>` | `List<T>` |
| `keys()`, `values()`, `entries()`, `remove(key)`, `joined(other)` | `Map` | `joined` takes the other's value where both have a key |
| `both(other)`, `either(other)`, `without(other)`, `remove(item)` | `Set` | A set |

Positions start at 0, as in most languages.

`fold` is left out: a `for`
that changes a `var` says the same in words an agent already writes.

## Sorting by several things

```
orders.sorted_by_each([
  rising(fn(order) { order.customer }),
  falling(fn(order) { order.total }),
])
```

This sorts by customer, and each customer's orders by total, largest first. Each line
goes from smallest to largest, or back, and may have a key of another type. A later line matters only where all before it are
equal. `rising` and `falling` give a `Rank<T>`, which can be kept in a `const` and used again.

**Equal things keep their order** in `sorted_by` and `sorted_by_each`. `stable: false` gives that up for speed: `orders.sorted_by(price,
stable: false)`. In a [trial](../../trials/sorting/README.md) it took from 0.4 to 0.8 of the time. The result is still the same on
every run and system. `sorted()` has no such choice: equal items cannot be told apart, so it
always takes the quicker way.

## Bytes

`bytes[at]`, `take`, `drop`, `joined`; `to_text()`, which fails with `NotText`
when they are not UTF-8; `to_base64()`, `to_hex()` and reading each back; and
`sha256()` with `sealed_with(key:)` (HMAC), which most web services ask for.

File formats keep whole numbers in a few bytes, and differ in which end comes first. So both
calls say it: `Bytes.from_number(number: 500, size: 2, order: Big)` gives `01 f4`, and
`bytes.number(at: 0, size: 2, order: Big)` gives `Some(500)`. `order` is `Big` or `Little`, for
the end that comes first. `signed: true` reads a number that may be negative.
`Bytes.from_list([80, 75, 3, 4])` makes bytes from numbers from 0 to 255. A number that
does not fit is a mistake in the program, and stops it.

## Left out

| Left out | Instead |
|---|---|
| Regular expressions | Text patterns and `split`. A library in another language, from phase 6 |
| Encryption, passwords | A library. A mistake here is silent and harms people |
| CSV, XML, YAML, Markdown, zip | Libraries |
| Databases | SQLite as a C library, phase 6 |
| Words in the reader's language: months, plurals, sorting names | Deferred |
| Matrices and statistics | Libraries |

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Sorting by several things | A list of keys, each with its direction | A function that compares two items | Agents often write one that contradicts itself, and a sort then gives nonsense |
| | | Several sorts, last key first | It works today, but reads backwards |
| Order of equal things | Kept, unless the call says otherwise | Quickest by default | A list that jumps around between two sorts looks like a mistake |
| Reaching the library | Every name is there | An import for each name | An import says why a program needs an outside thing. These have no why |
| A name used twice | The file's own wins | Error for every library name | `Date` and `Request` are too useful to take away, and the file shows its own |
| Size of the library | Small, each job once | Everything Python has | Each extra name is one more an agent must choose between |
| Regular expressions | Out | In, checked while building | Hard to read and to check, and patterns do the common cases. Kept open if the agent trial shows the need |
| Rounding a half | To the even digit | Away from zero | Sums of many rounded numbers stay fair |
| Pairs | A record with `left` and `right` | Tuples | Names say what each half is |

## Open Questions & Future Decisions

### Deferred
1. Formatting for a reader's language and country.
2. Regular expressions, after the agent trial.
