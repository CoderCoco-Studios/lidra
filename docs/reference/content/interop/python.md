---
title: Python
summary: How a Lidra program adds, imports and calls PyPI packages, Python's own modules and Python files of your own: numpy, async functions, Python versions.
---

Any package on PyPI works in a Lidra program as it is published, and so do the modules that come with Python. The library runs in the Python that is installed on the machine, in a helper process beside the program. Its types are read from its type hints.

This page is the whole of Python in one place. It assumes [Using libraries from other languages](overview.md), which explains the model that all languages share.

## Adding a package

```console
$ lidra add python humanize
Fetching humanize 4.17.0
Added humanize 4.17.0.
```

`lidra add python name` takes the newest version from PyPI. The command writes two lines into the project file, if they are not there yet:

```text
project Sizes
  needs python 3.13
  python "humanize" 4.17.0
```

- `python "humanize" 4.17.0` is the package at an exact version. The lock file holds its checksum, and those of the packages it depends on.
- `needs python 3.13` is the Python that the program needs. `lidra add` writes the version of the Python on this machine. See [Python versions](#python-versions).

Three things hold for every Python package:

- **A package comes as a wheel**, the built form that PyPI serves, so none of its code runs while it is fetched. A package that comes only as source has to run its own code to be built, and the tool refuses that until the project file allows it:

  ```text
  greet comes as source, so its own code has to run to build it.
    try: in project.lid:
        python "greet" 1.0 from "greet"
          scripts "why it may run"
  ```

- **A wheel on disk is added with `from`.** `lidra add python greetings from greetings-1.2-py3-none-any.whl` writes `python "greetings" 1.2 from "greetings-1.2-py3-none-any.whl"`.
- **The program sees only the packages in its project file** (`PY-011`). A package that happens to be installed for the machine's Python is not there: importing it is refused with `yaml is not in project.lid` and `try: lidra add python yaml`, and Python code that imports it fails with `ModuleNotFoundError`.

Packages are kept in Lidra's cache folder, once for the whole machine. See [The project file](../packages/project-file.md) and [What a package can do](../packages/security.md).

## Importing and calling

```lidra
module Sizes "Show the size of a file the way people say it."
  rule rounded "A million bytes are shown as 1.0 MB."

import naturalsize, intcomma from python "humanize"
  access none

fn size(bytes: Int) -> Text fails PythonError { try naturalsize(bytes) }

fn run(terminal: system.Terminal) fails PythonError {
  terminal.print(try size(1000000))
  terminal.print(try naturalsize(1000000, binary: true))
  terminal.print(try intcomma(1234567))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}

test rounded: size(1000000) == "1.0 MB"
```

```console
$ lidra check sizes.lid
Wrote typings/humanize.python.types.lid
OK: 1 module, 2 functions, 1 test (1 run)
Needs Python 3.13, for humanize
native: yes. page: no, it has no Screen and 1 more. wasm: no, humanize needs Python (sizes.lid:4).
$ lidra run sizes.lid
1.0 MB
976.6 KiB
1,234,567
```

- **Python's names are already Lidra's.** `naturalsize` and `read_stock` are spelled the same on both sides. A class keeps its capital letter.
- **An input with a default is a named input that you may leave out.** Python's `naturalsize(1000000, binary=True)` is `naturalsize(1000000, binary: true)`.
- **Every call can fail with `PythonError`**, so it stands after `try` or in a `match`. See [Errors](#errors).
- **The test called the real library**, which is what `1 test (1 run)` reports. [Mocks](../testing/mocks.md#a-library-in-another-language) says when a test needs a mock or a `test real` line instead.

The tool wrote the typings from humanize's hints, one line for each function that the program calls, with the inputs that the calls use:

```lidra
typings for python "humanize"

fn naturalsize(value: Int, options { binary: Bool }) -> Text

fn intcomma(value: Int) -> Text
```

`lidra guide python humanize` lists what a package offers before you import anything.

### A module inside a package

`import x from python "humanize"` looks for `x` in the package's top module first. When the name is found in several inner modules instead, the checker names them:

```text
greet.lid:3:8: several modules of greetings have hello: greetings.loud, greetings.words
  import hello from python "greetings"
         ^
  try: from python "greetings" module "greetings.loud"
```

The `module` clause names the one you mean:

```lidra
import hello from python "greetings" module "greetings.loud"
```

Each module of a package has a typings file of its own, here `typings/greetings-greetings.loud.python.types.lid`, with the first line `typings for python "greetings" module "greetings.loud"`. `lidra guide python greetings/greetings.loud` lists one module.

## Python's own modules

A module that comes with Python needs no line in the project file except the `needs` line:

```text
project Notes
  needs python 3.10
```

```lidra
import shorten from python "textwrap"
  access none

fn preview(note: Text) -> Text fails PythonError {
  try shorten(text: note, width: 24, placeholder: " ...")
}

fn run(terminal: system.Terminal) fails PythonError {
  terminal.print(try preview("Buy tea, milk and a new kettle before Friday"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run notes.lid
Buy tea, milk and a ...
```

Without the `needs` line the checker says `textwrap needs Python, and project.lid has no line for it`, and offers `needs python 3.13`.

## A Python file of your own

A name that ends in `.py` is a file beside the program. It needs no package line:

```python
class SoldOut(ValueError):
    pass


def reserve(item: str, amount: int = 1) -> str:
    if amount > 3:
        raise SoldOut(f'only 3 {item} left')
    return f'{amount} {item} reserved'


def read_stock(path: str) -> str:
    with open(path) as file:
        return file.read().strip()
```

```lidra
import reserve, read_stock from python "stock.py"

fn run(terminal: system.Terminal) fails PythonError {
  terminal.print(try reserve("kettles"))
  terminal.print(try reserve(item: "kettles", amount: 2))
  ...
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run stock.lid
1 kettles reserved
2 kettles reserved
...
```

The typings file is `typings/stock.py.python.types.lid`. This is the place for the few lines of Python that give an awkward library a form Lidra can call. The file may import any package that the project file lists.

## How Python types are read

The tool reads types in this order: the package's own hints, the hints that typeshed publishes for it, and then the code itself. It fetches mypy once to read them.

| Python hint | In the typings |
| --- | --- |
| `str`, `bool`, `int`, `float`, `bytes` | `Text`, `Bool`, `Int`, `Float`, `Bytes` |
| `list[T]`, `Sequence[T]`, `Iterable[T]`, `Iterator[T]`, a generator | `List<T>` |
| `dict[K, V]`, `set[T]` | `Map<K, V>`, `Set<T>` |
| `tuple[T, ...]`, or a tuple whose parts have one type | `List<T>` |
| `tuple[str, int]` | A record with the fields `first`, `second` and so on |
| `T \| None`, `Optional[T]` | `T?` |
| `datetime`, `date`, `timedelta` | `Time`, `Date`, `Duration` |
| `Decimal`, `Path` | `Decimal`, `Text` |
| A dataclass, `NamedTuple` or `TypedDict` | A record |
| An `Enum` | A type with cases. A `StrEnum` is `Text`, an `IntEnum` is `Int` |
| `Literal['fast', 'slow']` | `"fast" or "slow"` |
| `Callable[[str], str]` | `fn(Text) -> Text` |
| Any other class | A held type |
| `Any`, or no hint | `Any`, and the line is marked `guess` |

[How types cross over](types.md) says what happens to each value on the way, with the edge cases.

### Inputs

Python has more kinds of input than Lidra. Each has one spelling in the typings:

```python
def join(words: list[str], between: str = '-', *, end: str = '') -> str: ...
def tag(text: str, *, by: str) -> str: ...
def longest(*words: str) -> str: ...
def describe(**sizes: int) -> str: ...
def kind_of(value: Union[str, bytes]) -> str: ...
def speed(how: Literal['fast', 'slow']) -> int: ...
```

```lidra
fn join(words: List<Text>, options { between: Text, end: Text }) -> Text

fn tag(text: Text, by "by": Text) -> Text

fn longest(each words: List<Text>) -> Text

fn describe(options { sizes "**sizes": Map<Text, Int> }) -> Text

fn kind_of(value: Bytes) -> Text

fn speed(how: "fast" or "slow") -> Int
```

| In Python | In the typings | The call in Lidra |
| --- | --- | --- |
| An input with a default | A name inside `options { }` | `join(words: w, between: " and ")`, or left out |
| A keyword-only input without a default, after `*` | `by "by": Text` | `tag(text: "tea", by: "b")` |
| `*words` | `each words: List<Text>`, the last input | `longest(["tea", "kettle"])`, one list |
| `**sizes` | An option holding a `Map` | `describe(sizes: ["cups": 6, "pots": 1])` |
| `Union[str, bytes]` | The type that your call gives | `kind_of("tea".bytes)` |
| `Literal[...]` | The texts it allows | `speed("fast")` |

```console
$ lidra run calls.lid
tea-milk
tea and milk.
<b>tea</b>
kettle
cups 6, pots 1
bytes
9
a bad word
```

A text that the `Literal` does not allow is refused: `how is "fast" or "slow", not "quick"`.

Where a hint allows several types, the tool writes one of them, and it is worth a look. humanize's `intcomma` takes a number of either kind or a text. For the call `intcomma(1234567)` the tool wrote `value: Float`, and the program printed `1,234,567.0`. Changing the line to `value: Int` by hand gives `1,234,567`. The line needs no `own`, because the library's hints allow an `int`. See [Marks](typings.md#marks).

### Code without hints

```python
def finish(sentence, end='.'):
    return sentence + end
```

```lidra
fn finish(sentence: Any, options { end: Text }) -> Any
  guess
```

A default value says the type of its input: `end='.'` is a `Text`. The rest is `Any`, and the line is marked `guess`. The program reads the result with `Any.read`, which fails with `WrongKind` when the value is not of the type it names:

```lidra
const done = try finish("Buy tea", end: "!")
const sentence: Text = try Any.read(done)
```

[Libraries with no types](typings.md#libraries-with-no-types) covers `Any`, and how a guess becomes a sure line.

## Classes

A Python class is imported by its name and made by calling it. An object of the class is held by the program and lives in Python. `len(box)` is `box.count()`, `box[1]` is `box.item(1)`, and `str(box)` is `box.to_text()`. A class that works with Python's `with` gets `freed by close` in its typings, so it is closed when the program lets go of it (`PY-007`).

[Classes, held objects and callbacks](classes-and-callbacks.md#python-classes) has a whole class with its typings and its output. A function given to a Python library, such as a `key` or a `Callable`, is covered there too.

## Async functions

An `async def` is called like any other function. The call waits for its result:

```python
async def ask_supplier(item: str) -> str:
    await asyncio.sleep(1)
    return f'{item} on its way'
```

```lidra
const start = clock.now()
const answers = try ["tea", "milk", "cups"].map_together(fn(item) {
  try ask_supplier(item)
})
terminal.print(answers.join(", "))
terminal.print("{(clock.now() - start).whole_seconds()} second")
```

```text
tea on its way, milk on its way, cups on its way
1 second
```

The typings line is `fn ask_supplier(item: Text) -> Text`. Nothing in it says that the function is `async`. All `async` calls of a program run on one event loop in the helper, so three calls that each wait a second are done in one second.

## Several calls at once

Calls to a function that is not `async` take turns: the second starts when the first is done. The `together` line under the import lets them run at the same time:

```python
def count_slowly(item: str) -> str:
    time.sleep(1)
    return item
```

```lidra
import count_slowly from python "stock.py"
  together

fn run(terminal: system.Terminal, clock: system.Clock) fails PythonError {
  const start = clock.now()
  const counted = try ["tea", "milk", "cups"].map_together(fn(item) {
    try count_slowly(item)
  })
  terminal.print(counted.join(", "))
  terminal.print("{(clock.now() - start).whole_seconds()} seconds")
}

fn main(terminal: system.Terminal, clock: system.Clock) exits 1 {
  match run(terminal, clock) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run counting.lid
tea, milk, cups
1 seconds
```

Without the `together` line the same program prints `3 seconds`.

:::warning
`together` is your promise that the library can run two calls at once. Python's types do not say so, and Lidra cannot check it. A library that keeps state between calls and is not built for threads gives wrong answers under it.
:::

## numpy and big lists

```console
$ lidra add python numpy
Fetching numpy 2.6.0
Added numpy 2.6.0.
```

```lidra
import sum, cumsum from python "numpy"
  access none

fn readings(count: Int) -> List<Float> {
  var all: List<Float> = []
  for _ in 1 to count { all = all.add(0.5) }
  all
}

fn total(all: List<Float>) -> Float fails PythonError { try sum(a: all) }

fn run(terminal: system.Terminal) fails PythonError {
  const all = readings(1000000)
  terminal.print("{try total(all)}")
  const running = try cumsum(a: all)
  const last = try running.item([999999])
  terminal.print("{last}")
  const copied = try running.tolist()
  terminal.print("{copied.count}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}

test total: total(readings(1000000)).near(other: 500000.0, within: 0.001)
```

```console
$ lidra run readings.lid
500000
500000
1000000
```

- **A big list of numbers is shared, not sent.** A `List<Float>` or `List<Int>` of 64 KB or more reaches Python through memory that both processes see, and arrives as a numpy array where the function takes one. In the design's measurement, numpy summed ten million numbers handed over this way in 14 ms. Sent as a message, two million took about 6.5 seconds.
- **Sharing works on Linux.** On other systems, and for a `List<Decimal>` or a list of lists, the list goes as a message, with the same result.
- **An array that comes back is held.** `cumsum` gives an `Ndarray`, which stays in Python. Ask it for what you need: `running.item([999999])` is one number, and `running.tolist()` copies the whole array into a Lidra list.
- **A single numpy number is an ordinary number.** `sum` gives a `Float`.

numpy's hints are wide, so two lines of the typings were narrowed by hand. The tool wrote `-> Any` for both methods, and the file says what this program gets:

```lidra
typings for python "numpy"

type Ndarray

fn sum(a: List<Float>) -> Float

fn cumsum(a: Any) -> Ndarray

fn Ndarray.item(each args: List<Int>) -> Float
fn Ndarray.tolist() -> List<Float>
```

## Access

A Python library reaches nothing unless its import says so. `read_stock` in the file above opens a file. Without an access line, Python gets a `PermissionError` at the moment it tries:

```text
stock may not reach files here. Its import needs: access Files
```

```lidra
import read_stock from python "stock.py"
  access Files
```

With the line, the call gives `kettles 3`. A library may always read its own code and the packages of the program. `access none` says in the source that the library needs nothing.

Lidra watches what Python does through Python's own audit hook, so the check holds for Python code and for the usual ways to reach files, the network and other programs. It is not a wall: a package with compiled code of its own can go around it. [Access, crashes and unsafe](access-and-safety.md#what-a-library-may-reach) has every access line and says how firmly each language is held.

What a library prints goes to the program's error output, not to its output, so it cannot mix into what the program writes.

A Python import cannot be `unsafe`: `Python runs beside the program, so its import cannot be unsafe`.

## Errors

A Python exception becomes a `PythonError` value. The program takes it apart with `match`:

```lidra
match reserve(item: "kettles", amount: 5) {
  PythonError(library, name, said) => terminal.print(
    "{library} | {name} | {said}",
  )
  done => terminal.print(done)
}
```

```text
stock.py | SoldOut | only 3 kettles left
```

| Field | Holds |
| --- | --- |
| `library` | The library's name as the import writes it |
| `name` | The exception's class, such as `SoldOut` or `ValueError` |
| `said` | The exception's words |
| `trace` | Where in the Python code it was raised |

An `error` line under the import gives one class of exception a name of your own. It takes the subclasses too (`PY-009`), so `error ValueError as BadWord` also catches `SoldOut` above:

```lidra
import check from python "words.py"
  error ValueError as BadWord

error BadWord "That is no word."

match check("") {
  BadWord => terminal.print("a bad word")
  PythonError(said) => terminal.print(said)
  word => terminal.print(word)
}
```

When Python itself stops, the call that was running fails with a `PythonError` that says so, and the next call starts a fresh Python:

```text
Python stopped with exit code 3 while stock ran shut_down
1 cups reserved
```

What the library held in memory is gone with the old process. See [When a library crashes](access-and-safety.md#when-a-library-crashes).

## Python versions

The project file says which Python the program needs:

| Line | Means |
| --- | --- |
| `needs python 3.13` | The lowest version it needs |
| `needs python 3.13 exactly` | Only that version will do. Any 3.13 counts |

`lidra build` says what another machine needs:

```console
$ lidra build sizes.lid
Built sizes
Another machine needs Python 3.13 or newer, and the folder sizes.python beside the program.
```

The folder `sizes.python` holds the packages and the helper. Copy it with the program. The machine that runs the program needs Python and that folder. It does not need mypy.

| On the machine | The program |
| --- | --- |
| An older Python | Starts, with a warning: `warning: Notes needs Python 3.14 or newer, and found 3.13.18. It starts anyway.` |
| Another version than `exactly` names | Does not start: `Notes needs exactly Python 3.12, and found 3.13.18.` and `Install it from python.org.` |

## How it runs

- **One Python serves all Python imports of a program.** One library's objects can be given to another.
- **It starts as `main` begins** and ends with the program. A program that can reach no call to a Python library never looks for Python.
- **A call is a message to the helper**, except for big lists of numbers, which are shared. See [Where a library runs](where-libraries-run.md).
- **mypy is needed only to check.** A built program runs without it.

## What cannot be called

| In Python | What happens | What to do |
| --- | --- | --- |
| A package that comes only as source | `lidra add` refuses it until the project file says `scripts` and a reason | Add the line, or use a wheel |
| A function that gives a `datetime` without a zone | The call fails where the line says `Time` | Write `LocalTime` in the typings line |
| An `int` too big for Lidra's `Int` | The call fails: `is too big or too small` | Have Python give a `str`, and read it in Lidra |
| A generator that never ends | The call reads it to its end, so it does not come back | A Python file that gives the values in parts |
| A subclass of a library's class | Lidra has no classes | A Python file beside the program |
| Python in a web page or a `.wasm` file | `lidra check` says `wasm: no, humanize needs Python` | Build the native program |
| An `unsafe` Python import | Refused by the checker | Leave the line out |

In each case but the last two, the way out is a few lines of Python in a file beside the program, which give the function a form that Lidra can call.

:::planned
Calling Lidra from a Python notebook, and sharing big lists between Python and a JavaScript or Java library without copying, are not in Lidra 0.2.0.
:::

## See also

- [Using libraries from other languages](overview.md)
- [Typings files](typings.md)
- [How types cross over](types.md)
- [Classes, held objects and callbacks](classes-and-callbacks.md)
- [Access, crashes and unsafe](access-and-safety.md)
- [The project file](../packages/project-file.md)
