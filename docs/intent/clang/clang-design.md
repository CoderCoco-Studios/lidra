---
prefix: CLIB
---
# C libraries

Status: approved by the owner.

## Context and Design Philosophy

A C header gives the types and leaves out what matters most: which results are errors, who
frees what, and which pointers get filled in. Guessing wrong corrupts memory, so Lidra asks,
once, and the answers stand in the library's typings file. Everything else is worked out. The [imports](../imports/imports-design.md)
design has what all languages share. Figures come from [trials](../../trials/libraries/README.md).

## An example

```
typings for c "sqlite3"

type Sqlite3 freed by sqlite3_close
type Sqlite3Stmt freed by sqlite3_finalize

fn sqlite3_open(filename: Text, out db: Sqlite3) fails unless 0
fn sqlite3_prepare_v2(
  db: Sqlite3,
  sql: Text,
  n_byte = -1,
  out statement: Sqlite3Stmt,
  tail = None,
) fails unless 0
fn sqlite3_step(statement: Sqlite3Stmt) -> Int32 fails unless 100, 101
fn sqlite3_column_text(statement: Sqlite3Stmt, column: Int32) -> Option<Text>
```

```
import sqlite3_open, sqlite3_prepare_v2, sqlite3_step, sqlite3_column_text from c "sqlite3" for Notes
  access Files

fn first_title(path: Text) -> Option<Text> fails CError {
  const db = try sqlite3_open(path)
  const titles = try sqlite3_prepare_v2(db, sql: "select title from notes")
  if try sqlite3_step(titles) == 100 { try sqlite3_column_text(titles, column: 0) } else { None }
}
```

A shape lists every C input in C's order, so it can be laid beside the header.

## What the header leaves open

| Question | Lidra writes, where it can tell | The author writes |
|---|---|---|
| Which results are errors? | Nothing: it asks for every result that is an `int` | `fails unless 0`, `fails if -1`, or `-> Int32` when none is |
| Filled in, or read? | | `out db: Sqlite3`: not given at the call, and given back as the result |
| Who frees it? | `const char *` stays the library's, and is copied | `-> Text freed by free`, or `freed by nobody`. `type Sqlite3 freed by sqlite3_close` |
| How long is it? | | `data: Bytes, length = data.count` |
| How much room is there? | | `out into: Bytes, length = room`: the call takes `room`, and the result is cut to what was used |
| What goes there? | | `n_byte = -1`: a fixed value, or a name from the header. A function that the program does not give is `= None` |
| Does the library keep a function? | | Nothing if it calls it only while the call runs, otherwise `kept by db` |

Each question is one message at the first call, with the lines to choose from.
Of 291 functions in SQLite's header, 51 leave nothing open and 151 leave one question.

- **A call gives one result**: what `out` was filled with, or what the function gives back. At most one input
  is `out`; others get `= None`, where the library allows it.
- **A handle made by a failed call is freed**, as SQLite asks for.
- **What `freed by` names is called once**, when the last holder lets go, and nobody calls it by hand.
  A handle keeps those that its call was given, so a statement is always freed before its database.
- **`fails` and an import's `error` take names from the header** too: `fails unless SQLITE_ROW, SQLITE_DONE`
  and `error SQLITE_BUSY as Busy`.
- **Error words.** `CError` holds the code. `fails unless 0, says sqlite3_errmsg(db)` adds the
  library's words, when that function takes an input of the same call.

## Values

Whole and fractional numbers are those of [types](../types/types-design.md). A struct with
visible fields is a record, given by value or as a pointer to a copy. A struct without them is a held
`type`. An `enum` is an `Int32`. `char *` is `Text` and has to be valid UTF-8; for anything else the shape says
`Bytes`.

Functions with any number of inputs, unions, bit fields and macros that take inputs are not called directly. Such a library needs a small C file beside the program, imported like any other.

## Giving a C library a function

```
fn sqlite3_busy_handler(
  db: Sqlite3,
  handler: fn(data = None, tries: Int32) -> Int32 fails if 0 kept by db,
  data = None,
) fails unless 0
```

```
try sqlite3_busy_handler(db, handler: fn(tries) { if tries < 5 { 1 } else { 0 } })
```

- **The function's own inputs** are listed in C's order too, and one with a fixed value is not given to the program's function. A `const char *` is copied as
  `Text`, bytes have their count beside them, a struct is copied, and a held type is lent: using it after the function returned fails with `Ended`.
- **It gives back** a number, a `Bool`, an `enum` or nothing. Text would leave open who frees it.
- **The `void *` that C hands back is not needed.** Each Lidra function that a library has gets a C function of its own, out of 64 for each such input. A
  65th at the same time makes the call fail.
- **`kept by db`** keeps the function until `db` is freed, and `kept by library` until the library ends. `lidra check` asks, since a header does not say.
- **`fails if 0`** after the function's result is what C gets when the program's function fails. The library then ends its work its own way, and the call that was running fails
  with the Lidra error. Without it, Lidra stops the library at once: it starts afresh, and what was held from it is gone. An `unsafe` import cannot be
  stopped, so there a function that can fail needs `fails if`.
- **Everything else** is as for [Go and Rust](../glue/glue-design.md): the function may call the same library, one runs at a time, and only what the program uses is built.

SQLite's header has 44 functions that take one. In 16 it only frees something, which a fixed value such as `SQLITE_TRANSIENT` answers, and about 15 can be given one this way.

## Finding a library

| Line in `packages.lid` | Header | Library |
|---|---|---|
| `c "sqlite3" 3.45.1 from "https://..."` | `sqlite3.h` in it | Built from the source there |
| `c "openssl" from system` | As the typings' `header "openssl/ssl.h"` says | What `pkg-config openssl` says, or `-lopenssl` |
| None, for `from c "stb_image_resize2.h"` | That file, beside the program | Built with the program |

Lidra reads the header with Clang, in about 0.1 seconds. From source it builds every `.c` file at the top of the
folder and in its `src`, apart from any with a `main`. For a library that is all in its header, such as `stb`'s,
it defines the name that the header asks for, `STB_IMAGE_RESIZE_IMPLEMENTATION`.

## Checking and running

Lidra writes a C function for each shape. Clang compiles it against the real header with its
warnings as errors, and it asserts that each result has the type the shape says. A shape that does not fit
the header therefore never builds, and the message points at its line.

A library with source is [sealed](../libraries/libraries-design.md): the same C functions are compiled with it to
WebAssembly. The system's own library runs in a helper, a small program that `lidra build` puts
beside the main one. An `unsafe` import has the same functions called directly.
A sealed library reaches only what its `access` lines list. In a helper or `unsafe` it can do whatever
the program can, and `lidra check` says that nothing holds it to them.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| What a header does not say | Ask | Guess from habit, such as 0 for success | `sqlite3_step` succeeds with 100. A wrong guess hides an error or frees memory twice |
| Fixed values | In the shape | A wrapper in C | The author writes only Lidra |
| Reading a header | Clang | A list of known libraries | Works for any library, and Lidra needs Clang already |
| Telling several given functions apart | A C function for each | C's `void *`, handed back | 29 of the 32 functions of expat that take one have none beside it, and the author would have to say which it is |
| At once | One call at a time. `together` allows more, in a helper or `unsafe` | All | A header does not say, and the mistake shows up at random |

## Open Questions & Future Decisions

### Deferred
1. Constants of a header by name in a program, `SQLITE_ROW` in place of 100.
2. C++, through a C header where the library has one.
3. Lists of numbers as C arrays, also as inputs of a given function.
