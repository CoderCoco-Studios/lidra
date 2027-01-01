---
title: Standard library overview
summary: What every Lidra program can use without importing it: every type, error and function of the standard library, and where each is documented.
---

The standard library is what every Lidra program can use without importing it: the basic types, text and numbers, lists, maps and sets, time and dates, JSON, and the kinds of access that reach outside the program, such as files and the network. It is declared in one Lidra file inside the tool, `core.lid`, and the pages of this section document every name that file exports.

The library is small on purpose. One job has one name on every type, a name is the plain word a reader would say, and what one line of a loop says as clearly is left out.

```lidra
module Tally "Add up what each person paid, with no imports."

fn paid(lines: List<Text>) -> Map<Text, Decimal> fails NotANumber {
  var totals: Map<Text, Decimal> = [:]
  for line in lines {
    const name = line.before(":") else continue
    const amount = try Decimal(line.after(":") else "")
    totals[name] = (totals[name] else 0) + amount
  }
  totals
}
test paid(["Ann: 2.50", "Bo: 4", "Ann: 1.25"]) == ["Ann": 3.75, "Bo": 4]
test paid(["Ann: lots"]) fails NotANumber("lots")

fn main(terminal: system.Terminal) {
  const totals = match paid(["Ann: 2.50", "Bo: 4", "Ann: 1.25", "Mira: 12"]) {
    found => found
    NotANumber as problem => {
      terminal.complain(problem.message)
      return
    }
  }
  for entry in totals.entries().sorted_by(
    fn(entry) { entry.value },
    largest_first: true,
  ) {
    const name = entry.key.padded_end(to: 6, with: " ")
    terminal.print("{name}{entry.value.to_text(places: 2)}")
  }
}
```

```console
$ lidra run tally.lid
Mira  12.00
Bo    4.00
Ann   3.75
```

This program uses `Text`, `Decimal`, `List`, `Map`, `Option`, `Entry`, the error `NotANumber` and the access `system.Terminal`, and names none of them in an import.

## The pages of this section

| Page | Covers |
| --- | --- |
| [Text](text.md) | `Text`, putting values into a text, counting and ordering text |
| [Numbers](numbers.md) | `Int`, `Decimal`, `Float`, the smaller number types, conversion, reading and writing numbers |
| [Bool, Option and comparison](bool-and-option.md) | `Bool`, `Option`, `else`, `==`, `<`, `Equal` and `Ordered` |
| [List](lists.md) | `List`, ranges, `Pair` |
| [Map and Set](maps-and-sets.md) | `Map`, `Set`, `Entry` |
| [Sorting](sorting.md) | `sorted`, `sorted_by`, `sorted_by_each`, `Rank` |
| [Time and dates](time.md) | `Duration`, `Time`, `Date` and the other calendar types |
| [JSON](json.md) | `Json`, reading and writing data as JSON |
| [Files](files.md) | `system.Files`, `Reader`, `Writer`, `Editor` |
| [Bytes](bytes.md) | `Bytes`, byte order, hashes |
| [Network](network.md) | `system.Network`, `Request`, `Answer`, `Connection` |
| [Terminal](terminal.md) | `system.Terminal`, printing and asking |
| [Clock, random, environment and the rest](system.md) | `system.Clock`, `system.Random`, `Dice`, `system.Settings`, `system.Programs` |
| [Queue, Locked, Pool and Ref](tasks.md) | Values shared between tasks, and pools |

The elements of screens, such as `Button` and `Row`, are a second library file with pages of their own: see [Screens overview](../screens/overview.md). Offering an app's actions to AI agents is a third: see [Tools in your own app](../agents/app-tools.md).

## Using the library

### Nothing needs an import

Every exported name of the library is usable in every file (`VAL-001`). An import in Lidra says why a program needs something from outside. These names have no such reason to give, so they need none.

### A program's own name wins

`Date`, `Request` and `Page` are likely names for a program's own types. Where a file declares or imports such a name, it means the file's own there:

```lidra
module OwnName "Use a name of the library for a type of the program."

type Request {
  book: Text
  days: Int
}

fn main(terminal: system.Terminal) {
  const asked = Request(book: "Emma", days: 14)
  terminal.print("{asked.book} for {asked.days} days")
}
```

```console
$ lidra run own_name.lid
Emma for 14 days
```

A few names mean the same in every file and cannot be reused (`VAL-002`):

| Kind | Names |
| --- | --- |
| Basic types | `Bool`, `Text`, `Bytes`, `Error`, `Int`, `Decimal`, `Float`, and the smaller number types |
| Built from them | `Option`, `List`, `Map`, `Set` |
| Kinds of access | `system.Terminal`, `system.Screen`, `system.Files`, `system.Network`, `system.Clock`, `system.Random`, `system.Settings`, `system.Programs`, `system.Agents` |
| Errors that access gives back | `NoSuchFile`, `FileError`, `NetworkError`, `ProgramError`, `TooSlow` |

```console
$ lidra check wrong_name.lid
wrong_name.lid:3:6: Lidra already has a type called List
  type List {
       ^
  module WrongName: Show a name that a program cannot take.
```

### Values, not objects

No function of the library changes the value it is called on (`VAL-003`). `names.add("Ann")` gives a new list, and `names` is as it was. A `var` is changed by giving it the new value: `names = names.add("Ann")`. Calling such a function without keeping what it gives is an error, because the result would be lost. This costs no copy when nothing else holds the old value: see [Memory](../guide/memory.md).

### Access is given, not taken

A function reaches outside the program only through a value it was handed: a `system.Terminal` to print, a `system.Files` to read, a `system.Clock` for the time. `main` names the kinds of access it needs as parameters, the tool hands them in, and `main` passes them on. A function that is handed no `system.Network` cannot use the network, and its signature shows it. In a test, a mock stands in for each.

```lidra
module Access "Show how a program is given the kinds of access it uses."

fn greet(terminal: system.Terminal, clock: system.Clock, names: List<Text>) {
  const name = names.first() else "you"
  terminal.print("Hello, {name}. It is {clock.today().to_text()}.")
}
test {
  const terminal = system.Terminal.mock()
  greet(terminal, clock: system.Clock.mock(), names: ["Ann"])
  terminal.printed() == ["Hello, Ann. It is 2000-01-01."]
}

fn main(
  terminal: system.Terminal,
  clock: system.Clock,
  settings: system.Settings,
) { greet(terminal, clock, names: settings.words) }
```

```console
$ lidra run access.lid Ann
Hello, Ann. It is 2026-12-30.
```

[Access: what a program can reach](../guide/access.md) explains the rules, and [Stand-ins for files, clock and network](../testing/stand-ins.md) the mocks.

### One job, one name

| Job | Name | On |
| --- | --- | --- |
| How many | `count` | `List`, `Map`, `Set`, `Bytes` |
| Whether one is there | `contains` | `List`, `Set`, `Map` by key, `Text` |
| Whether there is nothing | `is_empty` | `List`, `Map`, `Set`, `Text`, `Bytes` |
| One more | `add` | `List`, `Set` |
| Two as one | `joined` | `List`, `Map`, `Bytes` |
| Without one | `remove` | `List` by position, `Map` by key, `Set` by item |
| First few, all but the first few | `take`, `drop` | `List`, `Bytes` |
| Change a copy in one place | `replace` | `List`, `Text` |
| Make text to read | `to_text` | Numbers, dates and times, `Bytes` |
| Read text | The type's name, or its `read` | `Int(text)`, `Decimal(text)`, `Date.read(text)`, `Json.read(text)` |
| Without its sign | `size` | Numbers |

A name guessed from another language gets a message with Lidra's name (`VAL-004`). Each page of this section ends with a table of those names.

### What stops a program, and what fails

The library separates two kinds of trouble. [Errors](../guide/errors.md) explains both in full.

| Kind | Examples | What happens |
| --- | --- | --- |
| An error, listed after `fails` | `NotANumber`, `NoSuchItem`, `NoSuchFile`, `DivideByZero` | The caller must handle it with `try` or `match`. The checker refuses code that does not |
| A bug | A sum too big for an `Int`, `list[9] = x` on a short list, `pieces(of: 0)` | A mistake in the program. It reports the line and its goal and ends the program with exit status 101 |

Looking something up is neither: `list[9]` and `map[key]` give an `Option`.

## How to read these pages

### Signatures

Each entry starts with the name's declaration, as it stands in `core.lid`. There a kind of access has its bare name, as in `fn Files.read_text(...)`. Your code always writes `system.` before it: `files: system.Files`.

| Form | Means | Called as |
| --- | --- | --- |
| `fn Text.split(by: Text) -> List<Text>` | A function on a value of the type | `line.split(",")` |
| `fn Text.characters -> List<Text>` | No parameter list: it is read, not called | `line.characters` |
| `fn Int..read(text: Text, base: Int) -> Int` | Two dots: it belongs to the type itself | `Int.read(text: "ff", base: 16)` |
| `fn List<Text>.join(between: Text) -> Text` | Only for that kind of list | `names.join(", ")` |
| `export fn least<T: Ordered>(a: T, b: T) -> T` | A plain function | `least(a: 3, b: 5)` |
| `fn List<T>.sorted<T: Ordered>()` | `T` must keep the promise after the colon | A list of numbers or texts |
| `fails NoSuchItem` | The errors it can give back | With `try`, or in a `match` |
| `fn(T) -> R fails E` | A function parameter. `E` stands for whatever errors the given function lists, and the call fails with the same | `names.map(fn(name) { name.uppercase() })` |
| `places: Int = 0` | A parameter with a value of its own, which may be left out | `n.to_text()`, `n.to_text(places: 2)` |
| `native` | The body is part of the tool, written in C | |

Arguments follow two rules from [Functions and calls](../guide/functions.md). A function with two or more parameters that must be given takes each with its name, as in `replace(each: "a", with: "b")`, unless the value is a name spelled like its parameter. A parameter that may be left out is always given with its name. A function with one such parameter takes it bare: `split(",")`.

After the signature come one sentence on what it gives back, the details, and these labeled lines where they apply:

| Label | Says |
| --- | --- |
| Fails | The errors it lists, and when each is given back |
| Access | What it must be handed |
| Runs on | Where it runs, when that is not everywhere |

### Examples

Examples come in two forms. A whole program is shown with the command that ran it and what it printed.

The second form is a line that starts with `test`. A test line holds an expression that gives a `Bool`, and it passes when that is `true`. So each line states a fact about the library that the tool has proved:

```lidra
module Facts "Show how a test line states what an expression gives."

test "a,b".split(",") == ["a", "b"]
test [3, 1, 2].sorted() == [1, 2, 3]
test "key=value".after("=") == Some("value")
test Int("forty") fails NotANumber("forty")
test not "tea".is_empty()
test {
  var stock = ["tea": 5]
  stock["milk"] = 2
  stock.keys() == ["tea", "milk"]
}
```

```console
$ lidra test facts.lid --all
OK: 1 module, 0 functions, 6 tests (6 run)
```

| Line | States |
| --- | --- |
| `test a == b` | The expression `a` gives the value `b` |
| `test a` and `test not a` | `a` gives `true`, or `false` |
| `test a fails NoSuchItem(3)` | `a` fails with that error, holding those values |
| `test { ... }` | The lines run in order, and the last one gives `true` |

A line that is not true stops `lidra test` and shows what the expression gave:

```console
$ lidra test wrong_fact.lid --all
wrong_fact.lid:3:1: test failed
  test [3, 1, 2].sorted() == [3, 2, 1]
  ^
  [3, 1, 2].sorted() gave [1, 2, 3]
  expected [3, 2, 1]
  module WrongFact: Show what a test line that is not true reports.
```

Paste any test line from these pages into a file of your own to try a variation. [Tests beside the code](../testing/short-tests.md) covers tests.

### The same facts from the tool

`lidra guide` followed by a type, an error or a function prints its declaration and what it offers, from the same source as these pages:

```console
$ lidra guide Map
export type Map<K: Equal, V>
  .count -> Int
  .is_empty() -> Bool
  .contains(key: K) -> Bool
  .remove(key: K) -> Map<K, V>
  .keys() -> List<K>
  .values() -> List<V>
  .entries() -> List<Entry<K, V>>
  .joined(other: Map<K, V>) -> Map<K, V>
["a": 1] makes one, [:] an empty one, and map["a"] gives an Option. map["a"] = 5 changes a var.
Entries stay in the order they were added. for key, value in map { ... }
$ lidra guide NoSuchItem
export error NoSuchItem(at: Int) "There is nothing at position {at}."
$ lidra guide least
export fn least<T: Ordered>(a: T, b: T) -> T
```

## Every type

### Basic types

| Type | Holds | Page |
| --- | --- | --- |
| `Bool` | `true` or `false` | [Bool, Option and comparison](bool-and-option.md#bool) |
| `Int` | Whole numbers, 64 bits | [Numbers](numbers.md) |
| `Decimal` | Exact decimal numbers of up to 34 digits | [Numbers](numbers.md) |
| `Float` | Approximate numbers, 64-bit IEEE 754 | [Numbers](numbers.md#functions-of-float) |
| `Int8`, `Int16`, `Int32` | Whole numbers in 1, 2 and 4 bytes | [Numbers](numbers.md#small-number-types) |
| `UInt8`, `UInt16`, `UInt32`, `UInt64` | Whole numbers from zero up, in 1, 2, 4 and 8 bytes | [Numbers](numbers.md#small-number-types) |
| `Float32` | Approximate numbers, 32-bit IEEE 754 | [Numbers](numbers.md) |
| `Text` | Unicode text, always valid | [Text](text.md) |
| `Bytes` | Raw bytes | [Bytes](bytes.md) |

### Collections and what goes with them

| Type | Holds | Page |
| --- | --- | --- |
| `Option<T>` | `Some(value)` or `None`: a value that may not be there | [Bool, Option and comparison](bool-and-option.md#option) |
| `List<T>` | Values of one type, in order | [List](lists.md) |
| `Map<K, V>` | Values under keys, in the order the keys were added | [Map and Set](maps-and-sets.md#map) |
| `Set<T>` | Items with no repeats, in the order they were added | [Map and Set](maps-and-sets.md#set) |
| `Entry<K, V>` | One key of a map with its value: `key`, `value` | [Map and Set](maps-and-sets.md#entry) |
| `Pair<A, B>` | Two values that `paired` put together: `left`, `right` | [List](lists.md#pair) |
| `Rank<T>` | One key of a sort with its direction, from `rising` or `falling` | [Sorting](sorting.md#rank) |
| A range | The whole numbers of `a to b` or `a until b`. It has no type name | [List](lists.md#ranges) |

### Time and dates

All of these are on [Time and dates](time.md).

| Type | Holds |
| --- | --- |
| `Duration` | A length of time, in seconds: `5.seconds`, `1.5.hours` |
| `Time` | One moment, the same for everybody |
| `Date` | A day on the calendar: `year`, `month`, `day` |
| `TimeOfDay` | What a clock shows: `hour`, `minute`, `second` |
| `LocalTime` | A date and a time of day, with no zone |
| `Zone` | A time zone |
| `ZonedTime` | A moment together with the zone to show it in |
| `Period` | A length on the calendar: `years`, `months`, `days` |
| `DateRange` | The days from one date to another |
| `YearMonth`, `MonthDay`, `YearWeek` | A month of a year, a day of any year, a week of a year |
| `CalendarPart` | `Week`, `Month`, `Quarter` or `Year`, for the start and end of one |
| `Weekday` | `Monday` to `Sunday` |

### JSON

| Type | Holds | Page |
| --- | --- | --- |
| `Json` | JSON of unknown shape: `Null`, `Flag`, `Number`, `Words`, `Items` or `Fields` | [JSON](json.md) |
| `Names` | How field names are written in JSON: `Exact`, `Camel` or `Dashed` | [JSON](json.md) |

### Access: reaching outside the program

A value of one of these types is handed to `main` or made by a mock in a test. None of them is data.

| Type | Reaches | Page |
| --- | --- | --- |
| `system.Terminal` | The terminal: printing, asking, typed lines | [Terminal](terminal.md) |
| `system.Files` | Files and folders | [Files](files.md) |
| `system.Network` | Services over the network | [Network](network.md) |
| `system.Clock` | The time, time zones, waiting, time limits | [Clock, random, environment and the rest](system.md) |
| `system.Random` | Chance | [Clock, random, environment and the rest](system.md) |
| `system.Settings` | Words after the command, environment variables, the system | [Clock, random, environment and the rest](system.md) |
| `system.Programs` | Other programs on the machine | [Clock, random, environment and the rest](system.md) |

`system.Screen` and `system.Agents` are access too, declared in the other two library files: see [Screens overview](../screens/overview.md) and [Tools in your own app](../agents/app-tools.md).

### What access gives

| Type | Holds | Page |
| --- | --- | --- |
| `Typed` | The lines someone types, for a `for` to go through | [Terminal](terminal.md) |
| `Reader`, `Writer`, `Editor` | A file opened to read, to write, or to change in place | [Files](files.md) |
| `Lines` | The lines of an open file, for a `for` to go through | [Files](files.md) |
| `About` | Facts about a file: `size`, `changed`, `is_folder` | [Files](files.md) |
| `ByteOrder` | `Big` or `Little`: which end of a number comes first in bytes | [Bytes](bytes.md) |
| `Request` | What is asked of a service: `address`, `method`, `headers`, `body` | [Network](network.md) |
| `Answer` | What a service answers: `status`, `headers`, `body` | [Network](network.md) |
| `Reach` | Who may reach a served port: `ThisMachine` or `Everyone` | [Network](network.md) |
| `Connection` | An open line to a service that sends messages both ways | [Network](network.md) |
| `Messages` | The messages of a connection, for a `for` to go through | [Network](network.md) |
| `System` | `Linux`, `Mac`, `Windows` or `Web` | [Clock, random, environment and the rest](system.md) |
| `Dice` | Chance from a seed, the same each time: `seed` | [Clock, random, environment and the rest](system.md) |
| `Roll` | What a throw of a `Dice` gives: `number`, and the `dice` for the next throw | [Clock, random, environment and the rest](system.md) |
| `Ran` | What a finished program left: `code`, `printed`, `complained` | [Clock, random, environment and the rest](system.md) |
| `Running` | A program that was started and still runs | [Clock, random, environment and the rest](system.md) |
| `Printed` | The lines a running program prints, for a `for` to go through | [Clock, random, environment and the rest](system.md) |

### Tasks and shared values

All of these are on [Queue, Locked, Pool and Ref](tasks.md).

| Type | Holds |
| --- | --- |
| `Queue<T>` | Items that one task puts and another takes |
| `Locked<T>` | One value that several tasks may change, a task at a time |
| `Pool<T>` | Items that refer to each other, such as a graph |
| `Ref<T>` | The place of one item in a `Pool` |

### Tests and other languages

| Type | Holds | Page |
| --- | --- | --- |
| `Trouble` | How a mock behaves: `Fine`, `Slow`, `Broken`, `Down`, `Silent` or `AnswerLost` | [Mocks](../testing/mocks.md) |
| `Recording` | The saved answers of a real service, played back in a test | [Recordings and saved results](../testing/recordings.md) |
| `Program` | The whole program, run by a test the way a person would use it | [Tests files and long tests](../testing/tests-files.md) |
| `Any` | A value of a library in another language whose type is not known yet | [How types cross over](../interop/types.md) |

## Every error

| Error | Given back by | Page |
| --- | --- | --- |
| `DivideByZero` | `/`, `quotient`, `remainder` | [Numbers](numbers.md#errors) |
| `NotANumber(text)` | `Int(text)`, `Decimal(text)`, `Int.read` | [Numbers](numbers.md#errors) |
| `TooBig` | `plus`, `minus`, `times`, `whole`, `UInt8(n)` and its like | [Numbers](numbers.md#errors) |
| `NoSuchItem(at)` | `insert`, `remove`, `replace` on a list | [List](lists.md#nosuchitem) |
| `NotText` | `bytes.to_text()` | [Bytes](bytes.md) |
| `NotBytes` | `Bytes.from_base64`, `Bytes.from_hex` | [Bytes](bytes.md) |
| `NotADate(text, like)` | `Date.read` and the other calendar types | [Time and dates](time.md) |
| `NotATime(text, like)` | `Time.read`, `TimeOfDay.read`, `LocalTime.read`, `ZonedTime.read` | [Time and dates](time.md) |
| `NoSuchZone(name)` | `clock.zone_of` | [Time and dates](time.md) |
| `BadJson(at, why)` | `Json.read` | [JSON](json.md) |
| `NoSuchFile(name)`, `AlreadyThere(name)`, `FileError(name, why)` | `system.Files` and open files | [Files](files.md) |
| `NetworkError(address, status, why)` | `system.Network` and connections | [Network](network.md) |
| `ProgramError(name, why)` | `system.Programs` | [Clock, random, environment and the rest](system.md) |
| `TooSlow` | `clock.within` | [Clock, random, environment and the rest](system.md) |
| `WrongKind(at, why)` | `Any.read` | [How types cross over](../interop/types.md) |
| `JSError`, `PythonError`, `JavaError`, `RustError`, `GoError`, `CError` | Calls into a library of that language. Each has `library`, `name`, `code`, `said`, `trace` | [Access, crashes and unsafe](../interop/access-and-safety.md) |

Every error has a `message`, a text made from the words it was declared with: `problem.message`.

## Every plain function

Most of the library is called on a value or on a type. These five are called by name alone.

| Function | Gives | Page |
| --- | --- | --- |
| `least(a:, b:)` | The smaller of two ordered values | [Numbers](numbers.md#least-and-most) |
| `most(a:, b:)` | The larger of two ordered values | [Numbers](numbers.md#least-and-most) |
| `rising(key)` | A `Rank` that sorts smallest first | [Sorting](sorting.md#rising) |
| `falling(key)` | A `Rank` that sorts largest first | [Sorting](sorting.md#falling) |
| `saved(name)` | In a test, the saved result of that name to compare with | [Recordings and saved results](../testing/recordings.md) |

Types are made by calling their names. Records and choice types are made like any of a program's own, such as `Date(year: 2027, month: 1, day: 5)` and `Pair(left: 1, right: "a")`. A few native types are made the same way:

| Call | Makes | Page |
| --- | --- | --- |
| `Int(text)`, `Decimal(text)` | A number read from text | [Numbers](numbers.md#reading-a-number-from-text) |
| `Int(n)`, `Float(n)`, `UInt8(n)` and the other number types | A number of that type | [Numbers](numbers.md#converting-between-number-types) |
| `Set(items)` | A set of a list's items | [Map and Set](maps-and-sets.md#making-a-set) |
| `Queue(limit:)`, `Locked(start:, why:)`, `Pool()` | A queue, a locked value, a pool | [Queue, Locked, Pool and Ref](tasks.md) |
| `system.Files.mock(...)`, `system.Clock.mock(...)` and the other kinds of access | In a test, a mock of that access | [Stand-ins for files, clock and network](../testing/stand-ins.md) |

## What the library leaves out

| Left out | Use instead |
| --- | --- |
| Regular expressions | Text patterns in `match`, and `split`: see [Text](text.md#taking-a-text-apart-with-a-pattern). Or a library in another language |
| `fold` and `reduce` | A `for` that changes a `var` |
| A comparison function for sorting | A key: see [Sorting](sorting.md) |
| Tuples | A record, or `Pair` |
| Null | `Option` |
| Encryption and password hashing | A library in another language. `sha256` and `sealed_with` are on [Bytes](bytes.md) |
| CSV, XML, YAML, Markdown, zip | A library in another language |
| Databases | A library in another language |
| Words in the reader's language: month names, plurals, sorting names | Not in Lidra 0.2.0. Names of months and weekdays are in English |
| Matrices and statistics | A library in another language |

[Using libraries from other languages](../interop/overview.md) explains how a Lidra program imports one.

## See also

- [Text](text.md)
- [Numbers](numbers.md)
- [List](lists.md)
- [Errors](../guide/errors.md)
- [Access: what a program can reach](../guide/access.md)
- [The lidra command](../tool/overview.md), for `lidra guide`
