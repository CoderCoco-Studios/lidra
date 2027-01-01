---
prefix: IMP
---
# Imports from other languages

Status: approved by the owner.

## Context and Design Philosophy

A library is used as published. An agent should be able to call it as easily as a Lidra
function, and find what it takes and gives in one short Lidra file. A library's own types say
most of that, so the tool reads them and writes it down. What they do not say is worked out where
it can be, and marked as unsure ([typings](../typings/typings-design.md)).

This design covers what every language shares. [js](../js/js-design.md),
[clang](../clang/clang-design.md), [rust](../rust/rust-design.md), [go](../go/go-design.md),
[python](../python/python-design.md) and [java](../java/java-design.md) cover one each, [packages](../packages/packages-design.md) how a
library gets here, and [libraries](../libraries/libraries-design.md) where it runs and what happens
when it crashes.

## Three steps

1. **Look.** `lidra guide js slugify` prints what the library offers, in Lidra's words.
2. **Write** the import and the call.

   ```
   import slugify from js "slugify"

   fn address(title: Text) -> Text fails JSError {
     try slugify(title, lower: true, strict: true)
   }
   ```

3. **Check.** `lidra check` writes the library's typings file from its own types:

   ```
   typings for js "slugify"

   fn slugify(string: Text, options { lower: Bool, strict: Bool }) -> Text
   ```

## The typings file

Each library has one, `typings/slugify.js.types.lid` beside the program, which every file that
imports the library shares. The name says the library, its language and that these are types, and the tool accepts no other. It belongs in Git. A line for a function is its **shape**.

- **It holds only what the program uses**, so it stays short. When a call names another input or
  function, `lidra check` adds it.
- **Anybody can write in it.** Where a library has no types, Lidra works out what it can, marks those lines
  `guess`, and writes `Any` for the rest. A person or an agent settles them later ([typings](../typings/typings-design.md)).

- **A library's types can be wrong.** A line that contradicts them says `own` and why. The check then leaves it alone:

  ```
  fn parse(text: Text) -> List<Row>
    own "Its types say one Row, but it gives back a list."
  ```

- **It is held to.** When the library's version changes, `lidra check` compares every other line with the
  new types and reports what no longer fits. It never rewrites a line that is there. Each value that comes back is checked against the shape while the program runs.

A message about a call shows the function's shape, so the agent seldom has to open the file.

- **A type may be the call's to say.** `fn chunk<T>(array: List<T>, size: Int) -> List<List<T>>` gives lists of
  numbers for numbers and lists of texts for texts. An input that takes anything is `Any`.

A record that a shape names, like `Row`, is a type of the typings file, or one imported there
from a file of the program.

## What goes where

The typings file says what the library is. The import says what this program relies on, and how far the library is trusted. It serves the goal of the file it stands in:

```
typings for js "better-sqlite3"

import Note from Notes

type Database freed by close
type Statement

fn Database(filename: Text) -> Database
fn Database.prepare(source: Text) -> Statement
fn Statement.all() -> List<Note>
```

```
import Database from js "better-sqlite3"
  access everything "SQLite is native code."
  error SQLITE_BUSY as Busy
  rule newest_first "Notes come back with the newest first."
```

| Line | In | Says |
|---|---|---|
| `fn` | Typings | The shape of a function, or of a function of a type it holds |
| `type Name` | Typings | Something that stays in the library. Lidra holds it, passes it on, and calls its functions as `db.prepare(...)` |
| `freed by` | Typings | What to call when the last holder lets go |
| `own` | Typings | Why this line differs from the library's types |
| `guess`, `ai` | Typings | Lidra worked the line out, or an AI did |
| `access` | Import | What it may reach |
| `unsafe` | Import | It runs directly inside the program ([libraries](../libraries/libraries-design.md)) |
| `error ... as` | Import | One of its errors as one of the program's ([errors](../errors/errors-design.md)) |
| `rule` | Import | What this program relies on, proved by tests of the program |

What came from a held value is freed before it: a database's queries go first, then the database.

A library runs in one place, so two files that import it must say the same about `access` and
`unsafe`. Importing a held type brings the functions declared for it.

## Names

A name is written Lidra's way, and the tool finds the library's: `read_file` is `readFile`.
Fields of a record cross the same way. A type keeps its capital letter. Where that finds nothing, the shape gives the
library's name after it: `fn load_all "loadALL"(...)`.

## Values that cross

Numbers, text, lists, maps and records are copied, as in
[types](../types/types-design.md). A record becomes a plain object or a C struct with the same
fields. `None` is left out. Reading back follows [JSON](../json/json-design.md)'s rules: an
extra field is ignored, and a missing or wrong one makes the call fail and says where:
`all[3].title: a number, not Text`.

What has functions of its own, such as an open database, is held and never copied. It is no
data: an app's `state` cannot keep it, and it cannot be compared or saved.

## Several forms of one function

Java, Python and TypeScript let one name have several forms. A call uses the first whose input names and types fit what it
gives. A program that needs two of them gives the second a name of its own in the typings:

```
fn Jsoup.parse(html: Text) -> Document
fn Jsoup.parse_with_base "parse"(html: Text, base_uri: Text) -> Document
```

## Streams

An input that a library reads from, such as Go's `io.Reader`, Rust's `Read`, Java's `InputStream` or an open file in Python, is
`Bytes`. One that it writes to is `out`, as in C, and becomes the result: goldmark's `Convert(source, w)`
is `fn convert(source: Bytes, out w: Bytes)`. Everything is in memory at once.

## A file beside the program

Some functions have no place in Lidra, such as one that takes a generic type of the library's own. A few lines in the library's
language, in a file beside the program, give them a simple form:

```
import headings from rust "headings.rs"
```

It is an import like any other: read, sealed and called the same way, with typings of its own. It can use every package of its language that
`project.lid` lists, and counts as their import. This works for C, Rust, Go, Python, Java and JavaScript.

A JavaScript file is written `from js "./mine.js"`, as JavaScript itself does, because a package can be called `decimal.js`. It may
import other files of the program's folder, and types in a `mine.d.ts` are read. Those in its `/** @param */` lines are too, as guesses.

## Giving a library a function

```
rows.sort_by(fn(row) { row.price })
```

A function can be given wherever the shape says `fn(Row) -> Float`. While the library's call
runs, it may call that function as often as it likes. An error in it goes back
through the library and ends the call with that same Lidra error, unless the library handled it.

A library may keep the function and call it during a later call to the same library.
It cannot call it when no call is running, because nothing in Lidra would be waiting: that gives the library an error. To listen for events, a program calls and
waits in a [task](../together/together-design.md).

A function kept by a library is let go when the library restarts or the library drops it. If it
holds something that the library also holds, both stay until then.

## Several at once

Tasks can call one library at the same time. JavaScript works on them together, as it would
by itself. A library of any other language runs one call at a time. In a helper or `unsafe` it runs several when its import says `together`, because
its types do not say whether two may run at once.

A slow call is limited like any other work: `clock.within(limit: 5.seconds, do: ...)`. When
time is up, the helper is replaced. A sealed library is stopped and gets fresh memory.

## Installing

A package has a line in `project.lid`, the one file for all languages
([packages](../packages/packages-design.md)). `lidra check` gives the command when it has none:

```
blog.lid:3:1: slugify is not in project.lid
  try: lidra add js slugify
```

`lidra build` says what the program needs on another machine. Tests call the real library or [a mock of it](../testing/testing-design.md),
and run again when its version changes.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where types are written | A typings file for each library, written by the tool | Under each import | Two files that use a library would repeat them, and a C library's answers could differ |
| | | Only in the library, as Kotlin does with Java | The reader would have to open a type file in another language, and a correction would have no place |
| | | Always written by hand | An agent would copy types that a tool can read without mistakes |
| What a library is for | The goal of the file that imports it | `for Goal` at the end of each import | A file serves one goal, so the ending could only repeat it |
| Correcting a library's types | `own` with a reason | Silently winning over them | A later version may fix the mistake, and the reason says when to look again |
| What the shape holds | What the program uses | Everything the library has | Some have hundreds of options |
| A type that is not clear | `Any`, which a program has to read before using | Stop and ask | The library would be unusable until somebody had answered |
| Held things | A type of its own, not data | Copy what can be copied | A copy of an open file is not an open file |
| What Lidra cannot call | A small file in the library's language | Lidra writes such code itself | It would have to guess what the author wants. An AI writes these few lines well |
| Functions called with no call running | Refused | Queue them | A library waits for the answer, so a queue would hold it up with nobody to answer |

## Open Questions & Future Decisions

### Deferred
1. Mock libraries in tests, for those that reach the network.
