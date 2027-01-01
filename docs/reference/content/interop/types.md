---
title: How types cross over
summary: What each Lidra type becomes in JavaScript, Python, Java, Rust, Go and C, what comes back, and what happens to a value that does not fit.
---

When a Lidra program calls a library, its values cross into another language, and the result crosses back. One rule governs both directions: a value arrives exactly, or the call fails. Lidra never rounds a number, drops a field that the typings ask for, or hands the program a value of another type than the typings line says.

This page gives the tables for all six languages and the edge cases. The typings line of a function decides which row applies. See [Typings files](typings.md).

## Copied or held

Every value that crosses is one of two things:

| | Copied | Held |
| --- | --- | --- |
| What | Data: numbers, text, lists, maps, records, types with cases | Something with functions of its own: an object of a class, an open database, a numpy array |
| Crossing | A copy is made on the other side. A change there does not show here | The value stays in the library. The program gets a handle |
| In the typings | `Text`, `List<Int>`, `type Person { ... }` | `type Shelf` |
| In the program | Ordinary data | Can be passed on and called. Cannot be compared, written as JSON or kept in an app's state |

[Classes and callbacks](classes-and-callbacks.md) covers held values. The rest of this page is about copies.

:::why
A copy of an open file is not an open file, so what has behavior stays where it lives. Everything else is copied, so that a library cannot change the program's data behind its back: Lidra's values do not change under a reader, and that holds across the border too.
:::

## The table

| Lidra | JavaScript | Python | Java | Rust | Go | C |
| --- | --- | --- | --- | --- | --- | --- |
| `Int` | `number`. Back: `number` or `bigint` | `int` | `long`, `BigInteger` | `i64` | `int`, `int64` | `int64_t`, `long` |
| `Int8` to `UInt64` | `number` | `int` | `byte` to `long` | `i8` to `u64` | `int8` to `uint64` | `int8_t` to `uint64_t` |
| `Float`, `Float32` | `number` | `float` | `double`, `float` | `f64`, `f32` | `float64`, `float32` | `double`, `float` |
| `Decimal` | `number` | `decimal.Decimal` | `BigDecimal` | See [Rust](rust.md) | See [Go](go.md) | See [C](c.md) |
| `Bool` | `boolean` | `bool` | `boolean` | `bool` | `bool` | `bool` |
| `Text` | `string` | `str` | `String`, `char` | `String`, `&str`, `char` | `string` | UTF-8 text and its length |
| `Bytes` | `Uint8Array` | `bytes` | `byte[]` | `Vec<u8>`, `&[u8]` | `[]byte` | A pointer and a length |
| `List<T>` | Array | `list` | `List`, `T[]` | `Vec<T>`, `&[T]` | `[]T` | No match |
| `Map<Text, T>` | Plain object | `dict` | `Map` | `HashMap`, `BTreeMap` | `map[K]V` | No match |
| `Set<T>` | Array | `set` | `Set` | `HashSet`, `BTreeSet` | No match | No match |
| `Option<T>`, `None` | `undefined` when left out, `null` inside data | `None` | `null`, `Optional` | `Option<T>` | A second result `ok`, or `nil` | A null pointer, for text, records and held values |
| A record | Plain object | Dataclass, named tuple, `TypedDict` | `record` | Struct with public fields | Struct with public fields | Struct |
| A type with cases | The case's name as a `string`, for a case without fields | `Enum` | `enum` | `enum` | No match | No match |
| `Time` | `Date` | `datetime` with a zone | `Instant` | `SystemTime` | `time.Time` | No match |
| `Date` | `string`, `2027-01-30` | `date` | `LocalDate` | No match | No match | No match |
| `Duration` | `number`, in seconds | `timedelta` | `Duration` | `Duration` | `time.Duration` | No match |
| `fn(A) -> B` | Function | Callable | Interface with one function | Closure, through glue | `func`, through glue | Function pointer, with a typings line |
| A held `type` | Object | Object | Object | Struct | Struct, interface | Pointer |

The JavaScript and Python columns were produced by running the programs in this page's examples folder. The other columns follow the designs of those languages. Their own pages give their details: [Java and Kotlin](java.md), [Rust](rust.md), [Go](go.md), [C](c.md).

"No match" means that the design of that language names no type for this one. A function that needs one is reached through a small file in the library's language beside the program, which gives it a form that does cross. See [Using libraries from other languages](overview.md#what-needs-no-package).

## Into JavaScript

This program hands each kind of value to a JavaScript function that reports what it received:

```js
export const describe = (it) => typeof it === 'object' ? (it === null ? 'null' : it.constructor.name) : typeof it
```

```lidra
fn run(terminal: system.Terminal) fails JSError {
  const nothing: Option<Text> = None
  const price: Decimal = 0.10
  terminal.print(try describe(7))
  terminal.print(try describe(2.5))
  terminal.print(try describe("seven"))
  terminal.print(try describe(true))
  terminal.print(try describe(nothing))
  terminal.print(try describe([1, 2]))
  terminal.print(try describe(["a": 1]))
  terminal.print(try describe(Set([1, 2])))
  terminal.print(try describe("abc".bytes))
  terminal.print(try describe(Time(0)))
  terminal.print(try describe(price))
  terminal.print(try describe(Person(first_name: "Ann", last_name: None)))
  ...
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run values.lid
number
number
string
boolean
null
Array
Object
Array
Uint8Array
Date
number
Object
...
```

- **JavaScript has one number type.** `Int`, `Float` and `Decimal` all arrive as a `number`.
- **A whole number that a `number` cannot hold exactly is refused.** JavaScript is exact up to 9007199254740991, and the call fails before the library runs:

  ```text
  9007199254740993 does not fit a JavaScript number, which is exact up to 9007199254740991
  ```

- **A `Decimal` loses what a `number` cannot hold.** `0.10` arrives as `0.1`, and a `Decimal` of 29 digits arrives rounded to about 17. Where every digit matters, as with money, hand the library a `Text` and let it parse the digits, or keep the arithmetic in Lidra.
- **A record becomes a plain object**, with its fields in JavaScript's spelling: `first_name` is `firstName`. A field that is `None` is left out (`IMP-022`).
- **An input that is left out is `undefined`.** A `None` inside data, such as in a list, is `null`.

## Back from JavaScript

| JavaScript gives | The typings line says | The program gets |
| --- | --- | --- |
| A `number` that is whole | `Int` or `Float` | That number |
| A `number` with a fraction | `Float` | That number |
| A `number` with a fraction | `Int` | The call fails: `part: 2.5 is not a whole number` |
| A `bigint` | `Int` | That number, or the call fails: `too_big: 1180591620717411303424 is too big or too small` |
| `NaN`, `Infinity` | `Float` | The same |
| `undefined` or `null` | `Option<T>` | `None` |
| A `Set` | `List<T>` | Its items |
| A `Map` | `Map<Text, T>` | Its entries |
| A `Uint8Array`, `Buffer` or `ArrayBuffer` | `Bytes` | Its bytes |
| A `Date` | `Time` | That moment |
| A promise | `T` | What the promise gives in the end. The call waits |
| An object with more fields than the record | The record | The record. The other fields are ignored (`IMP-021`) |

TypeScript's `number` does not say whether a function gives whole numbers, so the tool writes `Float` for a result. If you know that it is whole, write `Int` in the typings line. That needs no `own`, and the running program checks it.

:::warning
A JavaScript `number` above 9007199254740991 has already lost digits inside the library. Lidra reads the digits that JavaScript writes: `2 ** 60` comes back as `1152921504606847000`, not `1152921504606846976`. A library that works with numbers this large should give a `bigint` or a text.
:::

## Into Python, and back

Python has a type for nearly every Lidra type, so more crosses exactly:

```console
$ lidra run values.lid
int
Decimal
str
bool
NoneType
list
dict
set
bytes
datetime
date
timedelta
Decimal
...
```

The lines are, in order: an `Int`, the literal `2.5`, a `Text`, a `Bool`, `None`, a `List`, a `Map`, a `Set`, `Bytes`, a `Time`, a `Date`, a `Duration` and a `Decimal`.

- **A number literal with a fraction is a `Decimal`** where nothing says otherwise, so `describe(2.5)` hands Python a `Decimal`. A value declared `Float` arrives as a `float`.
- **An `Int` of any size crosses to Python exactly.** Python's `int` has no limit, so the other direction can fail (`PY-005`):

  ```text
  big: 1180591620717411303424 is too big or too small
  ```

- **A `Time` arrives as a `datetime` in UTC**, and a `datetime` with any zone comes back as the same moment.
- **A `datetime` without a zone is not a moment.** Python's hints do not say which kind a function gives, so the tool writes `Time`, and the call fails when a naive one comes back:

  ```text
  now_here: "2027-01-30T12:00:00" is not a time such as 2027-01-05T09:30:00Z
  ```

  Write `LocalTime` in the typings line to settle it. The line needs no `own`:

  ```lidra
  fn now_here() -> LocalTime
  ```

- **A map's keys can be of any type that is data.** `dict[int, str]` is `Map<Int, Text>`.
- **A tuple** is a `List<T>` where all its parts have one type, and otherwise a record with the fields `first`, `second` and so on, named after its function: `fn pair(name: Text, count: Int) -> PairResult`. A `List` given where Python wants a tuple arrives as a tuple.
- **An `Enum` is a type with cases**, with each member's name in Lidra's spelling: `DARK_BLUE` is `DarkBlue`. A `StrEnum` is a `Text` and an `IntEnum` an `Int`.
- **A generator or any iterable** given back where the line says `List<T>` is read to its end.
- **A single numpy number** comes back as an ordinary number. A numpy array is held. See [Python](python.md#numpy-and-big-lists).

[Python](python.md#how-python-types-are-read) has the full table of what the tool writes for each Python type hint.

## Records

A record of the typings file stands for a plain object of the library. It is declared in the typings file, or imported there from a module of the program.

```lidra
type Person {
  first_name: Text
  last_name: Option<Text>
}

fn swap(person: Person) -> Person
```

| Going out | Coming back |
| --- | --- |
| Each field crosses under the library's spelling of its name | Each field of the record is read from the field of that name |
| A field that is `None` is left out | A missing field is read as `None` where its type is an `Option` |
| | A field that the record does not have is ignored |
| | A missing field that is not an `Option`, or one of the wrong kind, fails the call and names the field |

A record holds only what the program uses of an object, as a shape holds only the inputs it uses. In JavaScript, a field whose name is one of Lidra's own words, such as `type`, is left out of a record that the tool writes.

## Names

Names cross with the values. A name is written Lidra's way in the program and the typings, and the tool finds the library's own:

| In Lidra | JavaScript | Python |
| --- | --- | --- |
| `read_file`, a function or a field | `readFile` | `read_file` |
| `Person`, a type | `Person` | `Person` |
| `DarkBlue`, a case | | `DARK_BLUE` |
| `to_text()`, `count()`, `item(...)` | | `__str__`, `__len__`, `__getitem__` |

Java's `toString` and Go's `String()` are `to_text` too. The pages of the other languages give their spellings.

Where this finds nothing, the shape gives the library's name in quotes: `fn load "loadAPI"() -> Text`. See [Typings files](typings.md#names).

## When a value does not fit

Each value that comes back is checked against its typings line while the program runs (`IMP-020`). When it does not fit, the call fails with the language's error, and the message says where in the value and what was found. A function typed `fn kinds() -> List<Text>` that gives `['a', 2]`:

```console
$ lidra run values.lid
...
kinds[1]: 2 is not a text
```

The program never sees the value. This is what makes a typings line worth trusting: a wrong line fails at the call that proves it wrong, not three functions later.

For a line marked `guess` or `ai`, the message adds which kind of line was wrong:

```text
to_words: "三" is not a list. The typings line came from an AI.
```

A value going out can fail too, before the library is called: the whole number above that JavaScript cannot hold, or a number that does not fit a C `long` where the library runs (`LIB-019`).

| Message | Means |
| --- | --- |
| `kinds[1]: 2 is not a text` | An item of a list has another kind than the line says |
| `part: 2.5 is not a whole number` | The line says `Int`, and a fraction came back |
| `big: 1180591620717411303424 is too big or too small` | A whole number does not fit the line's number type |
| `now_here: "2027-01-30T12:00:00" is not a time such as 2027-01-05T09:30:00Z` | A time without a zone came back for a `Time` |
| `what's input: 1 is not a text` | A library gave a function of the program a value of another kind than the line says |

## Values of unknown type

Where no source says what a function gives back, its line says `Any`. The value crosses as it is and is checked when the program reads it with `Any.read`, which fails with `WrongKind` when it is of another kind than its place wants. An `Any` as an input takes whatever data the call gives. See [Typings files](typings.md#any).

## Streams

An input that a library reads from, such as Go's `io.Reader`, Rust's `Read`, Java's `InputStream` or an open file in Python, is `Bytes` in the typings. One that it writes to is an `out` input, and what was written is the call's result (`IMP-045`). Everything is in memory at once: there is no value that arrives piece by piece.

:::planned
Lists that arrive piece by piece are not in Lidra 0.2.0. A library's stream is read to its end and crosses as one `Bytes` or one `List`.
:::

## Big values

A value crosses to a helper as a message, which costs time in proportion to its size. A sealed library takes bytes directly. One case is faster than a message: a list of numbers of 64 KB or more that goes to Python is shared, not sent. See [Python](python.md#numpy-and-big-lists).

## See also

- [Typings files](typings.md)
- [Classes and callbacks](classes-and-callbacks.md), the next page
- [Types](../reference/types.md), the reference of Lidra's own types
- [Numbers](../library/numbers.md)
- [Time and dates](../library/time.md)
- [JSON](../library/json.md), whose reading rules a record from a library follows
