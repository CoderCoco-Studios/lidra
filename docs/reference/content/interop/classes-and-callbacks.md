---
title: Classes and callbacks
summary: How a Lidra program makes and uses objects of a library's classes, when they are freed, and how a library calls a function of the program.
---

Lidra has no classes, but most libraries do. A program can make an object of a library's class, hold on to it and call its functions. The object stays in the library: the program holds a handle to it. In the other direction, a library can be given a function of the program and call it back.

This page covers both for every language, with examples in JavaScript and Python. Rust and Go have types in place of classes, and Go, Rust and C take a function through generated glue. Their pages say what differs.

## A class in a library

`shelf.js` is a JavaScript file with a class. Its types are in `shelf.d.ts` beside it:

```js
export class Shelf {
  static made = 0
  static empty() { return new Shelf('empty') }
  constructor(label) { this.label = label; this.items = []; Shelf.made++ }
  put(item) { this.items.push(item); return this.items.length }
  all() { return this.items }
  takeFrom(other) { this.items.push(...other.items); return this.items.length }
  close() { console.error(`closed ${this.label}`) }
}

export function find(shelves, label) { return shelves.find((shelf) => shelf.label === label) ?? null }
```

The program imports the class by its name, makes an object by calling it, and calls its functions with a dot:

```lidra
import Shelf, find, empty_shelf, shelves_made from js "./shelf.js"

fn stocked(label: Text) -> Shelf fails JSError {
  const shelf = try Shelf(label)
  const _ = try shelf.put("tea")
  shelf
}

fn run(terminal: system.Terminal) fails JSError {
  const top = try stocked("top")
  const low = try empty_shelf()
  const size = try low.take_from(other: top)
  terminal.print("{size} on the shelf labeled {try low.label()}")
  terminal.print((try low.all()).join(", "))
  terminal.print("{try shelves_made()} shelves made")
  const found = try find(shelves: [top, low], label: "top")
  terminal.print(if found is Some(_) { "found" } else { "not found" })
  const missing = try find(shelves: [top, low], label: "middle")
  terminal.print(if missing is Some(_) { "found" } else { "not found" })
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run shelves.lid
1 on the shelf labeled empty
tea
2 shelves made
found
not found
```

| In the library | In Lidra |
| --- | --- |
| `new Shelf("top")` | `Shelf("top")` |
| `shelf.put("tea")` | `shelf.put("tea")` |
| `low.takeFrom(top)` | `low.take_from(other: top)` |
| `shelf.label`, a value it holds | `shelf.label()` |
| `Box.total()`, on the class itself, in Python or Java | `Box.total()` |

Every one of these is a call into the library, so every one can fail and stands after `try` or in a `match`. That includes reading a field: `shelf.label()` asks the library for the value.

### The typings of a class

The typings file declares the class as a held type, and a shape for each function that the program uses:

```lidra
typings for js "./shelf.js"

type Shelf freed by close

fn Shelf(label: Text) -> Shelf
fn Shelf.label() -> Text
fn Shelf.put(item: Text) -> Float
fn Shelf.all() -> List<Text>
fn Shelf.take_from(other: Shelf) -> Float

fn find(shelves: List<Shelf>, label: Text) -> Option<Shelf>

fn empty_shelf "Shelf.empty"() -> Shelf
  own "A function of the class itself, which its types list under the class."

fn shelves_made "Shelf.made"() -> Int
  own "A value of the class itself."
```

| Line | Is |
| --- | --- |
| `type Shelf` | The held type. A value of it stays in the library |
| `fn Shelf(label: Text) -> Shelf` | The constructor: a function with the type's name that gives one |
| `fn Shelf.put(item: Text) -> Float` | A function of a value, called `shelf.put(...)` |
| `fn Shelf.label() -> Text` | A field of the object, read like a function |
| `fn Box..total() -> Int` | A function of the class itself. Two dots here, one in the call: `Box.total()` |

Importing a held type brings the functions declared for it (`IMP-016`). The program imports `Shelf` and can call `put`, `all` and the others on its values.

For Python, Java, Rust and Go the tool writes the two-dot form for a class's own functions. For a JavaScript class it does not: you reach a static member through a line of your own that gives the member's whole name in quotes, as `empty_shelf "Shelf.empty"` does above. `freed by close` was added by hand too, since a JavaScript class does not say which of its functions closes it.

### Python classes

A Python class crosses the same way. Python's special methods get ordinary names:

```python
class Box:
    made = 0

    def __init__(self, name: str, room: int = 3) -> None: ...
    def __enter__(self) -> 'Box': ...
    def __exit__(self, *_: object) -> None: ...
    def close(self) -> None: ...
    def put(self, thing: str) -> int: ...

    @classmethod
    def total(cls) -> int: ...

    @property
    def title(self) -> str: ...

    def __len__(self) -> int: ...
    def __getitem__(self, at: int) -> str: ...
    def __str__(self) -> str: ...
```

```lidra
fn run(terminal: system.Terminal) fails PythonError {
  const box = try Box(name: "kitchen", room: 2)
  const _ = try box.put("kettle")
  const _ = try box.put("cups")
  terminal.print(try box.title())
  terminal.print("{try box.room()} places, {try box.count()} used")
  terminal.print(try box.item(1))
  terminal.print(try box.to_text())
  terminal.print("{try Box.total()} made")
  ...
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run boxes.lid
Kitchen
2 places, 2 used
cups
Box kitchen with 2 things
1 made
TEA MILK
```

The tool wrote these typings from the class's type hints:

```lidra
type Box freed by close

fn Box(name: Text, options { room: Int }) -> Box
fn Box.put(thing: Text) -> Int
fn Box..total() -> Int
fn Box.title() -> Text
fn Box.count "__len__"() -> Int
fn Box.item "__getitem__"(value_1: Int) -> Text
fn Box.to_text "__str__"() -> Text
fn Box.room() -> Int
```

| In Python | In Lidra |
| --- | --- |
| `Box("kitchen", room=2)` | `Box(name: "kitchen", room: 2)` |
| `len(box)` | `box.count()` |
| `box[1]`, `box[1] = v` | `box.item(1)`, `box.set_item(...)` |
| `for it in box` | `box.items()` |
| `str(box)` | `box.to_text()` |
| `box(...)` | `box.call(...)` |
| `box.title`, a property, and `box.room`, an attribute | `box.title()`, `box.room()` |
| `Box.total()`, a class method | `Box.total()` |

## Held values

A value of a held type is a handle. The program can keep it in a name, pass it to a function, put it in a list or a record, give it back to the library, and call its functions.

- **It is not data.** It cannot be compared, written as JSON or kept in an app's `state` (`IMP-024`):

  ```console
  $ lidra check shelves.lid
  shelves.lid:8:6: == cannot compare a Shelf, because it stays in its library
      if top == low { terminal.print("the same shelf") }
         ^
    module Shelves: Keep things on labeled shelves.
  shelves.lid:9:18: JSON holds only data, and a Shelf stays in its library
      terminal.print(Json.write(top))
                     ^
    module Shelves: Keep things on labeled shelves.
  ```

- **It may be missing.** Where a JavaScript library gives `null` or `undefined` in place of an object, the typings say `Option` of the held type (`JS-025`): `fn find(...) -> Option<Shelf>`. Java and Go do not say when a result can be `null` or `nil`. There the call fails and names the function, and you write `Option` into the typings line.
- **It can go to another library of the same language.** All JavaScript libraries of a program share one Node, so an object that one library made can be handed to another. The same holds for Python, Java and Go.
- **It does not survive a crash of its library.** A call on a value made before the crash fails with the error named `LibraryRestarted`. See [Access, crashes and unsafe](access-and-safety.md#when-a-library-crashes).

A plain object of the library, with only values, is not held. It is copied into a record. See [How types cross over](types.md#records).

## freed by

A held value is let go when its last holder in the program is done with it: no name, list or record holds it any more. If its type says `freed by`, the program then calls the function named there on the value, once (`IMP-025`).

```lidra
type Shelf freed by close
```

In the first example, each shelf's `close` prints a line to standard error. Running the program with only its error output shown:

```console
$ lidra run shelves.lid 2>&1 >/dev/null
closed empty
closed top
```

Nobody calls `close` by hand, and nobody can forget it.

- **Lidra frees on time, not at some later collection.** A value is let go as soon as nothing holds it, which can be before the function that made it returns. See [Memory](../guide/memory.md).
- **What came from a held value is freed before it.** A database's statements are closed first, then the database (`IMP-048`).
- **The tool writes `freed by` where the library says it**: for a Python class that can be used in `with`, the function is the one that `with` would call (`PY-007`). A Java value that must be closed is closed the same way. For C, the typings always say who frees what. See [C](c.md).

:::why
A handle that the program must remember to close is the most common leak when one language calls another. The typings file states once what frees a type, and the same rule that frees Lidra's own values then frees the library's.
:::

## Extending a class

A Lidra program cannot extend a library's class, since Lidra has no classes. Write the subclass in the library's language, in a small file beside the program, and import the file. [JavaScript](javascript.md#a-javascript-file-of-your-own) shows a class that extends `semver.SemVer`.

## Functions a library calls back

A function of the program can be given wherever a shape says `fn(...)`. While the library's call runs, the library may call that function as often as it likes (`IMP-030`).

`each.js` has functions that call back in four ways:

```js
export function each(words, change) { return words.map((word) => change(word)) }

export function careful(words, change) {
  return words.map((word) => { try { return change(word) } catch (error) { return `(${error.message})` } })
}

let kept
export function keep(change) { kept = change }
export function useKept(word) { return kept(word) }

let said = 'nothing yet'
export function later(change, ms) {
  setTimeout(() => { try { said = change('late') } catch (error) { said = error.message } }, ms)
}
export function whatWasSaid() { return said }
```

```lidra
typings for js "./each.js"

fn each(words: List<Text>, change: fn(Text) -> Text) -> List<Text>

fn careful(words: List<Text>, change: fn(Text) -> Text) -> List<Text>

fn keep(change: fn(Text) -> Text)

fn use_kept(word: Text) -> Text

fn later(change: fn(Text) -> Text, ms: Int)

fn what_was_said() -> Text
```

The simplest use hands over a function value:

```lidra
const made = try each(
  words: ["tea", "milk"],
  change: fn(word) { "[{word}]" },
)
terminal.print(made.join(" "))
```

```text
[tea] [milk]
```

The function is checked against the shape like any argument: it takes a `Text` and gives a `Text`. What the library hands it is checked at run time too. If the library calls it with a number where the shape says `Text`, the call fails: `what's input: 1 is not a text`.

Where a shape says `fn(Any) -> Int`, the program's function says what it takes, `fn(word: Text) { ... }`, and the value is checked against that when the library calls it.

### When your function fails

A function given to a library may fail with an error of the program. The library sees an error of its own language. If the library lets it through, the call fails with the Lidra error itself, not with the language's error (`IMP-031`):

```lidra
error TooLong(word: Text) "{word} is too long for a label"

fn label(word: Text) -> Text fails TooLong {
  if word.characters.count > 6 { fail TooLong(word) }
  "[{word}]"
}
```

```lidra
match each(words: ["tea", "porcelain"], change: label) {
  TooLong(word) => terminal.print("stopped at {word}")
  JSError(said) => terminal.print(said)
  all => terminal.print(all.join(" "))
}
```

```text
stopped at porcelain
```

The checker knows this: the call to `each` can fail with `JSError` and with whatever the given function fails with, so the `match` needs a branch for `TooLong`.

A library that catches the error handles it as it would any error of its own. `careful` catches it and goes on, so the call succeeds:

```text
[tea] (porcelain is too long for a label)
```

### A function that the library keeps

A library may keep a function and call it during a later call to the same library (`IMP-032`):

```lidra
try keep(fn(word) { "<{word}>" })
terminal.print(try use_kept("kettle"))
```

```text
<kettle>
```

It cannot call the function when no call to the library is running, because nothing in the program would be waiting for it. The library then gets an error, and the Lidra function does not run (`IMP-033`). `later` tries this from a timer:

```lidra
try later(
  change: fn(word) { "ran {word}" },
  ms: 5,
)
clock.wait(200.milliseconds)
terminal.print(try what_was_said())
```

```text
no call to a library is running, so the program's function cannot run
```

To listen for events, a program makes a call that lasts as long as it listens, and makes it in a task of its own. See [Doing things at once](../guide/at-once.md).

A function that a library keeps is let go when the library drops it or restarts. If the function holds a value that the library holds too, both stay until then. See [Memory](../guide/memory.md).

### Rules for a given function

- **It runs in the program**, with the program's access. It can use every value in scope, as any function value can.
- **It may call libraries itself**, the same one included.
- **It cannot wait for a promise in JavaScript.** JavaScript expects a function to return at once. A given function that calls a library function which gives a promise fails: `price_of gives its answer later, and a function given to a library cannot wait for that`. See [JavaScript](javascript.md#promises).
- **It says how many inputs it has**, because some JavaScript libraries look at that (`JS-012`).
- **A held value can be handed to it and given back.** A shape such as `fn(Box) -> Box` gives the program's function a handle, not a copy.
- **It cannot be given a function in turn.** A shape whose function takes a function is refused: `a function that a library calls cannot be given another function`.
- **On a page, it gives nothing back.** A library with `access Browser` can be given a function that returns no value. One that returns a value is refused, since the page cannot wait for the program. See [JavaScript libraries in pages and .wasm files](../platforms/javascript-in-wasm.md).

### Python, Java, Go, Rust and C

Python and Java take a function the same way. A Python `Callable[[str], str]` is `fn(Text) -> Text`:

```lidra
const loud = try each(
  words: ["tea", "milk"],
  change: fn(word) { word.uppercase() },
)
terminal.print(loud.join(" "))
```

```text
TEA MILK
```

In Java, an interface with one function is a Lidra function.

Go, Rust and C are compiled, so a function cannot be handed over as a value at run time. Lidra writes a small piece of glue in the library's language for each such call. For C, the typings line also says what C passes to the function and whether the library keeps it. [Functions given to Go, Rust and C libraries](glue.md) covers all three.

## See also

- [Typings files](typings.md#held-types)
- [How types cross over](types.md)
- [JavaScript](javascript.md), the next page
- [Functions given to Go, Rust and C libraries](glue.md)
- [Memory](../guide/memory.md)
- [Mocks](../testing/mocks.md#a-library-in-another-language), which stand in for a library's classes in tests
