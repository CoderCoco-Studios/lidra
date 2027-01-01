---
prefix: CALLED
---
# Lidra libraries called from other languages

Status: approved by the owner. Built, and tried on Linux only.

## Context and Design Philosophy

Goal G7: one Lidra library, called from other languages with no glue written by hand. `lidra export` makes a package that looks like any other of its language, for
users who have neither Lidra nor Clang. A value arrives exactly or the call fails, every error is listed, and access is handed over. Figures come from [trials](../../trials/called/README.md).

## An example

```
module Prices "Work out what an order costs."
  rule never_negative "A total is never below zero."

export type Line { name: Text, price: Decimal, count: Int }
export type Order { lines: List<Line>, code: Option<Text> }
export error NoSuchCode(code: Text) "No offer has this code."

export fn total(order: Order) -> Decimal fails NoSuchCode
  keeps never_negative
{ ... }
```

`lidra export prices.lid js` writes the folder `prices_js`, ready for `npm publish`:

```js
import { total, NoSuchCode } from "prices";

try {
  total({ lines: [{ name: "Tea", price: "2.50", count: 3 }], code: "TEN" }); // "6.75"
} catch (error) {
  if (error instanceof NoSuchCode) console.log(error.code, error.message);
}
```

## What each language gets

| `lidra export prices.lid` | Writes | Inside |
|---|---|---|
| `c` | A header, and a library to link or to load | Native |
| `js` | An npm package with TypeScript types, for Node and browsers | One WebAssembly file, or a native add-on for Node |
| `python` | A wheel with type hints | Native, called through `ctypes` |
| `java` | A jar, and one with its sources | Native, called through JNI |
| `rust` | A crate | Native, linked in |
| `go` | A module | Native, linked in by cgo, which needs a C compiler |

**JavaScript gets WebAssembly where nothing can wait or reach outside**: no function is given access or uses a library that may, or that needs a helper. That file runs
everywhere. Any other library becomes an add-on, for Node only. `lidra check` says which, and names the line that decides.

**A native package holds the systems it was made on.** `lidra export` on another system adds that one to the same folder.

`project.lid` can hold the version, and a name for each language, for which `lidra check` then refuses what it cannot be given:

```
project Prices
  version 1.2.0
  exports js "shop-prices"
  exports java "com.example:shop-prices"
```

Otherwise the package has the module's name and version 0.1.0. After writing one, the tool sends awkward values of each type through it and back.

## What is in the package

Everything after `export`, under names in that language's style, such as `keepThose` for `keep_those`. Two or more inputs keep their names at the call in
JavaScript, as an object, and in Python.

**The reasons come along.** Each function's documentation holds the goal it serves, the rules it keeps and the errors it can give, in the words of the Lidra file.

| Lidra | JavaScript | Python | Java | Rust | Go | C |
|---|---|---|---|---|---|---|
| Basic types | [types](../types/types-design.md) | `int`, `Decimal`, `float`, `str`, `bytes` | types | types | types | types |
| Record | Object | Frozen dataclass | `record` | `struct` | `struct` | `struct` |
| Type of cases | Object with `kind` | A dataclass for each, or an `Enum` | Sealed interface | `enum` | Interface, a struct for each | `enum` and union |
| `type Email: Text` | Text that TypeScript keeps apart | Class | `record` | `struct` | `struct` | Text |
| `Option` | Left out, or `null` | `None` | `null` | `Option` | Pointer | Pointer |
| `List`, `Map`, `Set` | `Array`, `Map`, `Set` | `list`, `dict`, `set` | `List`, `Map`, `Set` | `Vec`, list of pairs | Slice, list of pairs | Pointer and count |
| `Date`, `Time` and their kin | Text, as in JSON | `date`, the others text | `LocalDate`, `Instant`, `Duration` and so on | Text | Text | Text |

- **A type with a rule** is made by a function that can fail, such as `Email("a@b.c")`. The rule is checked again as a value crosses, since other languages can get round it.
- **An input with a value to start from** can be left out in JavaScript and Python, all or none in Java. Rust gives `None`, Go `nil`, and C the value.
- **Everything is copied**, in and out.
- **A value of the wrong kind** or a number that does not fit is the language's own error, such as `TypeError`, before any Lidra code runs.

## Errors and bugs

| | A listed error | A bug in the library |
|---|---|---|
| JavaScript, Python | Thrown, a class for each error | Thrown, `LidraBug` |
| Java | A checked exception, so the compiler makes a caller handle it | `LidraBug`, unchecked |
| Rust | `Result`. Several errors are an `enum` for that function, with exactly those | A panic |
| Go | An `error`, found with `errors.As` | A panic |
| C | The result of the call, `NULL` when it worked | The same, of the kind `PRICES_BUG` |

An error has its values as fields and its words as the message. A bug has the words that a program would have ended with.

## Access

A function that needs access asks its caller for it:

```
export fn save(order: Order, files: system.Files) fails FileError { ... }
```

```js
await save({ order, files: Files.inside("orders") });
```

The package brings `system.Files`, `system.Network`, `system.Clock`, `system.Random`, `system.Terminal`, `system.Settings` and `system.Programs`, each whole or limited as in Lidra: `Files.all` or
`Files.inside("orders")`. What its imports may reach stands in its documentation.

**In JavaScript such a function gives a promise**, and Node carries on meanwhile. So does one that uses a library that may reach outside or needs a helper. All others answer at once. In the other languages a call waits.

## Giving Lidra a function

An input such as `pick: fn(Line) -> Bool` takes a function of the caller's language.

- **It runs on the thread that made the call**, one at a time, even when Lidra's tasks ask for it.
- **What it throws ends the call** and comes out of it as the very same exception, or panic in Rust and Go.
- **It may call the library again**, and the library cannot keep it after the call.

## How a call runs

A small call takes about 1 µs from C and Java, 5 µs from JavaScript, 8 µs from Python, and 70 µs where it gives a promise.

```mermaid
flowchart LR
  A["Your code"] --> B["Wrapper in your language"]
  B -->|copies the values in| C["Lidra function"]
  C -->|copies the result out| B
  C -.->|"asks a function you gave"| B
```

- **Each call stands alone.** Several threads can call at the same time. A call's memory is given back when it ends, also when it is cut short.
- **Deep calls have room.** Lidra allows 10,000 calls inside each other, so a function that can go deep runs on a thread that the library keeps for it, at about 25 µs a call.
- **The library leaves its host alone.** It changes no signal or setting, starts nothing before the first call, and stands beside other Lidra libraries.

Libraries in other languages that the Lidra library imports [come along](../carried/carried-design.md).

## What cannot be exported

`lidra export` names the function and what is in the way:

| In an exported function | Instead |
|---|---|
| A type left open, `fn largest<T>` | A function for each type that is wanted |
| An input that is lent, `shared total: Int` | The new value as the result |
| `Queue`, `Locked`, a function as a result, or something held from another library | Data |
| `Option` within `Option`, or of `Json` | A type with cases |
| For Java, `Bytes` as a key of a `Map` or in a `Set` | A list of records |
| For Python, a list, a map or a set as a key of a `Map` or in a `Set` | A list of records |
| `system.Screen`, `View`, or a call to `Network.serve` | A program of its own |
| A file with an `app` | A module with its types and functions |

## Limits

- `lidra export` does not work on Windows yet, and says so. On macOS it is untried.
- On Linux a native package needs a C library as new as that of the machine it was made on.
- From version 24 on, Java warns about native libraries unless it is started with `--enable-native-access`. [R1]

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| What crosses | One block of bytes each way; C gets structs | A call for each field | One crossing for each call |
| JavaScript | WebAssembly, unless something waits or reaches outside | Always an add-on | It would not run in a browser, and would need a build for each system |
| Java | JNI | The newer foreign function interface | It needs Java 22, and Lidra 17 |
| Python | `ctypes`, one wheel for all versions | An extension module | It would need a build for each version of Python |
| Rust, Go | The finished native library | The C that Lidra writes | It has to be built with Clang, and most machines have GCC |
| A bug | The language's own way for bugs | An error on every call | Lidra lists no bugs, so its callers should not have to |
| Deep calls | A thread with room | A larger stack in the same thread | Faster, but Java and Node expect their own stack when a function of theirs runs |
| Calls that wait in Node | A thread for each | Node's own pool | Four calls that wait would hold up all of Node's files |
| Functions given | Run on the calling thread | On the task's own | Node allows no other, and nobody needs locks |

## Open Questions & Future Decisions

### Deferred
1. An `app` as an object whose actions other languages call.
2. A function as a result, and one that the library keeps.
3. Building for another system than the machine's own.
4. A warning when a new version breaks its callers.

## References

- R1: https://openjdk.org/jeps/472
