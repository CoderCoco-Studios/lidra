---
title: C
summary: Call C libraries from a header, from source or from the system, and say in typings what a header leaves open about errors and freeing.
---

A Lidra program can call a C library through its header: a `.h` file beside the program, a library built from its source, or one that the system has installed. Lidra reads the header with Clang and works out the types.

A C header leaves out what matters most: which results are errors, who frees what, and which pointers get filled in. A wrong guess corrupts memory, so Lidra does not guess. It asks once, in a message from `lidra check` that shows the line to write, and your answer stands in the library's typings file.

This page covers what is particular to C. The model that every language shares (the import, the typings file, `access` lines, `try` on every call) is in [Using libraries from other languages](overview.md). Read that page first.

## A first library

Two files stand beside the program. This is `dice.h`:

```c
#ifndef DICE_H
#define DICE_H

/* How many ways a number of dice can fall, or -1 for dice that cannot be. */
int ways(int sides, int dice);

/* The name of a die, such as "d6". The text belongs to the library. */
const char *die_name(int sides);

/* The highest total of some dice. */
long highest(int sides, int dice);

#endif
```

`dice.c` holds the three functions. The program imports from the header:

```lidra
module Game "Say how two dice can fall."
  rule pairs "Two dice of six sides fall in 36 ways."

import ways, die_name, highest from c "dice.h"

fn pairs(sides: Int32) -> Int32 fails CError { try ways(sides, dice: 2) }

fn run(terminal: system.Terminal) fails CError {
  const die = (try die_name(6)) else "a die"
  terminal.print(
    "{die}: {try pairs(6)} ways, at most {try highest(sides: 6, dice: 2)}",
  )
  match ways(sides: 0, dice: 2) {
    CError(library, name, code, said) => terminal.print(
      "{library} {name} code {code}: {said}",
    )
    count => terminal.print("{count}")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}

test pairs: pairs(6) == 36
```

The first check stops with a question. The header says that `ways` gives an `int`, and not what the number means:

```console
$ lidra check game.lid
game.lid:4:8: dice.h leaves open what ways's results mean
  import ways, die_name, highest from c "dice.h"
         ^
  in C: int ways(int sides, int dice)
  try in typings/dice.h.c.types.lid, if every result is good: fn ways(sides: Int32, dice: Int32) -> Int32
  or, if others than 0 are errors: fn ways(sides: Int32, dice: Int32) fails unless 0
  module Game: Say how two dice can fall.
```

Read the library's documentation before you choose. Here the comment in the header says that -1 is the error, which is neither of the two suggestions, so the line to write is a third. Create `typings/dice.h.c.types.lid`:

```lidra
typings for c "dice.h"

fn ways(sides: Int32, dice: Int32) -> Int32 fails if -1
```

The next check adds the lines that leave nothing open, builds the library, and runs:

```console
$ lidra check game.lid
Wrote typings/dice.h.c.types.lid
OK: 1 module, 2 functions, 1 test (1 run)
dice.h is sealed into the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run game.lid
d6: 36 ways, at most 12
dice.h  code -1: ways gave -1
```

```lidra
typings for c "dice.h"

fn ways(sides: Int32, dice: Int32) -> Int32 fails if -1

fn die_name(sides: Int32) -> Option<Text>

fn highest(sides: Int32, dice: Int32) -> Int
```

A shape lists every C input in C's order, so you can lay it beside the header.

## Finding a library

C has no registry, so a library's line in [the project file](../packages/project-file.md) says where it is.

| How it is named | Header | Library | Runs |
| --- | --- | --- | --- |
| `from c "dice.h"`, with no line in the project file | That file, beside the program | The `.c` file of the same name beside it, built with the program | Sealed |
| `c "miniz" 3.0.2 from "https://..."` | `miniz.h` in the source | Built from the source at that address | Sealed |
| `c "dice" 1.0 from "mylib"` | `dice.h` in that folder | Built from the source in the folder | Sealed |
| `c "sqlite3" from system` | `sqlite3.h` on the machine | What `pkg-config sqlite3` says, or `-lsqlite3` | In a helper |

Where each of these runs, and what "sealed" means, is in [Where a library runs](where-libraries-run.md).

### From source

Give the name, the version, and an `https` address of an archive (`.zip` or a tar file) or of a single file:

```console
$ lidra add c miniz 3.0.2 from "https://github.com/richgel999/miniz/releases/download/3.0.2/miniz-3.0.2.zip"
Fetching miniz 3.0.2
Added miniz 3.0.2.
```

```lidra
project Sums
  c "miniz" 3.0.2 from "https://github.com/richgel999/miniz/releases/download/3.0.2/miniz-3.0.2.zip"
```

`packages.lock` holds the fingerprint of what was fetched. If the address later gives something else, the library is not used. An `http` address is refused, since anybody on the way could change what arrives.

Lidra builds every `.c` file at the top of the source folder and in its `src` folder, apart from any with a `main`. For a library that is all in its header, such as those of `stb`, it defines the name that the header asks for, such as `STB_IMAGE_RESIZE_IMPLEMENTATION`.

```lidra
module Sums "Tell whether two files hold the same bytes."
  rule crc "The CRC-32 of the text 123456789 is cbf43926."

import mz_crc32, mz_version from c "miniz"

fn crc_of(data: Bytes) -> Int fails CError {
  try mz_crc32(crc: 0, data)
}

fn run(terminal: system.Terminal) fails CError {
  terminal.print((try mz_version()) else "?")
  const crc = try crc_of("123456789".bytes)
  terminal.print("{crc}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}

test crc: crc_of("123456789".bytes) == 3421780262
```

The header leaves one thing open, and the check shows the line to start from:

```text
sums.lid:4:8: miniz leaves open how long ptr is
  import mz_crc32, mz_version from c "miniz"
         ^
  in C: mz_ulong mz_crc32(mz_ulong crc, const unsigned char *ptr, size_t buf_len)
  try in typings/miniz.c.types.lid: fn mz_crc32(crc: Int, ptr: Bytes, buf_len = ptr.count) -> Int
```

You may give the inputs names of your own, as long as their order and types stay C's:

```lidra
typings for c "miniz"

fn mz_crc32(crc: Int, data: Bytes, size = data.count) -> Int
```

```console
$ lidra check sums.lid
Wrote typings/miniz.c.types.lid
OK: 1 module, 2 functions, 1 test (1 run)
miniz is sealed into the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run sums.lid
11.0.2
3421780262
```

### From the system

```console
$ lidra add c sqlite3 from system
Added sqlite3, from this system.
```

```lidra
project Notes
  c "sqlite3" from system
```

Lidra finds the library with `pkg-config`, or by its name where `pkg-config` does not know it. The header is `<name>.h` unless the typings file names another on its first line: `typings for c "openssl" header "openssl/ssl.h"`. When it is not installed, the check says so:

```text
Lidra found no sqlite3.h on this machine.
  try: install sqlite3 with its headers
  or, if its header has another name, start typings/sqlite3.c.types.lid with: typings for c "sqlite3" header "other.h"
```

A system library has no source to seal, so it runs in a helper, and a machine that runs the built program needs the library too. Windows has no shared place for such libraries, so a program with one builds for Linux and macOS only. `lidra check` says both:

```text
sqlite3 runs in a helper, since it is the system's own and there is no source to seal. Nothing holds it to its access lines
native: linux, mac. not windows: c "sqlite3" is not there (notes.lid:4). page: no, it has no Screen and 1 more. wasm: no, sqlite3 cannot be sealed (notes.lid:4).
```

## What the header leaves open

Each question comes as one message at the first import, with the lines to choose from. This table lists them all.

| Question | What you write in the shape | Meaning |
| --- | --- | --- |
| Which results are errors? | `fails unless 0` | Every result but 0 fails the call. The call gives nothing back |
| | `-> Int32 fails unless 100, 101` | Every result but those fails the call. The call gives the result back |
| | `-> Int32 fails if -1` | That result fails the call |
| | `-> Int32` | No result is an error |
| Is a pointer filled in, or read? | `out db: Sqlite3` | The call fills it in. You do not give it, and it is the call's result |
| Who frees a handle? | `type Sqlite3 freed by sqlite3_close` | That function, called by Lidra when the last holder lets go |
| | `type Bell freed by nobody` | Nothing does |
| Who frees a text that comes back as `char *`? | `-> Text freed by free` | Your program does, with that function, after copying the text |
| | `-> Text freed by nobody` | The library keeps it. The text is copied |
| How long is a pointer's data? | `data: Bytes, size = data.count` | The count is taken from the bytes. You do not give it |
| How much room does a buffer have? | `out into: Bytes, c_room = room` | The call takes `room`, and gives back only the bytes that were used |
| What goes into an input that is always the same? | `n_byte = -1`, `tail = None` | A fixed value, or a name from the header. You do not give it |
| Does the library keep a function you gave it? | `kept by db`, `kept by library` | See [Functions given to Go, Rust and C libraries](glue.md#c-functions) |

A `const char *` result needs no answer: the text stays the library's and is copied, and its shape is `Option<Text>` because the pointer can be null.

A shape that does not fit the header never builds. Lidra writes a C function for each shape, and Clang compiles it against the real header with warnings as errors. The message points at the line of the shape:

```text
typings/text.h.c.types.lid:10:1: checksum gives an unsigned int in C, not a Text
  fn checksum(data: Bytes, size = data.count) -> Text
  ^
  in C: unsigned int checksum(const unsigned char *data, size_t size)
```

:::why
Habit is not good enough to guess from. Most C functions give 0 for success, but SQLite's `sqlite3_step` succeeds with 100 or 101. A wrong guess hides an error or frees memory twice, so each answer is written down once, by someone who read the library's documentation, where every reader can see it.
:::

## Handles, pointers and `freed by`

SQLite shows all of it together. The header has two opaque structs, `sqlite3` and `sqlite3_stmt`. Each becomes a held `type`: your program holds a value and gives it back to the library's functions, and never sees inside. The checker asks about each:

```text
notes.lid:4:8: sqlite3 leaves open what sqlite3_open's results mean, and whether pp_db is filled in
  import sqlite3_open,
         ^
  in C: int sqlite3_open(const char *filename, sqlite3 **ppDb)
  try in typings/sqlite3.c.types.lid: fn sqlite3_open(filename: Text, out pp_db: Sqlite3) fails unless 0
notes.lid:4:8: sqlite3 leaves open what frees a Sqlite3
  import sqlite3_open,
         ^
  try in typings/sqlite3.c.types.lid: type Sqlite3 freed by sqlite3_close
  or, if nothing does: type Sqlite3 freed by nobody
```

These typings answer every question for the six functions that the program uses:

```lidra
typings for c "sqlite3"

type Sqlite3 freed by sqlite3_close
type Sqlite3Stmt freed by sqlite3_finalize

fn sqlite3_open(filename: Text, out db: Sqlite3) fails unless SQLITE_OK

fn sqlite3_exec(
  db: Sqlite3,
  sql: Text,
  callback = None,
  data = None,
  errmsg = None
) fails unless 0, says sqlite3_errmsg(db)

fn sqlite3_prepare_v2(
  db: Sqlite3,
  sql: Text,
  n_byte = -1,
  out statement: Sqlite3Stmt,
  tail = None
) fails unless 0, says sqlite3_errmsg(db)

fn sqlite3_step(statement: Sqlite3Stmt) -> Int32 fails unless 100, 101

fn sqlite3_column_text(statement: Sqlite3Stmt, column: Int32) -> Option<Text>

fn sqlite3_libversion() -> Option<Text>
```

```lidra
module Notes "Keep notes in a database."
  rule first "The first title that was put in is the first that comes out."

import sqlite3_open,
  sqlite3_exec,
  sqlite3_prepare_v2,
  sqlite3_step,
  sqlite3_column_text,
  sqlite3_libversion from c "sqlite3"
  access Files

fn first_title(path: Text) -> Option<Text> fails CError {
  const db = try sqlite3_open(path)
  try sqlite3_exec(db, sql: "create table notes (title text)")
  try sqlite3_exec(
    db,
    sql: "insert into notes values ('Buy tea'), ('Call Ann')",
  )
  const titles = try sqlite3_prepare_v2(db, sql: "select title from notes")
  if (try sqlite3_step(titles)) == 100 {
    try sqlite3_column_text(statement: titles, column: 0)
  } else {
    None
  }
}

fn run(terminal: system.Terminal) fails CError {
  terminal.print((try sqlite3_libversion()) else "?")
  terminal.print((try first_title(":memory:")) else "no notes")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}

test first: first_title(":memory:") == Some("Buy tea")
```

```console
$ lidra run notes.lid
3.45.1
Buy tea
```

What the lines do:

- **`out db: Sqlite3`** makes `sqlite3_open(path)` give the database as its result. A call gives one result: what `out` was filled with, or what the function gives back. At most one input is `out`.
- **`n_byte = -1`** and **`tail = None`** are given by Lidra on every call. `None` is a null pointer.
- **`freed by sqlite3_close`** is called once, when the last holder lets go of the database. Nobody calls it by hand, and nothing is left behind.
- **A handle keeps the handles its call was given.** The statement was made from `db`, so it is always freed before its database.
- **A handle made by a call that then fails is freed**, as SQLite asks.

## Errors

A result that the shape marks as an error fails the call with `CError`:

| Field | Holds |
| --- | --- |
| `library` | The library, such as `dice.h` |
| `name` | Empty for a result that the shape marks as an error. A name such as `LibraryRestarted` or `Ended` where Lidra itself ended the call |
| `code` | The result that the function gave, as text |
| `said` | What went wrong: `ways gave -1`, or the library's own words where the shape has `says` |

`says` after the `fails` clause names a function of the library that gives the words for an error. It takes an input of the same call:

```lidra
fn sqlite3_exec(...) fails unless 0, says sqlite3_errmsg(db)
```

With that line, a query that SQLite cannot read fails with code `1` and SQLite's own text: `near "nothing": syntax error`.

`fails` and an import's `error` line take names from the header too, so `fails unless SQLITE_ROW, SQLITE_DONE` reads like the documentation. An `error` line gives one code a name of your program's own:

```lidra
import sqlite3_open, sqlite3_exec from c "sqlite3"
  error SQLITE_ERROR as BadQuestion

error BadQuestion "the question makes no sense"

fn main(terminal: system.Terminal) {
  match sqlite3_open(":memory:") {
    BadQuestion => terminal.print("a bad question")
    CError(said) => terminal.print(said)
    db => {
      match sqlite3_exec(db, sql: "select nothing from nowhere") {
        BadQuestion => terminal.print("a bad question")
        CError(code, said) => terminal.print("{code}: {said}")
      }
    }
  }
}
```

```console
$ lidra run broken.lid
a bad question
```

A crash of the library, such as a write outside its memory, is also a `CError`, unless the import says `unsafe`. See [Where a library runs](where-libraries-run.md#after-a-crash).

## How types map

| C | Lidra |
| --- | --- |
| `int`, `int32_t` | `Int32` |
| `int8_t` to `int16_t`, `uint8_t` to `uint64_t`, `unsigned int`, `size_t` | The number type of the same size |
| `int64_t`, `long` | `Int` |
| `float`, `double` | `Float32`, `Float` |
| `const char *` as an input | `Text` |
| `const char *` as a result | `Option<Text>`: a copy, and `None` for a null pointer |
| `char *` as a result | `Text`, with `freed by` |
| A pointer to bytes with a length beside it | `Bytes` |
| A `struct` with visible fields | A record, given by value or as a pointer to a copy |
| A `struct` without them | A held `type` |
| An `enum` | `Int32` |
| A function pointer | `fn(A) -> B`, see [Functions given to Go, Rust and C libraries](glue.md#c-functions) |
| A null pointer | `None` |

Text has to be valid UTF-8. For anything else, write `Bytes` in the shape.

C's `long` has 32 bits on Windows and in a sealed library, and 64 bits elsewhere. Its shape is `Int`, and a number that does not fit where the library runs fails the call.

The header `text.h` below has a text that the caller frees, bytes with a length, a buffer to fill, a struct and an enum:

```c
#include <stddef.h>

/* A new text in capitals. The caller frees it with free. */
char *shout(const char *text);

/* The sum of some bytes. */
unsigned int checksum(const unsigned char *data, size_t size);

/* Writes up to room bytes of a greeting into the buffer, and says how many. */
size_t greeting(unsigned char *into, size_t room);

struct point { double x; double y; };
struct point mirrored(struct point at);

enum level { LOW, HIGH = 5 };
enum level raised(enum level from);

/* Any number of inputs: cannot be called directly. */
int total(int count, ...);
```

The check asks three questions about it:

```text
buffers.lid:3:8: text.h leaves open who frees shout's result
  import shout,
         ^
  in C: char *shout(const char *text)
  try in typings/text.h.c.types.lid, if the program does: fn shout(text: Text) -> Text freed by free
  or, if the library keeps it: fn shout(text: Text) -> Text freed by nobody
buffers.lid:4:3: text.h leaves open how long data is
    checksum,
    ^
  in C: unsigned int checksum(const unsigned char *data, size_t size)
  try in typings/text.h.c.types.lid: fn checksum(data: Bytes, size = data.count) -> UInt32
buffers.lid:5:3: text.h leaves open whether into is filled in
    greeting,
    ^
  in C: size_t greeting(unsigned char *into, size_t room)
  try in typings/text.h.c.types.lid: fn greeting(out into: Bytes, c_room = room)
```

With the three suggested lines in the typings file, `lidra check` adds the rest:

```lidra
typings for c "text.h"

type Point {
  x: Float
  y: Float
}

fn shout(text: Text) -> Text freed by free

fn checksum(data: Bytes, size = data.count) -> UInt32

fn greeting(out into: Bytes, c_room = room)

fn mirrored(at: Point) -> Point

fn raised(from: Int32) -> Int32
```

```lidra
module Buffers "Hand texts and bytes to C."

import shout,
  checksum,
  greeting,
  mirrored,
  raised,
  Point from c "text.h"

fn run(terminal: system.Terminal) fails CError {
  terminal.print(try shout("tea"))
  const sum = try checksum("abc".bytes)
  terminal.print("{sum}")
  terminal.print((try greeting(5)).to_hex())
  const at = try mirrored(Point(x: 1.0, y: 2.0))
  terminal.print("{at.x} {at.y}")
  terminal.print("{try raised(0)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run buffers.lid
TEA
294
68656c6c6f
2 1
5
```

`greeting(5)` takes the room, 5 bytes, and gives back the bytes that C wrote: `hello` in hexadecimal.

## What must be installed

| To | You need |
| --- | --- |
| Check and build | Clang |
| Seal a library into the program | The tools that seal any library (see [Where a library runs](where-libraries-run.md#what-sealing-needs)) |
| Fetch a library from an address | `curl`, and `unzip` or `tar` for an archive |
| Use a library `from system` | The library with its headers, and `pkg-config` where the library relies on it |
| Run the built program | Nothing for a sealed library. For one `from system`, the library itself |

## How it is built and where it runs

| The library | Runs | `lidra check` says |
| --- | --- | --- |
| Has source, plain import | Sealed inside the program | `dice.h is sealed into the program` |
| `from system` | In a helper | `sqlite3 runs in a helper, since it is the system's own and there is no source to seal` |
| Import says `together` | In a helper, or directly with `unsafe` | `shaky.h runs in a helper, since its import says together, and a sealed library makes one call at a time` |
| Import says `unsafe "reason"` | Directly in the program | `shaky.h runs directly in the program` |

A sealed library is compiled to WebAssembly and built into the program, with memory of its own. It reaches only what the `access` lines under its import list, a crash in it is a `CError`, and nothing extra ships with the program. A library in a helper or with `unsafe` can do whatever the program can, and `lidra check` says that nothing holds it to its `access` lines.

The lock keeps the word `sealed` for a library that was sealed. If it can no longer be, for example on a machine without the tools, the check stops, so that a library never moves to a weaker place quietly:

```text
sums.lid:4:36: miniz was sealed into the program, and now cannot be, since the tools that seal a library are not all here
  import mz_crc32, mz_version from c "miniz"
                                     ^
  try: sudo apt install wabt lld wasi-libc libclang-rt-dev-wasm32
  or, to run it in a helper: take the word sealed out of its line in packages.lock
```

`lidra build` puts the helper of each library that needs one beside the program:

```console
$ lidra build notes.lid
Built notes
Another machine needs sqlite3, and the file notes.sqlite3 beside the program.
```

A program makes one call at a time to a C library, since a header does not say whether more is safe. `together` under the import allows several at once, and takes the library out of the sealed place.

If sealing costs too much speed, `unsafe` with a reason calls the library directly. A crash then ends the program. In one trial, a million database rows took 1.0 seconds directly and 1.6 seconds sealed.

```lidra
import ways from c "dice.h"
  unsafe "Runs for every frame."

fn run(terminal: system.Terminal) fails CError {
  terminal.print("{try ways(sides: 6, dice: 3)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra check fast.lid
OK: 1 module, 1 function, 0 tests
dice.h runs directly in the program
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run fast.lid
216
```

[`lidra intent`](../tool/intent.md) lists every `unsafe` import with its reason, so the owner of the program sees what could end it.

A program with sealed C libraries builds for every output: a native program, a page and a `.wasm` file.

## What cannot be called

| In the header | Lidra says |
| --- | --- |
| A function with any number of inputs, `int total(int count, ...)` | `total takes any number of inputs, so it cannot be called directly` |
| A result that is a pointer the header says too little about, such as `const unsigned char *` | `sqlite3_column_text gives a pointer that the header says too little about, so it cannot be called directly` |
| A function pointer that takes such a pointer | `sqlite3_exec has to be given a function that takes a pointer that the header says too little about, so it cannot be called directly` |
| Unions, bit fields, and macros that take inputs | The import is rejected, with the advice to wrap it |

There are two ways on. Where the right shape is clear from the documentation, write it in the typings file yourself: `sqlite3_column_text` above gives text, and `sqlite3_exec` can do without its function, with `callback = None`. For everything else, write a small `.c` file beside the program with a function that calls the library in a simpler form, and import that file like any other.

:::planned
Three things are designed and not in Lidra 0.2.0: constants of a header by name in a program (`SQLITE_ROW` in place of 100 outside the typings file), C++ libraries through a C header, and lists of numbers passed as C arrays.
:::

## See also

- [Using libraries from other languages](overview.md)
- [Typings files](typings.md)
- [Access, crashes and unsafe](access-and-safety.md)
- [Functions given to Go, Rust and C libraries](glue.md)
- [Where a library runs](where-libraries-run.md)
- [The project file](../packages/project-file.md)
