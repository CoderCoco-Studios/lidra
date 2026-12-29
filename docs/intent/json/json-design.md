---
prefix: JSON
---
# JSON

Status: approved by the owner.

## Context and Design Philosophy

JSON is how Lidra saves what an app remembers and talks to web services. Text from
outside is not to be trusted, so reading it gives a value of the type asked for,
with every rule kept, or an error that says where it went wrong. No half-read
value exists.

The compiler writes the reading and writing code for each type that needs it.
Nobody writes it by hand, and nothing looks at types while the program runs.

## Reading and writing

```
type Story {
  id: Int
  title: Text
  posted: Date
  by: Option<Text>
}

fn stories_in(answer: Text) -> List<Story> fails BadJson {
  try Json.read(answer)
}
```

`Json.read` takes its type from the place that wants the value. `Json.write(value)`
gives the text, and `Json.write(value, tidy: true)` puts each field on its own line. Any
type made only of data works. An access, a function or a queue does not, and the checker says which field is in the way.

`error BadJson(at: Text, why: Text)` says where: `stories[3].posted: "soon" is not a
date`.

## How each type is written

| Lidra | JSON |
|---|---|
| `Bool`, `Text` | The same |
| Whole numbers, `Decimal` | A number, with every digit |
| `Float` | A number. `NaN` and infinity are a bug on writing |
| `Some(x)`, `None` | `x`, and the field left out |
| `List`, `Set` | A list |
| `Map` with keys of text, or a type made from text | An object |
| Other maps | A list of `{"key": ..., "value": ...}` |
| Record | An object with its field names |
| Named type | The value inside |
| A case that holds nothing: `Waiting` | `"Waiting"` |
| A case that holds something: `Done(on)` | `{"Done": {"on": "2027-01-05"}}` |
| `Date`, `Time` and their kin | Their [text](../time/time-design.md) |
| `Duration` | Seconds, as a number |
| `Bytes` | Text in base64 |

What is written always reads back as an equal value, and one value is always
written the same way.

## What reading accepts

| In the text | Happens |
|---|---|
| A field the type does not have | Ignored. Services add fields without warning |
| A field that is missing | `None` where the type allows it, otherwise `BadJson` |
| `null` | As a missing field |
| `3.0` for an `Int` | 3. `3.5` fails |
| A number too large, or with over 34 digits | Fails. It is never rounded |
| The same field twice | Fails |
| A value that breaks a type's rule | Fails, with the rule's words |
| Text after the end | Fails |
| Lists inside lists over 500 deep | Fails, so that no text can crash the program |

Numbers keep all their digits, where JavaScript would round a long id.

## Names a service chose

Many services write `postedOn` where Lidra writes `posted_on`. `Json.read(answer,
names: Camel)` matches the two for the whole text, and `Json.write` takes the
same. `Exact` is the default. The third is `Dashed`, for `posted-on`.

## Text of any shape

Where no type fits, ask for a `Json`:

```
export type Json =
  | Null
  | Flag(on: Bool)
  | Number(value: Decimal)
  | Words(text: Text)
  | Items(items: List<Json>)
  | Fields(fields: Map<Text, Json>)
```

`answer.at("user").at("name")` steps in, and gives `Null` where there is nothing.
`Json.read(from: part)` turns a part into a type. A service whose
cases look unlike Lidra's is read this way, in a function that shows how they
map. A type's field may also be a `Json`, for the one part that varies.

## Saved by an older version

An app that remembers more than it used to must still open yesterday's file.

- `Json.read` into an app's state gives a missing `state` its starting value. So
  `state color: Color = Blue` can be added freely.
- A record has no starting values. A field added later is an `Option`, or
  `load` reads the old record under its own type and turns it into the new one.
- Renaming or removing a field loses what it held. A test that reads text in the
  last version's shape guards against that.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Who writes the code | The compiler | Written by hand for each type | It is dull, long, and wrong in small ways |
| Unknown fields | Ignored | Fail | A service adding a field would stop every program that uses it |
| Missing fields | Fail | An empty value | An empty name looks like a real one |
| Numbers | Every digit | As JavaScript reads them | Ids of 17 digits and money would change quietly |
| Cases | The case's name around its fields | A `type` field inside | A case may have its own field of that name |
| Other formats | None built in | A general way to describe formats | One is used nearly everywhere; the rest are libraries |

## Open Questions & Future Decisions

### Deferred
1. Reading a text too large for memory, piece by piece.
