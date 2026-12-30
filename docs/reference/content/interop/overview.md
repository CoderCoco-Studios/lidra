---
title: Using libraries from other languages
summary: How a Lidra program adds, imports and calls a published JavaScript, Python, Java, Rust, Go or C library, and what the tool writes for it.
---

A Lidra program can call a library written in JavaScript, Python, Java, Kotlin, Rust, Go or C. The library is used as it is published on npm, PyPI, Maven Central, crates.io, a Go module path or as C source. Nobody writes a wrapper for it, and the call looks like a call to a Lidra function.

You use a library when the work is already done well elsewhere: a parser, a database driver, a numeric package. This page teaches the model that all six languages share. Each language then has a page of its own.

## Use a library in three steps

The program below gives each blog post a web address. It uses `slugify`, a package on npm.

```lidra
goal Blog "Give every post a web address made from its title."
  rule plain "An address has only small letters, digits and hyphens."

module Addresses for Blog

import slugify from js "slugify" for Blog

fn address(title: Text) -> Text fails JSError {
  try slugify(title, lower: true, strict: true)
}

fn main(terminal: Terminal) fails JSError {
  terminal.print(try address("Hello, World!"))
}

test plain: address("Hello, World!") == "hello-world"
```

1. **Add the package.** `lidra add` fetches the newest version and writes it into the project file.

   ```console
   $ lidra add js slugify
   Fetching slugify 1.6.9
   Added slugify 1.6.9.
   ```

2. **Import it and call it.** The import names the language, the package and the goal that the program uses it for. Every call to a library can fail, so the call stands after `try` or in a `match`, and the function lists `JSError`.

3. **Check.** `lidra check` reads the library's own types and writes them down in Lidra, in a typings file.

   ```console
   $ lidra check addresses.lid
   Wrote typings/slugify.js.types.lid
   OK: 1 goal, 2 functions, 1 test (1 run)
   Needs Node 22.24, for slugify
   Node here cannot refuse the network, so nothing holds slugify back from it. Node 25 can
   native: yes. page: no, it has no Screen. wasm: no, Lidra could not compile its libraries (addresses.lid:6).
   ```

The program then runs like any other:

```console
$ lidra run addresses.lid
hello-world
```

The test ran too, against the real library. A library that only computes is called for real in tests. One that can reach the network has to be replaced by a mock, or its import has to say why the real one is safe. See [Mocks](../testing/mocks.md#a-library-in-another-language).

If you forget the first step, the checker gives the command:

```console
$ lidra check addresses.lid
addresses.lid:6:1: slugify is not in packages.lid
  import slugify from js "slugify" for Blog
  ^
  try: lidra add js slugify
  goal Blog: Give every post a web address made from its title.
```

:::note
Lidra 0.2.0 names the project file `packages.lid` in its messages. This documentation calls it the project file, `project.lid`. See [The project file](../packages/project-file.md).
:::

## The import

```lidra
import slugify from js "slugify" for Blog
```

| Part | Means |
| --- | --- |
| `slugify` | What the program takes from the library: a function, a class or a type. Several names are separated by commas, and `name as other` gives one another name in this file |
| `js` | The language: `js`, `python`, `java`, `rust`, `go` or `c` |
| `"slugify"` | The library's name in its own registry |
| `for Blog` | A goal of this file. It says why the program depends on the library, and it is required |

Names are written Lidra's way, and the tool finds the library's own spelling. JavaScript's `readFileSync` is `read_file_sync`. A class or a type keeps its capital letter.

Lines can follow the import, each indented under it. They say how far the library is trusted and how the program treats it:

| Line | Says | Described in |
| --- | --- | --- |
| `access Files, Network` | What the library may reach. `access none` is the same as no line | [Access, crashes and unsafe](access-and-safety.md#what-a-library-may-reach) |
| `access everything "why"` | The library is not held back, for this reason | [Access, crashes and unsafe](access-and-safety.md#what-a-library-may-reach) |
| `unsafe "why"` | A C, Rust or Go library runs directly inside the program | [Access, crashes and unsafe](access-and-safety.md#unsafe) |
| `together` | The library may run several calls at once | [Access, crashes and unsafe](access-and-safety.md#several-calls-at-once) |
| `error E_BUSY as Busy` | One of the library's errors becomes one of the program's | [Access, crashes and unsafe](access-and-safety.md#giving-a-librarys-error-a-name) |
| `rule name "..."` | Something the program relies on the library to do. It needs a test, like any rule | [Intent: goals, rules and choices](../guide/intent.md) |
| `test real "why"` | Tests may call the real library although it can reach the network | [Mocks](../testing/mocks.md#nothing-real-by-accident) |

The grammar of an import is in [Source files](../reference/source-files.md#importing-from-a-library-or-a-package).

## The two files

Two files beside the program hold everything about its libraries. Both belong in version control.

### The project file

The project file lists every package of every language, each at an exact version, and the runtimes the program needs:

```text
project Addresses
  needs node 22.24
  js "slugify" 1.6.9
```

`lidra add` writes these lines, so you seldom edit the file by hand. A second file, `packages.lock`, holds a checksum for each package and is written by the tool alone. [The project file](../packages/project-file.md) describes every line.

### The typings file

Each library has one typings file, `typings/<library>.<language>.types.lid`. It says in Lidra's types what the library takes and gives back:

```lidra
typings for js "slugify"

fn slugify(string: Text, options { lower: Bool, strict: Bool }) -> Text
```

- **The tool writes it** from the library's own types: TypeScript declarations, Python type hints, a Rust crate's signatures, a Go package's, Java class files, or a C header.
- **It holds only what the program uses.** `slugify` has five options. The file lists the two that the program gives. When a call names another, `lidra check` adds it.
- **You can correct it.** A library's types can be wrong or missing. A line you write yourself says `own` and why, and the tool then leaves it alone.
- **It is held to.** Each call is checked against its line before the program runs, and each value that comes back is checked against it while the program runs.

[Typings files](typings.md) is the reference for this file.

:::why
Types live in a file of their own, and not under each import, so that two files that import one library cannot disagree about it, and so that a correction has one place. They are written in Lidra, and not left in the library, so that an agent reads one short file in one language to learn what a call needs.
:::

## Look before you call

`lidra guide` prints what a library offers, as the lines a typings file would hold:

```console
$ lidra guide js slugify
typings for js "slugify"

fn slugify(
  string: Text,
  options {
    replacement: Text,
    lower: Bool,
    strict: Bool,
    locale: Text,
    trim: Bool
  }
) -> Text

fn extend(args: Map<Text, Any>)
```

A function's name after the library's shows that function alone: `lidra guide js slugify slugify`.

## Commands

| Command | Does |
| --- | --- |
| `lidra add js slugify` | Adds the newest version of a package to the project file |
| `lidra add js slugify 1.6.5` | Adds that version |
| `lidra add python humanize` | The same for PyPI. Also `java` (`org.jsoup:jsoup`), `rust`, `go` (the module's path) and `c` |
| `lidra remove js slugify` | Takes the package out. Its typings file stays until you delete it |
| `lidra update` | Lists newer versions, and changes nothing |
| `lidra update js slugify` | Takes the newest version, then checks the program and runs its tests |
| `lidra guide js slugify` | Shows what a library offers |
| `lidra typings` | Lists the lines of typings files that are not sure |
| `lidra intent file.lid` | Lists, among other things, each package, the goal it serves and what the libraries of each language may reach |

```console
$ lidra update
js slugify 1.6.5, newest 1.6.9
  try: lidra update js slugify
$ lidra update js slugify
Fetching slugify 1.6.9
Updated slugify from 1.6.5 to 1.6.9.
OK: 1 goal, 2 functions, 1 test (1 run)
```

[lidra add, remove, update and find](../tool/packages.md) is the reference for these commands.

## What needs no package

Some imports have no line in the project file:

| Import | Example |
| --- | --- |
| A runtime's own modules | `from js "node:path"`, `from python "json"`, `from go "net/url"`, `from java "java.time"` |
| A file of that language beside the program | `from js "./steps.js"`, `from python "stock.py"`, `from rust "words.rs"`, `from go "tools.go"`, `from java "Tools.java"`, `from c "dice.h"` |

A file beside the program is how you reach what Lidra cannot call directly, such as a function that takes a generic type of the library's own. A few lines in the library's language give it a plain form, and you import that file like any library. The file can use every package of its language that the project file lists.

A JavaScript, Python or Java import still needs its runtime, so the project file needs a `needs` line. The checker gives it:

```console
$ lidra check names.lid
names.lid:6:1: node:path needs Node, and packages.lid has no line for it
  import basename from js "node:path" for Files
  ^
  try: needs node 22.24
  goal Files: Name a file without its folder.
```

## Every call can fail

Lidra cannot see inside a library, so no import can promise that a call succeeds. Each language has one error type:

| Language | Error |
| --- | --- |
| JavaScript | `JSError` |
| Python | `PythonError` |
| Java, Kotlin | `JavaError` |
| Rust | `RustError` |
| Go | `GoError` |
| C | `CError` |

All six have the same fields: `library`, `name`, `code`, `said` and `trace`. A thrown exception, a returned error, a panic, a value that does not fit its typings line and a crash of the library all arrive as this error. The program goes on. [Access, crashes and unsafe](access-and-safety.md#the-errors) covers them.

## What works in each language

| | JavaScript | Python | Java, Kotlin | Rust | Go | C |
| --- | --- | --- | --- | --- | --- | --- |
| Language word | `js` | `python` | `java` | `rust` | `go` | `c` |
| Packages come from | npm | PyPI | Maven Central | crates.io | A module path | Source at an address or in a folder, or the system's copy |
| Types are read from | TypeScript declarations, `@types`, then the code | Type hints, typeshed, then the code | Class files | The crate | The package | The header, and your answers |
| A line can be a `guess` | Yes | Yes | No | No | No | No |
| Where it runs | Node, in a helper | Python, in a helper | A JVM, in a helper | Sealed inside the program | Sealed inside the program | Sealed inside the program |
| Needed to run a built program | Node | Python | Java | Nothing | Nothing | Nothing |
| Held to its `access` lines | Against accidents | Against accidents | No | Yes, when sealed | Yes, when sealed | Yes, when sealed |
| `unsafe` | Refused | Refused | Refused | Allowed | Allowed | Allowed |
| Classes and held values | Yes | Yes | Yes | Types with functions | Types with functions | Types with `freed by` |
| Takes a Lidra function | Yes | Yes | Yes | Yes, through glue | Yes, through glue | Yes, with a line in the typings |
| A file of your own | `"./mine.js"` | `"mine.py"` | `"Mine.java"` | `"mine.rs"` | `"mine.go"` | `"mine.h"` |
| Goes into a web page or a `.wasm` file | Yes | No | No | Yes | Yes | Yes |
| Error | `JSError` | `PythonError` | `JavaError` | `RustError` | `GoError` | `CError` |
| Page | [JavaScript](javascript.md) | [Python](python.md) | [Java and Kotlin](java.md) | [Rust](rust.md) | [Go](go.md) | [C](c.md) |

The runtime a built program needs is the one its `needs` line in the project file names. "Sealed" means compiled to WebAssembly and built into the program, with memory of its own. A Rust, Go or C library that cannot be sealed runs in a helper instead, and `lidra check` says so. [Where a library runs](where-libraries-run.md) explains the three places and what each costs, and [Functions given to Go, Rust and C libraries](glue.md) explains the glue.

## Where to go next

- [Typings files](typings.md): every line the file can hold, how the tool writes it, and how to settle a line that is a guess.
- [Access, crashes and unsafe](access-and-safety.md): what a library may reach, what happens when it crashes, and the errors.
- [How types cross over](types.md): what each Lidra type becomes in each language.
- [Classes and callbacks](classes-and-callbacks.md): objects that stay in the library, and functions that a library calls back.
- The page of your language: [JavaScript](javascript.md), [Python](python.md), [Java and Kotlin](java.md), [Rust](rust.md), [Go](go.md), [C](c.md).

## See also

- [Typings files](typings.md), the next page
- [The project file](../packages/project-file.md)
- [Files, modules and imports](../guide/files-and-modules.md)
- [Mocks](../testing/mocks.md#a-library-in-another-language)
- [Calling Lidra from other languages](export.md), for the opposite direction
- [What a package can do](../packages/security.md)
