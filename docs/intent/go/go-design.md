---
prefix: GO
---
# Go libraries

Status: approved by the owner.

## Context and Design Philosophy

Any Go module works as published, and so does Go's own standard library. Go's types map almost entirely. What they do not say is
whether a pointer may be `nil`, so that is checked while the program runs. The [imports](../imports/imports-design.md)
design has what all languages share. Figures come from [trials](../../trials/libraries/README.md).

## An example

```
import new_version, Version from go "github.com/Masterminds/semver/v3" for Releases

fn is_newer(left: Text, right: Text) -> Bool fails GoError {
  const old = try new_version(right)
  const new = try new_version(left)
  try new.greater_than(old)
}
```

```
typings for go "github.com/Masterminds/semver/v3"

type Version

fn new_version(v: Text) -> Version
fn Version.greater_than(o: Version) -> Bool
```

## Reading its types

Lidra runs a small Go program that uses Go's own type checker, `go/types`. Ten packages took 2.3 seconds.

| Go | Shape |
|---|---|
| `string`, `bool`, `int`, `int8` to `uint64`, `float32`, `float64` | `Text`, `Bool`, `Int`, and the number type of the same size |
| `[]T`, `map[K]V`, `[]byte` | `List<T>`, `Map<K, V>`, `Bytes` |
| `(T, error)` | `T`: an error fails the call |
| `(T, bool)` | `Option<T>`, `None` for `false`, where the second value is named `ok` or has no name |
| `(A, B)` | A record with Go's names for them, or `first` and `second` |
| `time.Time`, `time.Duration` | `Time`, `Duration` |
| A struct, all of whose fields are public and map | A record |
| Any other struct, and an interface | A held `type` |
| `func(A) B` | `fn(A) -> B` as an input, see [glue](../glue/glue-design.md). A result, such as an option, is held |
| `...T` | `each`: a list. Where `T` does not map, such as options that are functions, it is left out and Go gets none |
| `io.Reader`, `io.Writer` | `Bytes`, and `out` with what was written |
| `String() string` of a type | `to_text` |
| `context.Context` | Not in the shape. A call whose time is up is stopped as a whole |
| `any` | `Any` |

- **A `nil`** that comes back where the shape says a value makes the call fail: `new_version gave nil`. The message suggests
  `-> Option<Version>`, which is written in the typings with `own`.
- **A struct from Go that Lidra makes** is named with its fields, like any record. A held one with public fields can be made the same way:
  `Client(timeout: ...)`. Each public field that maps can be read by its name, and set with `set_` before it.
- **A type of another package** says whose it is: `type Image from "image"`. All packages of the program that name it mean the same
  type, so a picture that `image/png` read can be given to `image/jpeg`. Only the package itself, once imported, offers all of
  its functions.
- **A held type that fits an interface** of its package gives itself as one: `picture.as_image()`.
- **A type that can be read from**, such as a response's body, has `read_all`.
- **A `.go` file beside the program** covers what does not map. It can use every module in `packages.lid`.

In ten packages, 399 of 478 functions map.

## Generic functions

```
import uniq_by from go "github.com/samber/lo" for Guests

const each_once = try uniq_by(collection: guests, iteratee: fn(guest) { guest.email })
```

```
fn uniq_by<T, U>(collection: List<T>, iteratee: fn(T) -> U) -> List<T>
```

Go compiles a generic function only for types that are named. The call names them, so Lidra writes the few lines for each set of types that the program uses, as it does for
[glue](../glue/glue-design.md).

- **Numbers, `Text` and `Bool`** are Go's own types there, so `cmp.Ordered` and Go's `+` work.
- **Anything else**, such as a record or a `Decimal`, passes through Go closed: Go can copy it, compare it with `==` and hand it to the program's functions, and the program
  gets it back unchanged. That is all that `any` and `comparable` allow Go to do.
- **A type that asks for functions of its own**, `T fmt.Stringer`, does not map. The check says so.
- **Go's empty value** for a closed type is no value, so a result that holds one makes the call fail.
- **`iter.Seq<T>`** is a `List<T>`, read to its end, and `iter.Seq2` a `Map`.
- **A function that changes a list in place** and gives nothing, such as `slices.Sort` or `sort.Ints`, gives the changed list as its result: Lidra's lists are copied on their way, and
  the change would be lost.

Of the 53 functions of `slices`, `maps` and `cmp`, 50 map. The other three change a map in place, which would be lost. Of `lo`'s 318, 203 map: most of the others give or take
pairs, channels or types that are generic themselves.

## Errors

`GoError` has the error's words, and `name`: the package's own error value that `errors.Is` finds, such as `ErrNotFound`, otherwise
the error's type. An import's `error ErrNotFound as Missing` uses it. A panic gives a `GoError` named `Panic`.

## Building and running

As for [Rust](../rust/rust-design.md), one bridge holds all that maps, and is built once for each version.

- **Sealed is the usual place.** Go's own runtime comes along, so the first build takes about 15 seconds and adds about 6 MB
  to the program. Further calls to the same package build nothing.
- **All Go packages of a program are sealed together**, with one runtime: one package's values can be given to another, and the 6 MB are
  there once. Adding a package builds it again.
- **With `access Network` or `access Programs`, all of them run in one helper**: WebAssembly has no connections to offer. It builds in under
  a second and starts in 6 ms. A panic in a goroutine of its own ends the helper, and never the program.
- **`unsafe`** links Go into the program. Go's runtime then stays in it until the end, and a panic in a goroutine ends the program.
- **Goroutines carry on only while a call runs** in a sealed library. In a helper they run all the time.
- **Building needs Go.** Running needs nothing.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where Go runs | Sealed, unless it needs the network | A helper always: it builds in a second | Sealed is held to its `access` lines, about 6 times quicker to call, and works where the program is WebAssembly |
| | | TinyGo, for a smaller runtime | It lacks parts of Go, so some libraries would not work as published |
| `nil` | Checked at the call | `Option` for every pointer | Nearly every result would need opening, for a `nil` that seldom comes |
| How many runtimes | One for all Go packages | One for each | 6 MB and 15 seconds each, and values could not pass between them |
| `context.Context` | Given by Lidra | An input | Lidra's own time limits already say what it is for |
| A type of another package | Named with its package, and shared | A copy for each package | Values pass between packages in most Go programs |
| | | An import in the typings | The file would change with what else the program imports |
| Records in a generic function | Closed | A Go struct with the same fields | Go cannot reach a field through a type parameter, so the struct would be copied both ways for nothing |
| Options that are functions | Left out | Closing the function | Go itself makes them optional, and many packages end each function with them |

## Open Questions & Future Decisions

### Deferred
1. Channels.
2. Generic types, such as `Set[T]`.
