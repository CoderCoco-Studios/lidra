# Other languages’ libraries

**JavaScript, Python, Java, Rust, Go and C libraries all work today.** Every language uses the same three steps and the same files.

- [Use a library in three steps](#use-a-library-in-three-steps)
- [The two files](#the-two-files)
- [Commands](#commands)
- [What a library may reach](#what-a-library-may-reach)
- [When a library crashes](#when-a-library-crashes)
- [What each type becomes](#what-each-type-becomes)
- [Classes in a library](#classes-in-a-library)
- [Functions a library calls back](#functions-a-library-calls-back)
- [A JavaScript file of your own](#a-javascript-file-of-your-own)
- [Libraries with no types](#libraries-with-no-types)
- [C libraries](#c-libraries)
- [Rust libraries](#rust-libraries)
- [Go libraries](#go-libraries)
- [Python libraries](#python-libraries)
- [Java libraries](#java-libraries)
- [Giving a Go or Rust library a function](#giving-a-go-or-rust-library-a-function)
- [More from each language](#more-from-each-language)
  - [Give a C library a function](#give-a-c-library-a-function)
  - [Go’s generic functions](#gos-generic-functions)
  - [Kotlin’s default inputs](#kotlins-default-inputs)
  - [Big lists for Python, without copying](#big-lists-for-python-without-copying)
- [Where a library runs](#where-a-library-runs)
- [When Lidra can’t call a function](#when-lidra-cant-call-a-function)
- [Smaller parts](#smaller-parts)
- [Other languages calling Lidra](#other-languages-calling-lidra)
  - [An example](#an-example)
  - [What each language gets](#what-each-language-gets)
  - [Libraries that come along](#libraries-that-come-along)
  - [Errors and bugs](#errors-and-bugs)
  - [Access and functions](#access-and-functions)
  - [What can’t be exported](#what-cant-be-exported)
  - [How fast a call is](#how-fast-a-call-is)
- [Sharing Lidra packages](#sharing-lidra-packages)
  - [Where packages are pulled from](#where-packages-are-pulled-from)
  - [What a package can do to your program](#what-a-package-can-do-to-your-program)
  - [Version numbers are checked](#version-numbers-are-checked)

## Use a library in three steps

1. **Add it:** `lidra add js slugify`
2. **Import and call it.** Every call can fail, so it needs `try` or `match`.
3. **Check:** `lidra check` reads the library’s own types and writes them down in Lidra.

```
import slugify from js "slugify" for Blog

fn address(title: Text) -> Text fails JSError {
  try slugify(title, lower: true, strict: true)
}
test address("Hello, World!") == "hello-world"
```

`lidra guide js slugify` shows what a library offers before you use it.

## The two files

**`packages.lid`** lists every package, from every language, in one place.

```
packages for Address
  needs node 22.24
  js "slugify" 1.6.9
```

| Line | Means |
| --- | --- |
| `needs node 22.24` | The lowest version it needs. Older gives a warning. Missing stops the program |
| `needs node 22.24 exactly` | Only that version will do |
| `js "slugify" 1.6.9` | An exact version. `packages.lock` holds the rest |
| `scripts "why"` | Lets a package run its install script. Off unless you give a reason |
| `features "perf", "std"` | Optional parts of the Rust or Python package above it |

**`typings/slugify.js.types.lid`** says what the library takes and gives.

```
typings for js "slugify"

fn slugify(string: Text, options { lower: Bool, strict: Bool }) -> Text
```

It holds only what your program uses. A line you correct yourself says `own` and why.

## Commands

| Command | Does |
| --- | --- |
| `lidra add js slugify` | Adds the newest version, or the one you name |
| `lidra add rust regex features perf std` | Adds a Rust package with some of its optional parts |
| `lidra remove js slugify` | Takes it out |
| `lidra update` | Lists newer versions and changes nothing |
| `lidra update js slugify` | Takes the newest, and runs the tests |

## What a library may reach

A JavaScript or Python library reaches nothing outside itself unless its import says so. Nothing can hold a Java library back, and `lidra check` says so.

```
import Database from js "better-sqlite3" for Notes
  access everything "SQLite is native code."
```

`lidra intent` lists what all of them can reach together. This guards against accidents. It is no wall against a harmful package.

Node 22 can’t block the internet, so there a library could still reach it. Newer versions can.

## When a library crashes

JavaScript, Python and Java libraries each run in a helper beside your program. A crash there becomes a `JSError`, a `PythonError` or a `JavaError`, and your program goes on.

- The next call gets a fresh start.
- Lidra never repeats the call that crashed, because it may already have sent something.
- Each one starts in the background when `main` begins, and only if the program can reach a call to it.

## What each type becomes

A value arrives exactly, or the call fails.

| Lidra | JavaScript | Python | Rust | Go | C | Java |
| --- | --- | --- | --- | --- | --- | --- |
| `Int` | `number` or `bigint` | `int` | `i64` | `int64` | `int64_t` | `long` |
| `Decimal` | text | `Decimal` | text | text | text | `BigDecimal` |
| `Float` | `number` | `float` | `f64` | `float64` | `double` | `double` |
| `Text` | `string` | `str` | `&str` | `string` | UTF-8 and a length | `String` |
| `Bytes` | `Uint8Array` | `bytes` | `&[u8]` | `[]byte` | pointer and length | `byte[]` |
| `None` | `null` or `undefined` | `None` | `None` | `nil` | null pointer | `null` |

## Classes in a library

Lidra has no classes of its own, but it can use a library’s. You import the class by its name, make one by calling it, and call its functions with a dot:

```
import SemVer from js "semver" for Cart
  access none
  test real "It only reads text."

fn next(text: Text) -> Text fails JSError {
  const version = try SemVer(version: text)
  const after = try version.inc(release: "minor")
  try after.format()
}
test next("1.2.3") == "1.3.0"
```

| In the library | In Lidra |
| --- | --- |
| `new SemVer("1.2.3")` | `SemVer(version: "1.2.3")` |
| `version.inc("minor")` | `version.inc(release: "minor")` |
| `version.major`, a value it holds | `version.major()` |
| `Jsoup.parse(page)`, on the class itself | `Jsoup.parse(html: page)` |

- **The object stays in the library.** Your program holds on to it and calls it.
- **Python and Java work the same way.** Rust and Go have types in place of classes. There, one of the library’s functions makes the value, such as Version.parse(...).
- **You can’t extend a library’s class in Lidra.** Write a small file in that language beside your program, and import it.

## Functions a library calls back

```
try drop_while(array: prices, predicate: fn(price) { price < 10 })
```

You can give a library a Lidra function, as lodash gets one here. If your function fails, a JavaScript, Python or Java library sees an error. Go and Rust have a section of their own further down. So do C libraries, under “More from each language”.

## A JavaScript file of your own

Some things are easier to write in JavaScript, such as a class that extends a library’s. Put them in a file beside your program. This is `steps.js`:

```
import semver from 'semver'

class Release extends semver.SemVer {
  /** @returns {string} */
  label() { return `Release ${this.version}` }
}

/**
 * @param {string} text
 * @returns {Release}
 */
export function release(text) { return new Release(text) }
```

The import starts with `./`, because a package can have a name such as `decimal.js`:

```
import release from js "./steps.js" for Cart
  access none

fn name_of(text: Text) -> Text fails JSError {
  const made = try release(text)
  try made.label()
}
test name_of("1.2.3") == "Release 1.2.3"
```

- **It can use** the packages in `packages.lid`, and other files in your program’s folder.
- **Its types** come from the `/** ... */` lines, or from a file `steps.d.ts` beside it. Lidra guesses the rest.
- **It goes where packages go**, so into a web page or a `.wasm` file too.

A file in Rust, Go, C, Python or Java can stand beside your program too. Its import has no `./`.

## Libraries with no types

Lidra reads a JavaScript or Python library’s code and makes the typings itself.

| Mark in the typings file | Means |
| --- | --- |
| None | From the library’s own types |
| `guess` | Lidra worked it out. In a trial, about one guess in eight was wrong |
| `Any` | Nobody knows yet. It must be read with `Any.read` before use |
| `ai` | An AI settled it, and says where it found the answer |

`lidra typings` lists what is unsure. A plain Markdown file then tells any AI model how to settle it.

## C libraries

Lidra reads the library’s header. A header doesn’t say everything, so Lidra asks once about what it leaves open, such as which results mean an error. Your answer goes in the typings file.

```
typings for c "dice.h"

fn rolls_needed(sides: Int32, dice: Int32) -> Int32 fails if -1
```

Then you call it like any other function:

```
import rolls_needed from c "dice.h" for Game

fn ways(sides: Int32) -> Int32 fails CError {
  try rolls_needed(sides, dice: 2)
}
test ways(6) == 12
```

- `c "dice.h"` is a file beside your program. For one installed on the machine, first run `lidra add c sqlite3 from system`.
- For one in a folder or at an `https` address, give its version and where it is: `lidra add c dice 1.0 from "mylib"`.

Lidra frees what a C library hands you, so nothing is left behind.

## Rust libraries

Any crate from crates.io works as published. Add it with `lidra add rust semver`, then import and call it:

```
import Version from rust "semver" for Releases

fn major_of(version: Text) -> UInt64 fails RustError {
  const read = try Version.parse(version)
  try read.major()
}
test major_of("2.7.1") == 2
```

Lidra writes these typings for it:

```
typings for rust "semver"

type Version

fn Version..parse(text: Text) -> Version
fn Version.major() -> UInt64
```

Two dots mean that the function belongs to the type itself, not to one value. You still call it with one dot: `Version.parse(version)`.

| In Rust | In Lidra |
| --- | --- |
| Two values together, `(A, B)` | A small record with `first` and `second` |
| A constant, `MOST` | A function that takes nothing: `most()` |
| Something a crate adds to every text | A function that takes the text first: `graphemes(value: text, is_extended: true)` |
| A type whose name Lidra already uses, such as `Key` | The crate’s name goes in front: `ThingKey` |

- **Where it runs:** sealed inside your program. With `access Network`, threads, or C code that can’t be sealed, it runs in a helper. Nothing holds it to its `access` lines there, and `lidra check` says so.
- **To build:** you need Rust 1.93 or newer. If something is missing, `lidra check` says how to install it. Running your program needs nothing extra.
- **With `unsafe`:** it runs directly in your program, not sealed. A Rust panic is still caught, but a memory fault ends your program.
- **`async` functions** look like any other, and the call waits. With `together`, several wait at the same time.

When Lidra can’t call a function, write a few lines of Rust in a file beside your program. This is `words.rs`:

```rust
pub fn initials(text: &str) -> Vec<String> {
    text.split_whitespace()
        .filter_map(|word| word.chars().next())
        .map(|letter| letter.to_uppercase().collect())
        .collect()
}
```

You import it like any library:

```
import initials from rust "words.rs" for Outline

fn short(name: Text) -> Text fails RustError {
  const letters = try initials(name)
  letters.join("")
}
test short("ada lovelace") == "AL"
```

## Go libraries

Any Go module works as published. Add it by its path, `lidra add go github.com/Masterminds/semver/v3`, then import and call it:

```
import new_version from go "github.com/Masterminds/semver/v3" for Releases

fn is_newer(left: Text, right: Text) -> Bool fails GoError {
  const old = try new_version(right)
  const new = try new_version(left)
  try new.greater_than(old)
}
test is_newer(left: "2.10.0", right: "2.9.0")
```

Go’s own packages, such as `net/url`, need no `lidra add`. All Go packages share their values, so a picture that one reads can go to another:

```
import decode from go "image/png" for Pictures
import encode, Options from go "image/jpeg" for Pictures

fn to_jpeg(png: Bytes) -> Bytes fails GoError {
  const picture = try decode(png)
  try encode(m: picture, o: Options(quality: 80))
}
```

| In Go | In Lidra |
| --- | --- |
| A value and an `error` | The value. An error fails the call with `GoError` |
| A value and `ok` | An `Option`, with `None` when it isn’t there |
| `io.Reader`, `io.Writer` | You give `Bytes`, and get `Bytes` back |
| `String()` of a type | `to_text()` |
| A public field, `Timeout` | Read it with `timeout()`, and change it with `set_timeout` |
| A type used where Go asks for an interface | `picture.as_image()` |
| Options that are functions | Left out, so Go uses its own defaults |

**When a value is missing:** Go doesn’t say when a result can be `nil`. If `nil` comes back where your code expects a value, the call fails and names the function. The message suggests `Option`, which you then write in the typings file:

```
fn new_version(v: Text) -> Option<Version>
  own "It can give nil."
```

- **Where it runs:** all Go libraries are sealed inside your program together. If one has `access Network` or `access Programs`, all of them move to one helper, and nothing holds them to their `access` lines there.
- **To build:** you need Go. The first build takes about 15 seconds and adds about 6 MB, because Go’s own runtime comes along. The first `lidra build` takes about a minute more, and the library then runs about 3 times as fast. Running your program needs nothing extra.
- **With `unsafe`:** it runs directly in your program, not sealed. A Go panic during a call is still caught, but one in a goroutine ends your program.
- **Not built yet:** channels, and generic types such as a set. Generic functions work, as “More from each language” shows. A small `.go` file beside your program can do the rest, just like a `.rs` file for Rust.

## Python libraries

Any package from PyPI works as published. Add it with `lidra add python Pillow`, then import and call it:

```
import open from python "Pillow" module "PIL.Image" for Photos
  access Files

fn shrink(path: Text) fails PythonError {
  const photo = try open(fp: path)
  try photo.thumbnail(size: [320, 240])
  try photo.save(fp: "small.png")
}
```

`module` is needed only when several parts of a package have the same name. `lidra check` then lists them. Python’s own packages, such as `json`, need no `lidra add`.

| In Python | In Lidra |
| --- | --- |
| `len(x)`, `str(x)` | `x.count()`, `x.to_text()` |
| `x[i]`, `x[i] = v` | `x.item(...)`, `x.set_item(...)` |
| `for it in x` | `x.items()` |
| `x(...)` | `x.call(...)` |
| An input with a default, `sep="-"` | Leave it out, or give it by name |
| `*args`, `**kwargs` | A `List` in the last place, and a `Map` |
| An `Enum` | A type with cases |
| A dataclass | A record |
| Big number tables, such as numpy’s | They stay in Python. You copy one out only when you ask for a `List` |

**Times without a zone:** Python doesn’t say when a `datetime` has no time zone, so the call fails. Write `LocalTime` in the typings file to settle it:

```
fn naive() -> LocalTime
  own "It has no zone."
```

- **Where it runs:** all Python libraries share one Python, in a helper beside your program. `unsafe` is refused.
- **What it may reach:** without `access Files`, Python refuses to open a file, and the error names the line to add. This guards against accidents. Native code inside a package can still get around it.
- **To run:** you need Python 3.10 or newer, also on the machine where the built program runs. Its packages go in a folder beside it that ends in `.python`, so copy both.
- **Packages with only source code** need `scripts` and a reason, because building them runs their code.

A `.py` file beside your program works too, just like a `.rs` file for Rust.

## Java libraries

Any library from Maven Central works as published. Add it with `lidra add java org.jsoup:jsoup`, then import its classes and call them:

```
import Jsoup from java "org.jsoup:jsoup" for Reader

fn title(page: Text) -> Text fails JavaError {
  const document = try Jsoup.parse(html: page)
  try document.title()
}
test title("<title>Tea</title>") == "Tea"
```

Lidra writes these typings for it. As with Rust, two dots mean that the function belongs to the class itself, and you still call it with one:

```
typings for java "org.jsoup:jsoup"

type Jsoup
type Document

fn Jsoup..parse(html: Text) -> Document
fn Document.title() -> Text
```

Java’s own packages, such as `java.time`, need no `lidra add`, only the line `needs java 17` in `packages.lid`.

| In Java | In Lidra |
| --- | --- |
| `new Words("tea")` | `Words("tea")` |
| `x.toString()` | `x.to_text()` |
| A constant, `MOST` | A function that takes nothing: `Words.most()` |
| What a `for` goes through | `x.items()` |
| A `record` | A record |
| An `enum` | A type with cases |
| `Optional`, or a result marked `@Nullable` | An `Option` |
| An interface with one function | A Lidra function |
| A class whose name Lidra already uses, such as `Element` | `Java` goes in front: `JavaElement` |

**When a value is missing:** Java often doesn’t say when a result can be `null`. As with Go, the call then fails and names the function, and you write `Option` in the typings file.

- **Where it runs:** all Java libraries share one Java, in a helper beside your program. `unsafe` is refused.
- **What it may reach:** anything. Java took away the ability to hold a library back, so its `access` lines only tell the reader.
- **To build:** you need Java’s developer kit and Maven.
- **To run:** you need Java 17 or newer, or the version that `packages.lid` names. The packages go in a folder beside the program that ends in `.java`, so copy both.
- **Closing:** what must be closed, such as a database, is closed when your program is done with it. What came from it is closed first.
- **Database drivers:** one that Java finds by itself, such as `sqlite-jdbc`, needs a line in `packages.lid` but no import.
- **Kotlin libraries** work too. Some keep their Java classes in a package that ends in `-jvm`, and `lidra add` then names it.
- **Not built yet:** Kotlin’s functions that suspend, and writing a class that a library extends.

A `.java` file beside your program works too, just like a `.rs` file for Rust.

## Giving a Go or Rust library a function

You write only Lidra, just as you do for JavaScript:

```
import must_compile from go "regexp" for Letters

fn shout(line: Text) -> Text fails GoError {
  const names = try must_compile("@[a-z]+")
  try names.replace_all_string_func(
    src: line,
    repl: fn(name) { name.uppercase() },
  )
}
test shout("hi @ann and @bo") == "hi @ANN and @BO"
```

Here Go finds each name in the line and asks your function what to put in its place. The few lines of Go between the two are called glue. Lidra writes them for you, and `lidra check` says when it does.

In Rust, some functions take text or a function. Lidra gives the second form a name that ends in `_with`:

```
import Regex from rust "regex" for Dates

fn years(line: Text) -> Text fails RustError {
  const dates = try Regex("(?P<year>[0-9]\{4\})-[0-9]\{2\}")
  try dates.replace_all_with(
    haystack: line,
    rep: fn(found) {
      match try found.name("year") {
        Some(year) => try year.as_str()
        None => ""
      }
    },
  )
}
test years("from 2027-01 to 2028-02") == "from 2027 to 2028"
```

| Question | Answer |
| --- | --- |
| When does Lidra write glue? | Only for the functions your program really uses this way. Without any, nothing is added |
| What does it cost? | The library is built again once: up to about 15 seconds for Go, and some seconds for Rust |
| What if my function fails? | The library stops, and you get your own Lidra error, never a made-up answer |
| Can my function use the same library? | Yes, as `found.name` does above. A value that a Rust library is changing at that moment fails with `InUse` |
| Can I keep what my function was given? | No. In Rust it ends when your function returns, and using it later fails with `Ended` |
| How do I give an order in Rust? | With an `Int`: below 0, 0 or above 0. So `right - left` sorts from high to low |

**One catch:** when your function fails inside a sealed Rust library, that library starts afresh. What you held from it is gone, and the error says so.

**Sorting:** in a helper, each comparison takes about 30 µs, so a long list is slow and `lidra check` warns you. Lidra’s own `sorted_by` needs no library.

**These still need a small file:**

- Go’s channels and generic types
- Filling a whole Go interface or Rust trait
- A Rust function that asks for `fn(A) -> B` itself, or for a function that takes another function

## More from each language

Four smaller things that are special to one language. For all of them, you write only Lidra.

### Give a C library a function

Here, SQLite asks your function whether to keep trying when the database is busy:

```
try sqlite3_busy_handler(db, handler: fn(tries) { if tries < 5 { 1 } else { 0 } })
```

A C header leaves two things open, so `lidra check` asks once and shows a line to start from. Your answer goes in the typings file:

```
fn sqlite3_busy_handler(
  db: Sqlite3,
  handler: fn(data = None, tries: Int32) -> Int32 fails if 0 kept by db,
  data = None,
) fails unless 0
```

| Words | What they mean |
| --- | --- |
| `kept by db` | SQLite may call your function until `db` is closed. Without these words, it may only do so while the call runs |
| `fails if 0` | If your function fails, SQLite gets 0 and stops by itself. You get your own Lidra error |

**The catch:** without `fails if`, a function that fails stops the library, and what you held from it is gone. An `unsafe` library can’t be stopped, so there a function that can fail needs `fails if`.

Your function can give back a number, `Bool`, a choice from a C `enum`, or nothing. It can’t give back text, because C doesn’t say who frees it.

### Go’s generic functions

These work for any type, like the ones in Go’s own `slices` and `maps`, or in the popular `lo`:

```
import uniq_by from go "github.com/samber/lo" for Guests

const each_once = try uniq_by(collection: guests, iteratee: fn(guest) { guest.email })
```

This keeps one guest for each email. Your own records go through Go and come back unchanged.

A Go function that changes a list gives you the changed list. So `ints` from Go’s `sort` gives back the sorted one.

In Go’s own `slices`, `maps` and `cmp`, 50 of the 53 functions work. In `lo`, 203 of 318 do.

**The catch:** each new set of types means building the Go part again, once. That takes up to about 15 seconds. And Go can only do sums with numbers it knows, so a function that adds takes `Float` or `Int`, not `Decimal`.

### Kotlin’s default inputs

```
import UsageError from java "com.github.ajalt.clikt:clikt-core-jvm" for Tool

UsageError(message: "no such file", status_code: 2)
```

In Kotlin this also has a `paramName`, with a default. You leave it out, and Kotlin fills it in.

**The catch:** Lidra can’t read every library’s defaults. In six libraries it could for 411 of 433 functions. For the others you give every input.

### Big lists for Python, without copying

A list of numbers of 64 KB or more is shared with Python instead of being sent as text. That is 8,000 numbers or so. You write nothing for it.

| How a list reaches Python | Way | Time, on one Linux machine |
| --- | --- | --- |
| As text | Your list is written as text, then read again by Python | 2 million numbers: 6.5 seconds |
| A big list of numbers | Your list and Python look at the same numbers in memory | 10 million numbers: 0.02 seconds, with numpy adding them up |

- **numpy looks straight at your list.** If it changes its array, your list stays as it is.
- **A result is copied once** on its way back. 10 million numbers there and back took about 0.1 seconds.
- **This works on Linux.** On Windows and macOS such a list still goes as text.
- **Lists of `Decimal`** and lists of lists go as text too.

**Still left for later:** Go’s channels and generic types such as `Set[T]`, Kotlin’s functions that suspend, and filling a whole Go interface or Rust trait.

## Where a library runs

Lidra picks the first place that fits. A crash is safe in both of these:

| Place | For | One call costs |
| --- | --- | --- |
| Sealed inside your program | Rust, Go, and C whose source Lidra has | C about 0.1 µs, Rust under 1 µs, Go about 5 µs |
| In a helper beside it | JavaScript, Python, Java, and Rust, Go or C that can’t be sealed | About 50 to 80 µs |

Sealed means compiled to WebAssembly and built into your program, so nothing extra ships with it. Sealing needs a few free tools. Without them the library runs in a helper, and `lidra check` says where each one runs and what to install.

**Sealed inside your program:** C, Rust, Go.

**In a helper beside it:**

- **Node:** runs all JavaScript libraries
- **Python:** runs all Python libraries
- **Java:** runs all Java libraries
- **Rust or Go:** when they need the internet, for example

|  | Rust | Go | Python | Java |
| --- | --- | --- | --- | --- |
| Needed to run your program | Nothing | Nothing | Python 3.10 or newer | Java 17 or newer |
| Needed to build it | Rust | Go | Python | Java’s developer kit and Maven |
| One call costs | Under 1 µs | About 5 µs | About 76 µs | About 50 µs |
| Its error | `RustError` | `GoError` | `PythonError` | `JavaError` |
| Held to its `access` lines | Yes, when sealed | Yes, when sealed | Yes, against accidents | **No** |

`lidra check` says so wherever nothing enforces the `access` lines.

If you need more speed from a C library, say so and give a reason. A crash then ends your program. In one test, a million database rows took 1.0 seconds this way and 1.6 sealed.

```
import rolls_needed from c "dice.h" for Game
  unsafe "Runs for every frame."
```

- Each language has its own wrapped error, such as `CError` or `RustError`.
- C libraries work on Linux and Windows. One taken `from system` doesn’t work on Windows, which has no shared place for those.

Times come from trials on one Linux machine. A µs is a millionth of a second.

## When Lidra can’t call a function

In a trial with 8 to 10 libraries for each language, this many functions use only types that Lidra has a match for:

| Rust | Go | Python | Java |
| --- | --- | --- | --- |
| 734 of 1,084 | 399 of 478 | 221 of 444 | 17,550 of 23,086 |

- **Python:** most of the others take several kinds of value. The value you give often settles which one.
- **For the rest:** a few lines in that language, in a file beside your program, give the function a simple form. You import that file like any library:

```
import headings from rust "headings.rs" for Outline
```

## Smaller parts

| Part | What it does |
| --- | --- |
| Several forms of one function | The values you give pick the form. To use a second one, give it a name of its own in the typings, such as `fn size_of_list "size"(it: List<Int>) -> Int`. `lidra check` shows the line to add |
| Streams | What a library reads from or writes to becomes `Bytes`, all in memory at once |
| `features "png"` | Asks for an optional part of a Rust or Python package, in `packages.lid` |
| `together` | Lets a library in a helper, or an `unsafe` one, run several calls at once. Otherwise they take turns |

**Left for later:** Kotlin’s functions that suspend, and sharing big lists with JavaScript and Java.

## Other languages calling Lidra

`lidra export` turns a Lidra library into a package for another language. It works on Linux.

People who use the package need neither Lidra nor Clang.

### An example

A Lidra library. Everything after `export` goes in the package:

```
goal Prices "Work out what an order costs."
  rule never_negative "A total is never below zero."

module Prices for Prices

export type Line {
  name: Text
  price: Decimal
  count: Int
}

export type Order {
  lines: List<Line>
  code: Option<Text>
}

export error NoSuchCode(code: Text) "No offer has this code."

export fn total(order: Order) -> Decimal fails NoSuchCode
  keeps never_negative
{
  var full = 0.0
  for line in order.lines { full += line.price * Decimal(line.count) }
  match order.code {
    None => full
    Some("TEN") => full * 0.9
    Some(code) => fail NoSuchCode(code)
  }
}
```

`lidra export prices.lid js` makes an npm package from it. JavaScript then calls it like any other:

```js
import { total, NoSuchCode } from "prices";

try {
  total({ lines: [{ name: "Tea", price: "2.50", count: 3 }], code: "TEN" }); // "6.75"
} catch (error) {
  if (error instanceof NoSuchCode) console.log(error.code, error.message);
}
```

After writing a package, Lidra sends awkward values through it and back, to see that nothing gets lost on the way.

### What each language gets

| Language | Package | Inside |
| --- | --- | --- |
| JavaScript | An npm package with TypeScript types | One WebAssembly file, for Node and browsers |
| C | A header and a library | Machine code |
| Python | A wheel with type hints | Machine code |
| Java | A jar | Machine code |
| Rust | A crate | Machine code |
| Go | A module. Using it needs a C compiler | Machine code |

**When JavaScript gets machine code instead.** If a function is given access, such as `Files`, or a library in it needs a helper such as Node, the package is an add-on for Node only. Its `README.md` says so, and names the function that decides.

**The reasons go along.** The goal, rules and errors are in the package’s documentation, so an agent working in the other language sees them.

**You choose the name and version** in `packages.lid`. Then `lidra check` also tells you what each language gets:

```
packages for Shop
  version 1.2.0
  exports js "shop-names"
```

```
exports js: yes, for Node only, because slug uses slugify, which runs in Node (shop.lid:13).
```

### Libraries that come along

Your library may use libraries from other languages itself. They go into the package, so people install one thing:

| Your library uses | What the caller’s machine needs |
| --- | --- |
| C, Rust or Go | Nothing |
| JavaScript, Python or Java | Node, Python or Java. If it is missing, the call fails and says what to install |
| The system’s own copy of a C library | This can’t be exported, and `lidra export` says which import it is |

### Errors and bugs

A bug in your library never ends the caller’s program.

| Language | A listed error | A bug |
| --- | --- | --- |
| JavaScript, Python | Thrown, with a class for each error | Thrown, as `LidraBug` |
| Java | A checked exception | Thrown, as `LidraBug` |
| Rust | `Result` | A panic, which the caller can catch |
| Go | An `error` | A panic, which the caller can catch |
| C | What the call returns | The same, marked as a bug |

### Access and functions

**The caller hands over access**, as in Lidra. In JavaScript, such a call gives a promise. So does one that needs a helper:

```js
await save({ order, files: Files.inside("orders") });
```

**The caller can give Lidra a function**, for an input such as `pick: fn(Line) -> Bool`. Lidra can use it until the call ends. If that function throws, the caller gets the very same error back.

### What can’t be exported

- A function with an open type, such as `fn largest<T>`. Write one for each type you want
- `Queue` and `Locked`
- An input lent with `shared`. Give back the new value
- Screens, and whole apps

`lidra export` names the function and what is in the way.

### How fast a call is

| From | A call with a small order |
| --- | --- |
| C | About 1 µs |
| Rust, Go, Java | About 1 µs |
| JavaScript | About 5 µs, or 70 µs where it gives a promise |
| Python | About 8 µs |

A µs is a millionth of a second. These were measured on one Linux machine.

**Limits:**

- `lidra export` doesn’t work on Windows yet, and says so. On macOS nobody has tried it.
- A package with machine code works only on the system it was made on. A JavaScript package with WebAssembly works everywhere.
- On Linux, a package with machine code needs a system at least as new as the one it was made on.

## Sharing Lidra packages

You put your code in a GitHub repository, and others add it by name. There is no Lidra website, account or upload.

**Ann shares.** She puts these lines in her `packages.lid`:

```
packages for Colors
  publishes "ann/colors" 1.2.0
    license "MIT"
  needs lidra 0.1
```

| Command | What it does |
| --- | --- |
| `lidra publish` | Runs all her tests on the committed files, and lists every file that would go out. Nothing is sent |
| `lidra publish --now` | Sends it. This can’t be undone, so an AI agent has to ask her first |
| `lidra publish --withdraw 1.3.0 "why"` | Marks a bad version. Programs that use it still work, and her next version tells people |

**Ben uses it** like his own code, with no typings and no wrapped errors. After `lidra add lidra ann/colors`, he writes:

```
import shade, Shade from lidra "ann/colors" for Paint
```

| Ben can also run | What it does |
| --- | --- |
| `lidra find color` | Lists packages on GitHub that fit the word |
| `lidra guide lidra ann/colors` | Shows what the package offers, with its goals and rules |
| `lidra update` | Lists newer versions and what they change |

**What Ann shares:** what the module named in the first line exports. A line such as `module Palettes` adds another. A package can hold views, but not an app.

### Where packages are pulled from

|  | Where packages are kept |
| --- | --- |
| npm, for JavaScript | npm’s own store |
| Maven, for Java | A store called Maven Central |
| Lidra | GitHub, in the author’s own repository |

- **You write only a name.** `ann/colors` means the repository `colors` of the GitHub account `ann`. Your code never says where a package is stored.
- **A store can come later.** So can an index to search in. Nobody would have to change their code or commands.
- **A copy can’t be swapped.** `packages.lock` keeps a fingerprint of what is in the package, so a copy from anywhere else must be the same one.

### What a package can do to your program

|  | A usual npm package | A Lidra package |
| --- | --- | --- |
| While it’s fetched | May run a script | Runs nothing |
| Your files and the internet | Reaches whatever your program can | Reaches only what you hand it |
| A JavaScript library hidden inside | You may never notice | `lidra check` stops until your import allows it |

It can still give wrong answers, or misuse what you hand it.

If the package brings slugify from JavaScript, the check names it and shows the line to add:

```
paint.lid:5:1: ann/colors brings slugify, which runs in Node, so this import has to allow it
  import shade, Shade from lidra "ann/colors" for Paint
  ^
  try: access none
```

If your tests could reach the internet through a package, its import also needs a line such as `test real "It only reads the weather."`.

### Version numbers are checked

Lidra compares a new version with the last one, and refuses a number that is too low:

| What changed | After 1.2.0 comes |
| --- | --- |
| Something others use is gone or different, or a rule changed | 2.0.0 |
| Something was added | 1.3.0 |
| Only the code inside | 1.2.1 |

Before you update, you see what changed, with the rules first:

```
lidra ann/colors 1.2.0, newest 2.0.0
  rule readable: "Text is readable on every shade." is now "Text is readable on light shades."
  try: lidra update lidra ann/colors
```

**Limits:**

- If Ann deletes her repository, new machines can’t fetch the package any more. A store that keeps copies would solve that.
- Others may keep copies of what she published, so she can’t take it back.
- A package can’t bring Python or Java files of its own yet. Libraries from their stores are fine.
- Two packages may need different first numbers of the same npm or Rust package, such as 1.6 and 2.0. Then the check stops. Only Lidra packages can be there twice.
