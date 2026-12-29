---
prefix: PY
---
# Python libraries

Status: approved by the owner.

## Context and Design Philosophy

Any package on PyPI works as published, native parts included, through the Python on the machine. It runs much as
[JavaScript](../js/js-design.md) does: one helper, started early, held back unless the import says more. The
[imports](../imports/imports-design.md) design has what all languages share. Figures come from [trials](../../trials/libraries/README.md).

## An example

```
import open from python "Pillow" module "PIL.Image" for Photos
  access Files

fn shrink(path: Text) fails PythonError {
  const photo = try open(fp: path)
  try photo.thumbnail(size: [320, 240])
  try photo.save(fp: "small.png")
}
```

```
typings for python "Pillow" module "PIL.Image"

type ImageFile freed by close

fn open(fp: Text) -> ImageFile

fn ImageFile.save(fp: Text)
fn ImageFile.thumbnail(size: List<Float>)
```

A package and what Python code imports often have different names. Lidra finds the module that has the imported name, and writes it in the
typings. Where several modules have the name, the check lists them and the import says which: `from python "Pillow" module "PIL.Image"`.
`lidra guide python Pillow/PIL.Image` shows one module.

## Reading its types

In this order: the package's own hints, typeshed's `types-` package, and then its code as a `guess`
([typings](../typings/typings-design.md)). In a package without hints, a default says much: `lang='en'` is a `Text`.

| Python | Shape |
|---|---|
| `str`, `bool`, `int`, `float`, `bytes` | `Text`, `Bool`, `Int`, `Float`, `Bytes`. An `int` beyond `Int` fails the call |
| `list`, `Sequence`, `Iterable`, a generator | `List<T>`, read to its end |
| `dict`, `set` | `Map`, `Set` |
| `tuple` | `List<T>` where all are of one type, otherwise a record with `first`, `second` and so on |
| `T \| None` | `Option<T>` as a result. As an input, the type itself where the program always gives it |
| A `datetime` that has no time zone | Its hint does not say so. The call fails, and a line with `LocalTime` settles it |
| `datetime`, `date`, `timedelta`, `Decimal`, `Path` | `Time`, `Date`, `Duration`, `Decimal`, `Text` |
| A dataclass, a named tuple or a `TypedDict` | A record |
| An `Enum` | A type with cases, `Text` for a `StrEnum`, or `Int` for an `IntEnum` |
| Any other class | A held `type`. `len(x)`, `x[i]`, `x[i] = v`, `for it in x`, `str(x)` and `x(...)` are its functions `count`, `item`, `set_item`, `items`, `to_text` and `call` |
| An input with a default | Left out where the program gives none, and otherwise named at the call. The name may be left out where every call gives it |
| An input that Python takes by name only | Named in the typings, so that a call may give it either way |
| `*args`, `**kwargs` | A `List` in the last place, and an option that is a `Map` |
| `Union[str, bytes]` | The one that the program gives |
| `Callable[[A], B]` | `fn(A) -> B` |
| `async def` | Waits, as every call does |
| `Any`, or nothing said | `Any`, or a guess |

- **numpy's arrays** are held. A list of numbers is given as it is, since numpy takes one, and `-> List<Float>` in the typings copies
  a result out. A single numpy number is an ordinary number.
- **What Python uses in `with`** is closed when its last holder lets go.

In nine packages, 221 of 444 functions map with nobody asked. One of several kinds stops most of the others, and the call itself answers that.

## Big lists

A list of numbers or `Bytes` of 64 KB or more does not travel as a message. The program and Python look at the same memory, and nobody writes anything for it:

```
const total = try sum(a: readings)
```

| Way | What happens |
|---|---|
| To a library that takes arrays, such as numpy | Nothing is copied. It gets an array over the program's own list |
| To one that wants a Python `list` or `bytes` | Python makes one from the shared memory: a copy, without a message |
| Back, where the shape says `List<Float>` | One copy into shared memory, which then is the program's list |
| `Bytes`, either way | A copy on each side, without a message |

- **The library may write into its array.** The system then gives it a page of its own, and the program's list stays as it is.
- **While Python keeps the array**, the program's list has one more holder. A change to it goes into a new list, as always when a list has two holders.
- **`Float` and the sized number types, `Int` included, are laid out as numpy lays them out.** A `List<Decimal>` or a list of lists still goes as a message. A table is given as one list
  and reshaped.
- **A library takes arrays** where its input says so (`ArrayLike`, `ndarray`), or where it says nothing and its package uses numpy. A file of the program's own that says nothing gets a list.
- **Only programs that import from Python** keep their big lists in memory that can be shared.

numpy summed 10 million numbers of a program in 14 ms, and gave back a list of as many in 82 ms. As messages, 2 million took about 6.5 seconds one way.

The shared memory is Linux's. Elsewhere, and between a library and a function that the program gives it, such a list goes as a message.

## Errors

`PythonError` has the words of the exception, its class as `name`, and the line of Python where it was raised. `error ValueError as BadInput` takes
the classes that come from `ValueError` too.

## Running

- **One Python serves all Python imports**, started in the background as `main` begins. It needs a `needs python` line, which `lidra add` writes.
- **A call costs about 40 µs.** The first took 20 ms, plus what the library needs to load: 65 ms for numpy. Both are done by the time `main` calls, in most programs.
- **One call runs at a time**, unless the import says `together`. Each call then has a thread of its own.
- **`async` functions share one event loop**, and always run several at once.
- **Nothing on the machine leaks in.** Python starts apart from its own installed packages and the user's settings, and finds only what `packages.lock` lists.
- **What a library prints** goes to standard error.

Packages are fetched with uv, or pip where there is no uv, as wheels: ready-made, so nothing of theirs runs. A package that has only source needs `scripts`
and a reason. A wheel with native parts fits one system, so a program for another gets that system's wheels.

## Holding it back

Python tells a hook before it opens a file, starts a program or connects. Lidra's hook refuses what no `access` line allows, and the error
names the line to add. In the trial it refused all three, also when numpy and Pillow asked.

It guards against accidents only. Native code that asks the system itself is not seen, and one Python means one list for all Python imports.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Which Python | The machine's, as for Node | One that Lidra fetches | A program would grow by a whole Python, and `needs` already says which version |
| Where it runs | A helper | Inside the program | Python's interface needs one exact version, and a fault in a native package would end the program |
| | | Sealed, as WebAssembly | Most native packages have no WebAssembly wheel |
| Arrays | Held | Copied into a `List` each time | Ten steps on an array would copy it twenty times |
| Asking for shared memory | It happens by itself | A word in the shape or a type of its own | The result is the same, so there is nothing for the author to decide |
| | | Read-only memory for the library | Some functions work in place and would fail |
| Several at once | Asked for with `together` | Always | Many packages keep things in their module and expect one caller |

## Open Questions & Future Decisions

### Deferred
1. Notebooks.
2. Sharing big lists with JavaScript and Java.
