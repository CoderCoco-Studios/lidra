---
title: Go
summary: Add, import and call Go modules and the standard library: how types, errors, nil, structs, interfaces and generic functions map.
---

A Lidra program can call any Go module as it is published, Go's standard library, and a `.go` file of your own. Go's types map almost entirely. The one thing they do not say is whether a pointer can be `nil`, so Lidra checks that while the program runs.

This page covers what is particular to Go. The model that every language shares (the import, the typings file, `access` lines, `try` on every call) is in [Using libraries from other languages](overview.md). Read that page first.

## A first module

The program below uses [Masterminds/semver](https://github.com/Masterminds/semver) to compare version numbers.

```lidra
module Releases "Compare version numbers the way Go modules do."
  rule newer "2.10.0 is newer than 2.9.0."

import new_version from go "github.com/Masterminds/semver/v3"

fn is_newer(left: Text, right: Text) -> Bool fails GoError {
  const old = try new_version(right)
  const new = try new_version(left)
  try new.greater_than(old)
}

fn run(terminal: system.Terminal) fails GoError {
  const next = try new_version("2.9.0").inc_minor()
  terminal.print(try next.to_text())
  terminal.print(if try is_newer(left: "2.10.0", right: "2.9.0") {
    "newer"
  } else {
    "not newer"
  })
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}

test newer: is_newer(left: "2.10.0", right: "2.9.0")
```

Add the module by its import path:

```console
$ lidra add go github.com/Masterminds/semver/v3
Fetching github.com/Masterminds/semver/v3 3.5.0
Added github.com/Masterminds/semver/v3 3.5.0.
```

That writes one line into [the project file](../packages/project-file.md):

```lidra
project Releases
  go "github.com/Masterminds/semver/v3" 3.5.0
```

Then check and run. The first check builds the Go part once, which takes longer than for any other language because Go's runtime comes along:

```console
$ lidra check releases.lid
Reading github.com/Masterminds/semver/v3
Wrote typings/github.com-Masterminds-semver-v3.go.types.lid
Building github.com/Masterminds/semver/v3
OK: 1 module, 2 functions, 1 test (1 run)
github.com/Masterminds/semver/v3 is sealed into the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run releases.lid
2.10.0
newer
```

The [typings file](typings.md) holds what the program calls:

```lidra
typings for go "github.com/Masterminds/semver/v3"

type Version

fn new_version(v: Text) -> Version

fn Version.greater_than(o: Version) -> Bool
fn Version.inc_minor() -> Version
fn Version.to_text() -> Text
```

Go's exported names are written Lidra's way: `NewVersion` is `new_version`, and `GreaterThan` is `greater_than`. A type keeps its name.

## Adding a module

| Command | Effect |
| --- | --- |
| `lidra add go github.com/samber/lo` | Adds the newest version |
| `lidra add go github.com/samber/lo 1.50.0` | Adds that version |
| `lidra add go example.com/thing from thing` | Adds a module from a folder beside the program |
| `lidra update go github.com/samber/lo` | Takes the newest version and runs the tests |
| `lidra remove go github.com/samber/lo` | Takes it out |
| `lidra guide go net/url` | Lists what a package offers, in Lidra's types |

`packages.lock` holds each module with the two fingerprints that Go itself checks. The commands are described in full in [lidra add, remove, update and find](../tool/packages.md).

Two things need no line in the project file:

- **Go's standard library.** Import a package by its path: `from go "net/url"`.
- **A `.go` file beside the program.** Import it by its file name: `from go "stock.go"`. It starts with `package` and any name, and can use every module in the project file.

```lidra
import parse from go "net/url"
import fields from go "strings"

fn host_of(address: Text) -> Text fails GoError {
  const read = try parse(address)
  try read.hostname()
}

fn run(terminal: system.Terminal) fails GoError {
  const read = try parse("https://tea.example/green?cup=2")
  terminal.print("{try read.scheme()} {try read.hostname()} {try read.path()}")
  const asked = try read.query()
  const cups = asked["cup"] else []
  terminal.print(cups.join(", "))
  terminal.print((try fields(" green   tea ")).join("+"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run links.lid
https tea.example /green
2
green+tea
```

## How types map

Lidra runs a small Go program that uses Go's own type checker, `go/types`, to read a package's exported functions, methods and types.

| Go | Lidra |
| --- | --- |
| `string` | `Text` |
| `bool` | `Bool` |
| `int`, `int64` | `Int` |
| `int8` to `int32`, `uint8` to `uint64`, `float32`, `float64` | The number type of the same size |
| `[]T` | `List<T>` |
| `[]byte` | `Bytes` |
| `map[K]V` | `Map<K, V>` |
| `(T, error)` | `T`. An error that is not `nil` fails the call |
| `(T, bool)`, where the second value is named `ok` or has no name | `Option<T>`, with `None` for `false` |
| `(A, B)` | A record with Go's names for the two, or `first` and `second` |
| `time.Time`, `time.Duration` | `Time`, `Duration` |
| A struct whose fields are all exported and map | A record |
| Any other struct, and an interface | A held `type`: the value stays in Go |
| `func(A) B` as an input | `fn(A) -> B`, see [Functions given to Go, Rust and C libraries](glue.md) |
| `...T` | `each`: a list, given by name. Where `T` does not map, the input is left out and Go gets none |
| `io.Reader`, `io.Writer` | `Bytes` in, and `out` with the bytes that were written |
| `iter.Seq[T]`, `iter.Seq2[K, V]` | `List<T>`, `Map<K, V>`, read to the end |
| `context.Context` | Not in the shape. Lidra gives one, and stops the call as a whole when its time is up |
| `any` | `Any` |

The general rules are in [How types cross over](types.md). The file `stock.go` below stands beside the program and uses most rows of the table.

```go
// Package stock keeps what a shop has.
package stock

import (
	"errors"
	"fmt"
	"strings"
)

// ErrSoldOut is given when nothing is left.
var ErrSoldOut = errors.New("sold out")

// Item is plain data: every field is public.
type Item struct {
	Name  string
	Count int
}

// Shelf keeps something private, so it stays in Go.
type Shelf struct {
	Label string
	items map[string]int
}

func NewShelf(label string) *Shelf { return &Shelf{Label: label, items: map[string]int{}} }

func (s *Shelf) Put(item Item)             { s.items[item.Name] += item.Count }
func (s *Shelf) Count(name string) (int, bool) { count, ok := s.items[name]; return count, ok }
func (s *Shelf) Take(name string) (Item, error) {
	if s.items[name] == 0 {
		return Item{}, fmt.Errorf("taking %s: %w", name, ErrSoldOut)
	}
	s.items[name]--
	return Item{Name: name, Count: 1}, nil
}
func (s *Shelf) String() string { return fmt.Sprintf("%s (%d kinds)", s.Label, len(s.items)) }

// Find gives nil when the shelf has no such item.
func (s *Shelf) Find(name string) *Shelf {
	if _, ok := s.items[name]; !ok {
		return nil
	}
	return s
}

func Joined(between string, words ...string) string { return strings.Join(words, between) }
func Split(text string) (name, rest string)     { name, rest, _ = strings.Cut(text, " "); return }
func GiveUp(why string) int                      { panic("it is " + why) }
```

```lidra
module Shop "Keep count of what is on a shelf."

import new_shelf, Item, joined, split from go "stock.go"

fn run(terminal: system.Terminal) fails GoError {
  const shelf = try new_shelf("Teas")
  try shelf.put(Item(name: "Assam", count: 2))

  const assam = (try shelf.count("Assam")) else 0
  const mint = (try shelf.count("Mint")) else 0
  terminal.print("{assam} Assam, {mint} Mint")

  const taken = try shelf.take("Assam")
  terminal.print("took {taken.count} {taken.name}")

  try shelf.set_label("Black teas")
  terminal.print("{try shelf.label()}: {try shelf.to_text()}")

  terminal.print(try joined(between: ", ", words: ["a", "b", "c"]))
  const parts = try split("green tea")
  terminal.print("{parts.name} / {parts.rest}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run shop.lid
2 Assam, 0 Mint
took 1 Assam
Black teas: Black teas (1 kinds)
a, b, c
green / tea
```

The typings that `lidra check` wrote for these calls:

```lidra
typings for go "stock.go"

type Shelf

type Item {
  name: Text
  count: Int
}

type SplitResult {
  name: Text
  rest: Text
}

fn new_shelf(label: Text) -> Shelf

fn split(text: Text) -> SplitResult

fn joined(between: Text, each words: Text) -> Text

fn Shelf.count(name: Text) -> Option<Int>
fn Shelf.put(item: Item)
fn Shelf.to_text() -> Text
fn Shelf.take(name: Text) -> Item
fn Shelf.label() -> Text
fn Shelf.set_label(label: Text)
```

### Structs and methods

Go has types with methods in place of classes. A function of the package makes the value, such as `new_shelf(...)`, and you call its methods with a dot.

| In Go | In Lidra |
| --- | --- |
| A struct of exported fields, `Item{Name: "Assam", Count: 2}` | A record: `Item(name: "Assam", count: 2)` |
| A held struct with exported fields, `&Shelf{Label: "Spices"}` | `Shelf.new(label: "Spices")`. Each field can be left out, and Go then uses its zero value |
| An exported field of a held struct, `shelf.Label` | Read with `shelf.label()`, set with `shelf.set_label("...")` |
| `String() string` | `to_text()` |
| A type that can be read from, such as a response's body | It has `read_all()` |
| A package-level variable or constant, `http.StatusOK` | A function that takes nothing: `status_ok()` |
| An input whose name is a word of Lidra, such as `with` | An underscore goes after it: `with_` |

### Interfaces

An interface is a held type. A value of a held type that fits an interface of its package gives itself as one with a method named after the interface: a `Gray` picture of the `image` package has `as_image()`, as the next section shows.

You cannot fill a Go interface with Lidra functions. A function that takes one, such as `http.Handle`, accepts only a value that Go made:

```text
refused_interface.lid:9:14: handle needs a Handler for handler, but got fn(request: something unknown) -> Text
      handler: fn(request) { "hello" },
               ^
  its shape: fn handle(pattern: Text, handler: Handler)
```

Where Go offers a form that takes a plain function, such as `http.HandleFunc`, use that. Otherwise write the type in a `.go` file beside the program.

### Types shared between packages

All Go packages of a program share their values. A type that belongs to another package says whose it is in the typings, `type Image from "image"`, and every package that names it means the same type. A picture that `image/png` decoded can therefore be given to `image/jpeg`:

```lidra
module Pictures "Turn one kind of picture into another."

import new_gray, rect from go "image"
import decode, encode as to_png from go "image/png"
import encode, Options from go "image/jpeg"

fn to_jpeg(png: Bytes) -> Bytes fails GoError {
  const picture = try decode(png)
  try encode(m: picture, o: Options(quality: 80))
}

fn run(terminal: system.Terminal) fails GoError {
  const blank = try new_gray(rect(x0: 0, y0: 0, x1: 4, y1: 4))
  const png = try to_png(m: blank.as_image())
  const jpeg = try to_jpeg(png)
  terminal.print("{png.count} bytes of PNG, {jpeg.count} bytes of JPEG")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run pictures.lid
90 bytes of PNG, 376 bytes of JPEG
```

The typings of `image/jpeg` show both rules at work:

```lidra
typings for go "image/jpeg"

type Image from "image"

type Options {
  quality: Int
}

fn encode(out w: Bytes, m: Image, o: Options)
```

`decode` takes `Bytes` where Go asks for an `io.Reader`. `encode` has `out w: Bytes` where Go asks for an `io.Writer`: you do not give it, and the call gives back what Go wrote. `blank.as_image()` turns the `Gray` that `image` made into the `Image` interface that `png.Encode` asks for.

### Options that are functions

Many Go packages end a function with any number of option functions, `opts ...Option`. Such an input does not map, so Lidra leaves it out and Go uses its defaults. An option that the package makes for you, such as the result of `WithTimeout(...)`, is a held value like any other.

## Errors and panics

A Go function that gives an `error` has no error in its Lidra shape. An error that is not `nil` fails the call with `GoError`:

| Field | Holds |
| --- | --- |
| `library` | The package or file, such as `stock.go` |
| `name` | The package's own error value that `errors.Is` finds, such as `ErrSoldOut`, otherwise the error's type |
| `said` | The error's text |

A panic during a call does not end your program. The call fails with a `GoError` named `Panic`.

To handle one error by a name of your own, add an `error` line under the import. It goes by `name`, and it finds a wrapped error too: `Take` above wraps `ErrSoldOut` with `%w`.

```lidra
import new_shelf, give_up from go "stock.go"
  error ErrSoldOut as NothingLeft

error NothingLeft "nothing is left"

fn main(terminal: system.Terminal) {
  match new_shelf("Teas") {
    NothingLeft => terminal.print("nothing is left")
    GoError(said) => terminal.print(said)
    shelf => {
      match shelf.take("Mint") {
        NothingLeft => terminal.print("nothing is left")
        GoError(name, said) => terminal.print("{name}: {said}")
        item => terminal.print(item.name)
      }
    }
  }
  match give_up("late") {
    NothingLeft => terminal.print("nothing is left")
    GoError(name, said) => terminal.print("{name}: {said}")
    number => terminal.print("{number}")
  }
}
```

```console
$ lidra run failing.lid
nothing is left
Panic: it is late
```

## Nil

Go does not say when a pointer result can be `nil`. The typings say a plain value, and a `nil` that comes back fails the call with a `GoError` named `Nil`:

```text
Shelf.find gave nil. If it may, write -> Option<Shelf> in its typings, with own
```

When a function can give `nil`, correct its line in the typings file and say why with `own`:

```lidra
fn Shelf.find(name: Text) -> Option<Shelf>
  own "It gives nil when the shelf has no such item."
```

```lidra
fn run(terminal: system.Terminal) fails GoError {
  const shelf = try new_shelf("Teas")
  match try shelf.find("Mint") {
    Some(found) => terminal.print(try found.to_text())
    None => terminal.print("no Mint here")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run finding.lid
no Mint here
```

A `nil` that comes beside an error is no problem: the call fails with that error.

:::why
Marking every pointer as `Option` would make nearly every result need unwrapping, for a `nil` that seldom comes. Checking at the call keeps the common case plain and still never hands your program a value that is not there.
:::

## Generic functions

Go's generic functions work for any type the call names, like those in the standard `slices`, `maps` and `cmp` packages, or in the popular [`lo`](https://github.com/samber/lo).

```lidra
module Guests "Invite each guest once."
  rule once "Two guests with the same email are one guest."

import uniq_by from go "github.com/samber/lo"
import max, sorted from go "slices"

type Guest {
  name: Text
  email: Text
}

fn each_once(guests: List<Guest>) -> List<Guest> fails GoError {
  try uniq_by(
    collection: guests,
    iteratee: fn(guest) { guest.email },
  )
}

fn run(terminal: system.Terminal) fails GoError {
  const guests = [
    Guest(name: "Ann", email: "ann@tea.example"),
    Guest(name: "Bo", email: "bo@tea.example"),
    Guest(name: "Annie", email: "ann@tea.example"),
  ]
  const invited = try each_once(guests)
  terminal.print(invited.map(fn(guest) { guest.name }).join(", "))
  terminal.print("{try max([3, 9, 4])}")
  terminal.print((try sorted(["pear", "apple", "fig"])).join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}

test once: each_once([
  Guest(name: "Ann", email: "a@b.c"),
  Guest(name: "Annie", email: "a@b.c"),
]).count == 1
```

```console
$ lidra check guests.lid
Writing glue for github.com/samber/lo: uniq_by<closed, Text>
Writing glue for slices: max<Int>, sorted<Text>
Building github.com/samber/lo, slices
OK: 1 module, 2 functions, 1 test (1 run)
github.com/samber/lo is sealed into the program
slices is sealed into the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run guests.lid
Ann, Bo
9
apple fig pear
```

The typings keep the type parameters:

```lidra
fn uniq_by<T, U>(collection: List<T>, iteratee: fn(T) -> U) -> List<T>
fn max<E>(x: List<E>) -> E
fn sorted<E>(seq: List<E>) -> List<E>
```

Go compiles a generic function only for types that are named. Your call names them, so Lidra writes the few lines of Go for each set of types that the program uses, and `lidra check` lists them.

- **Numbers, `Text` and `Bool`** are Go's own types there, so `cmp.Ordered` and Go's `+` work on them.
- **Anything else**, such as the `Guest` record, passes through Go closed (`closed` in the output above). Go can copy it, compare it with `==` and hand it to your functions, and your program gets it back unchanged. That is all that `any` and `comparable` allow Go to do with a value.
- **A function that changes a list in place** and gives nothing, such as `slices.Sort` or `sort.Ints`, gives the changed list as its result. Lidra's lists are copied on their way to Go, so the change would otherwise be lost.
- **Go's empty value for a closed type** is no value, so a result that holds one fails the call and names the function.
- **Each new set of types** builds the Go part again, once.

A type parameter that needs arithmetic takes only numbers that Go knows. `Decimal` is not one:

```text
money.lid:7:24: sum takes Int, Int8, Int16, Int32, UInt8, UInt16, UInt32, UInt64, Float or Float32 here, and T is Decimal
    terminal.print("{try sum(prices)}")
                         ^
  try: a Float, such as const size: Float = 1.5
```

Of the 53 functions of `slices`, `maps` and `cmp`, 50 map. The other three change a map in place. Of `lo`'s 318 functions, 203 map.

:::planned
Generic types, such as a `Set[T]`, and a type parameter that asks for methods of its own, such as `T fmt.Stringer`, do not map in Lidra 0.2.0. Wrap them in a `.go` file beside the program.
:::

## Goroutines and channels

Lidra has no `async` to map: a Go function that blocks makes the call wait. What Go does with goroutines inside a call stays inside it.

- **In a sealed library**, goroutines carry on only while a call runs.
- **In a helper**, they run all the time, so a server that a call started keeps serving.
- **A sealed library that waits for something that cannot come** fails the call with a `GoError` named `Deadlock`, and the library starts afresh.

A function that takes or gives a channel cannot be called:

```text
refused.lid:3:8: time's after cannot be called directly: it gives a channel
  import after from go "time"
         ^
  try: a small Go file beside the program with a function that calls it
```

## What must be installed

| To | You need |
| --- | --- |
| Check and build | Go, from [go.dev/dl](https://go.dev/dl) |
| Seal Go into the program | The tools that seal any library (see [Where a library runs](where-libraries-run.md#what-sealing-needs)) |
| Run the built program | Nothing |

```text
Lidra needs Go for Go packages, and it is not installed.
  try: install it from go.dev/dl
```

## How it is built and where it runs

Lidra writes one bridge for all Go packages of a program, with a function for everything in them that maps. Calling another function of the same packages later builds nothing. Importing another package builds the bridge again.

All Go packages of a program run in the same place, with one Go runtime. That is why they can share values. `lidra check` says where, for each package. The places are described in [Where a library runs](where-libraries-run.md).

| The imports | `lidra check` says | A panic in a call | A panic in a goroutine of its own |
| --- | --- | --- | --- |
| Plain | `strings is sealed into the program` | `GoError` | `GoError` |
| Any of them says `access Network` or `access Programs` | `strings runs in a helper, since its import says access Network, and a sealed library has no way to the network. Nothing holds it to its access lines` | `GoError` | Ends the helper, and the call fails with `GoError` |
| `unsafe "reason"` | `strings runs directly in the program. As WebAssembly it is sealed all the same` | `GoError` | Ends the program |

What to expect from each:

- **Sealed.** Go's runtime comes along, so the first check of a program with Go takes 10 to 30 seconds, and the program grows by several megabytes: the `shop` example above builds to a 12.7 MB program. The first `lidra build` takes longer once more, half a minute for that example, because only a build makes a sealed library of this size run fast. Later builds reuse the result.
- **In a helper.** One connection to the network anywhere moves all Go packages there, since a sealed library has no sockets. The helper builds in seconds. Nothing holds it to its `access` lines.
- **With `unsafe`.** Go is linked into the program, and its runtime stays in it until the program ends.

A program with sealed Go builds for every output: a native program, a page and a `.wasm` file. One whose Go runs in a helper builds only as a native program.

## What cannot be called

In a trial with ten packages, 399 of 478 exported functions used only types that Lidra has a match for.

| In the package | What to do |
| --- | --- |
| A channel as an input or a result | A `.go` file beside the program with a function that calls it |
| A generic type, or a type parameter that asks for methods | A `.go` file that names the types |
| An interface for the program to fill | A form of the function that takes a `func`, or a `.go` file with the type |
| Options that are functions | Nothing: they are left out, and Go uses its defaults |

The file is imported like a package, as `stock.go` is on this page.

## See also

- [Using libraries from other languages](overview.md)
- [Typings files](typings.md)
- [Functions given to Go, Rust and C libraries](glue.md)
- [Where a library runs](where-libraries-run.md)
- [Rust](rust.md)
- [The project file](../packages/project-file.md)
