---
title: JSON
summary: Reading JSON text into typed values, writing values as JSON, the Json type for text of any shape, and the BadJson error.
---

JSON is how a Lidra program saves what it remembers and talks to web services. `Json.write` turns a value into JSON text, and `Json.read` turns text into a value of the type you ask for, with every rule of that type kept, or fails with an error that says where the text went wrong. A half-read value never exists.

The compiler writes the reading and writing code for each type that needs it. You write no code for a type, and nothing inspects types while the program runs.

Everything here is a plain function: it needs no access and runs the same everywhere.

## How to read the signatures

Signatures are shown as the library declares them in `core.lid`. `fn Json..write` with two dots is a function of the type itself, called as `Json.write(...)`. `fn Json.at` with one dot is a method of a value, called as `answer.at("user")`. `<T: Data>` means the function works for any type `T` that is made only of data.

## Summary

| Name | Kind | Does |
| --- | --- | --- |
| [`Json.write`](#jsonwrite) | Function | Gives the JSON text of a value |
| [`Json.read`](#jsonread) | Function | Reads a text into the type the place asks for |
| [`Json.read` with `from:`](#jsonread_part) | Function | Reads a part of a `Json` value into a type |
| [`Json`](#json) | Type | JSON of any shape: `Null`, `Flag`, `Number`, `Words`, `Items`, `Fields` |
| [`Json.at`](#jsonat) | Method | Steps into a field |
| [`Json.at_place`](#jsonat_place) | Method | Steps into a list |
| [`Names`](#names) | Type | How field names are spelled: `Exact`, `Camel`, `Dashed` |
| [`BadJson`](#badjson) | Error | Where reading failed, and why |

The examples are fragments of two programs, `stories.lid` and `shapes.lid`, each followed by what it prints. They use these types:

```lidra
type Story {
  id: Int
  title: Text
  posted: Date
  by: Option<Text>
  stage: Stage
  tags: Set<Text>
  read_in: Duration
  score: Decimal
}

type Stage = Draft | Done(on: Date, checked_by: Text)
```

## How each type is written

| Lidra | JSON |
| --- | --- |
| `Bool`, `Text` | The same |
| Whole numbers, `Decimal` | A number, with every digit |
| `Float` | A number. `NaN` and infinity are a bug on writing |
| `Some(x)` | `x` |
| `None` | The field is left out. Inside a list it is `null` |
| `List`, `Set` | A list |
| `Map` with keys of text, or of a type made from text | An object |
| Other maps | A list of `{"key": ..., "value": ...}` |
| Record | An object with its field names, in the order they are declared |
| Named type | The value inside |
| A case that holds nothing: `Draft` | `"Draft"` |
| A case that holds something: `Done(on, checked_by)` | `{"Done": {"on": "2027-01-07", "checked_by": "Bo"}}` |
| `Date`, `Time`, `TimeOfDay`, `LocalTime`, `YearMonth`, `MonthDay`, `YearWeek` | Their [text](time.md#summary) |
| `Duration` | Seconds, as a number |
| `Bytes` | Text in base64 |
| `Json` | What it holds |
| `Pool` | An object that reads back with every `Ref` finding what it found before |

What is written always reads back as an equal value, and one value is always written the same way (`JSON-003`).

:::why
A case is written as its name around its fields, not as a `type` field inside the object, because a case may have its own field of that name.
:::

## Functions

### Json.write

```lidra
fn Json..write<T: Data>(value: T, tidy: Bool = false, names: Names = Exact) -> Text
```

Gives the JSON text of a value.

Without `tidy` the text is on one line with no spaces. With `tidy: true` each field and item is on a line of its own, two spaces deeper than what holds it. `names` says how field names are spelled, see [`Names`](#names).

It cannot fail. Writing a `Float` that is `NaN` or infinite, or a value more than 500 deep, is a bug.

```lidra
const story = Story(
  id: 7,
  title: "Tea",
  posted: Date(year: 2027, month: 1, day: 5),
  by: None,
  stage: Draft,
  tags: Set(["hot"]),
  read_in: 90.seconds,
  score: 4.50,
)
terminal.print(Json.write(story))
```

```text
{"id":7,"title":"Tea","posted":"2027-01-05","stage":"Draft","tags":["hot"],"read_in":90,"score":4.5}
```

`by` is `None`, so its field is left out.

```lidra
const done = Story(
  id: 12345678901234567,
  title: "Milk",
  posted: Date(year: 2027, month: 1, day: 6),
  by: Some("Ann"),
  stage: Done(on: Date(year: 2027, month: 1, day: 7), checked_by: "Bo"),
  tags: Set([]),
  read_in: 2.minutes,
  score: 0.1,
)
terminal.print(Json.write(done, tidy: true))
```

```text
{
  "id": 12345678901234567,
  "title": "Milk",
  "posted": "2027-01-06",
  "by": "Ann",
  "stage": {
    "Done": {
      "on": "2027-01-07",
      "checked_by": "Bo"
    }
  },
  "tags": [],
  "read_in": 120,
  "score": 0.1
}
```

Maps, bytes and times of day:

```lidra
terminal.print(Json.write(["a": 1, "b": 2]))
terminal.print(Json.write([Seat(row: 1, seat: 2): "Ann"]))
terminal.print(Json.write("PK".bytes))
terminal.print(Json.write([true, false]))
terminal.print(Json.write(TimeOfDay(hour: 9, minute: 30)))
```

```text
{"a":1,"b":2}
[{"key":{"row":1,"seat":2},"value":"Ann"}]
"UEs="
[true,false]
"09:30:00"
```

### Json.read

```lidra
fn Json..read<T: Data>(text: Text, names: Names = Exact) -> T fails BadJson
```

Gives the value of type `T` that a JSON text stands for.

`Json.read` takes its type from the place that wants the value: the function's result, or the type written on a name.

```lidra
fn stories_in(answer: Text) -> List<Story> fails BadJson {
  try Json.read(answer)
}
```

```lidra
const back = try stories_in(Json.write([story, done]))
if back == [story, done] { terminal.print("read back equal") }
```

```text
read back equal
```

Text from outside is not trusted. Reading accepts and refuses the following (`JSON-012` to `JSON-015`):

| In the text | Happens |
| --- | --- |
| A field the type does not have | Ignored. Services add fields without warning |
| A field that is missing, or `null` | `None` where the type has an `Option`, `Null` where it has a `Json`, otherwise `BadJson` |
| `3.0` for an `Int` | 3 |
| `3.5` for an `Int` | Fails |
| A number too large for its type, or with over 34 digits | Fails. A number is never rounded |
| The same field twice in one object | Fails |
| A value that breaks a rule of its type | Fails, with the rule's words |
| Text after the end | Fails |
| Values more than 500 deep | Fails, so that no text can crash the program |

Numbers keep every digit. An id of 17 digits reads back as it was, where JavaScript would round it.

Fails: [`BadJson(at, why)`](#badjson) when the text is not JSON or a value does not fit its type.

This function reads a `User` with a `name: Text` and an `age: Option<Int>`, and gives the error's words when it fails:

```lidra
fn user_in(text: Text) -> Text {
  const read: User = match Json.read(text) {
    user => user
    BadJson as problem => return problem.message
  }
  "{read.name}, {read.age else 0}"
}
```

```lidra
terminal.print(user_in("\{\"name\": \"Bo\"\}"))
terminal.print(user_in("\{\"name\": \"Bo\", \"age\": null\}"))
terminal.print(user_in("\{\"name\": \"Bo\", \"age\": 3.0\}"))
terminal.print(user_in("\{\"name\": \"Bo\", \"age\": 3.5\}"))
terminal.print(user_in("\{\"name\": \"Bo\", \"age\": 99999999999999999999\}"))
terminal.print(user_in("\{\"name\": \"Bo\", \"name\": \"Cy\"\}"))
terminal.print(user_in("\{\"name\": \"Bo\"\} and more"))
terminal.print(user_in("\{\"name\": 5\}"))
terminal.print(user_in("\{\"name\": \"Bo\""))
terminal.print(user_in("hello"))
```

```text
Bo, 0
Bo, 0
Bo, 3
age: 3.5 is not a whole number
age: 99999999999999999999 is too big or too small
name: it is there twice
the top: more follows the end: and
name: 5 is not a text
the top: the text ends too soon
the top: hello is not an object
```

:::note
In a text in Lidra code, `{` and `}` hold a value. The braces of JSON are written `\{` and `\}`, as in the calls above.
:::

The checker refuses a `Json.read` whose place asks for no type, and JSON of anything that is not data (`JSON-002`, `JSON-005`, `JSON-010`):

```console
$ lidra check no_type.lid
...
no_type.lid:13:20: nothing here says what to read. Give the name a type, such as const tasks: List<Task> = try Json.read(text)
    const read = try Json.read("[1, 2]")
                     ^
  module NoType: Show JSON that the checker refuses.
no_type.lid:14:18: JSON holds only data, and a Job's run is a function
    terminal.print(Json.write(Job(
                   ^
  module NoType: Show JSON that the checker refuses.
no_type.lid:18:18: JSON writes None as null, so an Option<Option<Int>> would not read back as it was
    terminal.print(Json.write(Maybe(twice: None)))
                   ^
  module NoType: Show JSON that the checker refuses.
no_type.lid:19:18: JSON holds only data, and a system.Terminal is not data
    terminal.print(Json.write(terminal))
                   ^
  module NoType: Show JSON that the checker refuses.
```

:::why
An unknown field is ignored because a service that adds a field would otherwise stop every program that uses it. A missing field fails because an empty name looks like a real one.
:::

### Json.read_part

```lidra
fn Json..read_part<T: Data>(from: Json, names: Names = Exact) -> T fails BadJson
```

Gives the value of type `T` that a part of a [`Json`](#json) value stands for. You call it as `Json.read(from: part)`: a `Json.read` whose input is named `from` reads a `Json`, not a text.

It accepts and refuses what `Json.read` does.

Fails: [`BadJson(at, why)`](#badjson).

```lidra
const user: User = try Json.read(from: answer.at("user"))
terminal.print(user.name)
```

```text
Ann
```

## Json

```lidra
export type Json = Null | Flag(on: Bool) | Number(value: Decimal) | Words(text: Text) | Items(items: List<Json>) | Fields(fields: Map<Text, Json>)
```

A `Json` value holds JSON of any shape. Ask for one where no type of your own fits, or give a record a field of type `Json` for the one part that varies.

| Case | Holds | JSON |
| --- | --- | --- |
| `Null` | Nothing | `null` |
| `Flag(on)` | A `Bool` | `true`, `false` |
| `Number(value)` | A `Decimal` | A number |
| `Words(text)` | A `Text` | A string |
| `Items(items)` | A `List<Json>` | A list |
| `Fields(fields)` | A `Map<Text, Json>` | An object |

You take one apart with `match`, as any choice type:

```lidra
fn said(json: Json) -> Text {
  match json {
    Null => "nothing"
    Flag(on) => if on { "yes" } else { "no" }
    Number(value) => "the number {value}"
    Words(text) => "the text {text}"
    Items(items) => "{items.count} items"
    Fields(fields) => "{fields.count} fields"
  }
}
```

Writing a `Json` gives the text it holds:

```lidra
terminal.print(Json.write(answer.at("tags")))
terminal.print(Json.write(Fields(["ok": Flag(true), "n": Number(1.5)])))
```

```text
["a",true,null,2.5]
{"ok":true,"n":1.5}
```

An `Option` directly around a `Json` is refused by the checker, since `null` would stand for two values.

### Json.at

```lidra
fn Json.at(name: Text) -> Json
```

Gives the field of that name, and `Null` where this is no object or has no such field. So steps can follow each other without a test between them.

### Json.at_place

```lidra
fn Json.at_place(position: Int) -> Json
```

Gives the item at that position of a list, the first being 0, and `Null` where this is no list or has no such item.

```lidra
const answer: Json = try Json.read(
  "\{\"user\": \{\"name\": \"Ann\", \"age\": 9\}, \"tags\": [\"a\", true, null, 2.50]\}",
)
terminal.print(said(answer))
terminal.print(said(answer.at("user")))
terminal.print(said(answer.at("user").at("name")))
terminal.print(said(answer.at("tags").at_place(1)))
terminal.print(said(answer.at("tags").at_place(2)))
terminal.print(said(answer.at("tags").at_place(3)))
terminal.print(said(answer.at("tags").at_place(9)))
terminal.print(said(answer.at("nobody").at("name")))
```

```text
2 fields
2 fields
the text Ann
yes
nothing
the number 2.5
nothing
nothing
```

## Names

```lidra
export type Names = Exact | Camel | Dashed
```

Says how the names of fields are spelled in the JSON text. Many services write `postedOn` where Lidra writes `posted_on`.

| Case | A field `posted_on` is |
| --- | --- |
| `Exact`, the default | `posted_on` |
| `Camel` | `postedOn` |
| `Dashed` | `posted-on` |

`names` holds for the whole text, in `Json.read` and `Json.write` alike. The keys of maps and the names of cases stay as they are (`JSON-020`).

```lidra
type Reader {
  posted_on: Date
  email: Email
}
```

```lidra
fn reader_in(answer: Text) -> Reader fails BadJson {
  try Json.read(answer, names: Camel)
}
```

```lidra
const reader = try reader_in(
  "\{\"postedOn\": \"2027-01-05\", \"email\": \"ann@example.com\", \"extra\": 1\}",
)
terminal.print(Json.write(reader))
terminal.print(Json.write(reader, names: Camel))
terminal.print(Json.write(reader, names: Dashed))
```

```text
{"posted_on":"2027-01-05","email":"ann@example.com"}
{"postedOn":"2027-01-05","email":"ann@example.com"}
{"posted-on":"2027-01-05","email":"ann@example.com"}
```

## BadJson

```lidra
export error BadJson(at: Text, why: Text) "{at}: {why}"
```

Says where reading failed and why. `at` names the place by fields and positions from the top, such as `[0].title` or `stories[3].posted`, and is `the top` for the whole text. `why` says what is wrong there. For a value that breaks a rule of its type, `why` is the rule's words.

```lidra
fn why_not(answer: Text) -> Text {
  match stories_in(answer) {
    stories => "{stories.count} stories"
    BadJson(at, why) => "at {at}: {why}"
  }
}
```

```lidra
terminal.print(why_not("[]"))
terminal.print(why_not("[\{\"id\": 1\}]"))
terminal.print(why_not("\{\"id\": 1\}"))
```

```text
0 stories
at [0].title: it is missing
at the top: an object is not a list
```

`Email` is a named type with a rule, `rule has_at "An email address has an @."`. A text that breaks it is refused with those words:

```lidra
match reader_in(
  "\{\"postedOn\": \"soon\", \"email\": \"ann@example.com\"\}",
) {
  read => terminal.print(Json.write(read))
  BadJson as problem => terminal.print(problem.message)
}
match reader_in("\{\"postedOn\": \"2027-01-05\", \"email\": \"ann\"\}") {
  read => terminal.print(Json.write(read))
  BadJson as problem => terminal.print(problem.message)
}
```

```text
postedOn: "soon" is not a date such as 2027-01-05
email: An email address has an @.
```

## Reading what an older version saved

An app that remembers more than it used to must still open yesterday's file.

- Reading into an app's state gives a missing `state` its starting value, so a `state` line can be added freely (`JSON-016`).
- A record has no starting values. A field added later is an `Option`, or the program reads the old record under its own type and turns it into the new one.
- Renaming or removing a field loses what it held. A test that reads text in the last version's shape guards against that.

[Apps: state and actions](../guide/apps.md) shows a program that saves and loads its state.

:::planned
Not in Lidra 0.2.0: reading a text too large for memory piece by piece, and formats other than JSON. Today the whole text is read at once, and other formats are libraries.
:::

## See also

- [Files](files.md): reading and saving the text
- [Network](network.md): asking a service for it
- [Time and dates](time.md): the text forms of dates and times
- [Types](../reference/types.md): which types are data
- [Errors](../guide/errors.md): `try` and `match` on `BadJson`
