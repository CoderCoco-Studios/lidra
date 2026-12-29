# Trials: calling JavaScript and C libraries as published

Used by the [imports](../../intent/imports/imports-design.md), [js](../../intent/js/js-design.md)
and [clang](../../intent/clang/clang-design.md) designs. One Linux machine, Node 22, Clang 18,
2026-12-25. Written by hand, to learn, not to keep.

| File | Run with | Shows |
|---|---|---|
| `types.js` | `npm i typescript@5 @types/node` and the libraries, then `node types.js slugify marked` | How many functions' TypeScript types map to Lidra with nobody asked |
| `headers.py` | `python3 headers.py` | Which questions a C header leaves open |
| `helper.mjs`, `call.py` | `npm i slugify lodash`, then `python3 call.py` | A Node helper with calls at once, and a function handed to a library |
| `shape.c` | `clang -Wall -Werror shape.c $(pkg-config --libs sqlite3 zlib)` | What Lidra would write for SQLite and zlib, checked against their headers by Clang |

## JavaScript types

| Library | Functions that map with nobody asked | What stops the others most |
|---|---|---|
| slugify | 2 of 4 | An input that can be one of several kinds |
| marked | 47 of 93 | Generic types |
| nanoid | 3 of 4 | Generic types |
| dayjs | 27 of 35 | One of several kinds |
| better-sqlite3 | 1 of 1; its methods were not counted | |
| lodash | 77 of 304 | Generic types |
| axios | 37 of 83 | One of several kinds |
| sharp | 11 of 13 | One of several kinds |
| `node:path` | 12 of 12 | |
| `node:fs/promises` | 0 of 32 | One of several kinds: a path is text, bytes or an address |

In all, 217 of 581. Reading the types takes 0.4 to 1.8 seconds, nearly all of it TypeScript's own start.
Only the first form of a function with several was counted.

## C headers

| Header | Functions | Nothing open | One question | More |
|---|---|---|---|---|
| `sqlite3.h` | 291 | 51 | 151 | 89 |
| `zlib.h` and what it includes | 197 | 54 | 118 | 25 |
| `png.h` | 246 | 175 | 51 | 20 |
| `math.h` | 438 | 380 | 58 | 0 |

The questions, most common first: which results mean an error, how long a buffer is, who
frees a result, whether a pointer is filled in or read, and what a given function does.
Reading a header takes about 0.1 seconds.

## JavaScript without types

`guess.js` hides the community's types for 19 packages that ship none, works types out from the code
alone, and compares. `load.js` lists what a package exports by loading it. Run with
`node guess.js he qs semver`, the packages in `node_modules` and their `@types` in `typ/node_modules`.

| Inputs and results | As the code stands | With TypeScript's repair "infer from usage" |
|---|---|---|
| Right | 74 | 99 |
| Right but too wide, such as `Bool` or a record where only one is meant | 0 | 13 |
| Different | 5 | 17 |
| Nothing to say | 145 | 90 |
| Function not found by reading | 300, of them 267 in validator | 305 |

- **Some that differ are not wrong.** `ms` takes and gives both text and numbers, and only the first form
  that people wrote down was compared. `he.escape` was plainly wrong: a record in place of text.
- **Loading found what reading missed**: all of validator's, numeral's and mustache's functions, in about 40 ms each.
- **Reading takes 1 to 2 seconds a package**, nearly all of it TypeScript's own start.

## The Node helper

| | |
|---|---|
| First call, Node's start included | About 30 ms |
| A call and its answer | 51 to 63 µs |
| Each of 3,000 calls sent without waiting | 5 µs |
| 20 calls at once that each wait 200 ms | 202 ms in all |
| A library calling a Lidra function | 43 to 116 µs |

- A library's own function has to return at once, so while it waits for Lidra, the helper
  reads the pipe itself. Other calls that arrive meanwhile are kept, and all were answered.
- A helper that always waits that way stops Node's own work between calls. It must listen
  through Node, and only read by itself while a library waits.
- better-sqlite3 asks a function how many inputs it has. Without the right number it
  registered one that could not be found.
- It also kept a Lidra function and called it during a later call. That worked.
- An error in the Lidra function reached JavaScript as a throw, and came back from there.

## Node's own limits on access

With `--permission`, Node 22 refused reading and writing files, starting programs and native
add-ons, with an error that names what was tried. It did not refuse the network.

## C

- Clang rejects a call that does not fit the header, so the C that Lidra writes is checked for free.
- SQLite makes a handle even when opening fails, which has to be freed.

## Sealed: compiled to WebAssembly, then to C, then into the program

Clang, Cargo and Go each made a WebAssembly file, WABT's `wasm2c` turned it into C, and Clang
built that into one native program (`sealed_*`). Built from Ubuntu's `wabt`, `wasi-libc` and
`libclang-rt-18-dev-wasm32`.

| | |
|---|---|
| zlib pressing 10 MB | 62 ms, against 36 ms for the system's own zlib. Same size of result |
| Copying 10 MB in | 2.9 ms |
| A Rust `slug` call, text in and out | 0.05 µs |
| A Go `slug` call, text in and out | 4.6 µs. The first is ready in 1.2 ms |
| zlib writing outside its memory | Caught. The program carried on |
| A Rust panic | Caught. The program carried on |
| Building once, from WebAssembly on | zlib 1.5 s, two Rust packages 9 s, Go 83 s: Go's own runtime comes along, as 36 MB of C and 6.7 MB of program |

`sealed_js.c` holds QuickJS, a JavaScript engine in C, sealed the same way. It ran slugify and
lodash with no Node: 17 µs a call against about 60 µs to Node, and 20 ms to start with three
libraries. Inside itself Node runs the same function in 1 µs, so heavy work is far slower
this way, and nothing that needs Node's own modules can run.

Not tried: a function given to a sealed library, files, and running out of stack.

## Started in the background

`warm.py`: the first call to Node took 25 ms when nothing was started, 2.2 ms when Node had
been started 0.1 s before, and 0.6 ms when the library was loaded by then too.

A Python helper answered its first call in 32 ms, then took 57 µs a call.

## npm without install scripts

With `--ignore-scripts`, better-sqlite3 installs but cannot find its native part. slugify and
lodash work.

## Rust, Go, Python and Java

The same machine on 2026-12-26, with Rust 1.97, Go 1.27, Python 3.13 and Java 21.

How many public functions have only types that Lidra has a place for. What a call needs to be told
besides, such as whether a result may be missing, is not counted.

| Language | Read with | Libraries | Functions that map | What stops the others most |
|---|---|---|---|---|
| Rust | `reach_rust.py`, from rustdoc's JSON | base64, chrono, image, pulldown-cmark, regex, rust_decimal, semver, slug, strsim, uuid | 734 of 1,084 | Generic types of the library's own, 310 |
| Go | `reach_go.go`, with `go/types` | slug, goldmark, uuid, decimal, semver, yaml, imaging, levenshtein, bcrypt, resty | 399 of 478 | Functions, any, and streams |
| Python | `reach_python.py`, from hints and typeshed | slugify, markdown, Pillow, dateutil, requests, bs4, PyYAML, Jinja, packaging | 221 of 444 | One of several kinds |
| Java | `Reach.java`, from class files | slugify, commons-lang, guava, jackson, jsoup, joda-time, commonmark, pdfbox | 17,550 of 23,086 | Generic types, any |

- **Rust** counts values that borrow and streams as mapped. `borrowed_rust.rs` holds a `Match` of regex with the
  text that it points into, and reads it after both were let go elsewhere. Reading ten crates took 11 seconds, most of it building what they need.
- **rustdoc's JSON is not settled.** Rust 1.97 gives it only when `RUSTC_BOOTSTRAP=1` is set, and it says which
  form it has, 57 there.
- **Go** took 2.3 seconds for ten packages.
- **numpy** makes 388 of its 602 functions while it loads, where a reader of its code does not see them. It is not in the count.
- **Java's class files** name the inputs of guava only. In commons-lang, jsoup, slugify and guava, those compiled for debugging,
  the names are there too. joda-time has them only in its source, which Maven also has.

### Calls through a helper, text in and out

`speed.py`, each helper written by hand:

| | First call, start included | Then |
|---|---|---|
| Go, built as a program in 0.2 s | 6 ms | 29 µs |
| Python | 20 ms | 36 µs |
| Java | 62 ms | 34 µs |

Loading alone took numpy 65 ms and requests 95 ms.

### Python packages in a program

`python_packages/try.lid` calls Pillow, numpy, beautifulsoup4, PyYAML, Jinja2, python-slugify, Markdown and python-dateutil. It writes and reads
a picture, sums an array, reads a page and a date, and fills in a template. It ran on 2026-12-26 with Python 3.13, with typings that Lidra wrote and nobody changed.

| | |
|---|---|
| Fetching the eight packages, on a fast line | 4 s |
| The first run, which reads the types of all eight | 15 s |
| Each run after that, typings kept | 2.2 s |
| 2,000 calls of `json.dumps` from a built program | 76 µs each |

requests fetched a page too, with `access Network`.

### Java packages in a program

`java_packages/try.lid` calls thirteen packages: jsoup, gson, commons-lang3, guava, commonmark, jackson-databind, snakeyaml, caffeine,
okio, sqlite-jdbc through `java.sql`, poi-ooxml, zxing and okhttp. It reads a page, writes a spreadsheet and a QR code, asks a
database and fetches a web page. It ran on 2026-12-26 with Java 21, with typings that Lidra wrote and nobody changed.

| | |
|---|---|
| The first run, which fetches the packages and reads their types | 23 to 34 s |
| Each run after that, typings kept | 5.6 s |
| `lidra check`, typings kept | 2.6 s |
| The built program | 1.6 s |
| 20,000 calls from a built program | 51 µs each |

- **okhttp** is written in Kotlin for several platforms, and its classes for Java are in `okhttp-jvm`.
- **sqlite-jdbc** is never imported: `java.sql` finds it.

### Functions given to Go and Rust

`glue_go.go` is built with `GOOS=wasip1 GOARCH=wasm go build -buildmode=c-shared -o t.wasm`, and `glue_rust.rs` with regex, Tokio and futures as a
`cdylib` for `wasm32-wasip1`. Node runs them with `glue_go.mjs` and `glue_rust.mjs`, on Go 1.27 and Rust 1.97.

| | Go | Rust |
|---|---|---|
| A library calls a function of the program | regexp, `slices.SortFunc`, `fs.WalkDir`, also from goroutines | regex, `sort_by_key` |
| That function fails | A panic that the glue catches; the library works on | The call is dropped, and the module started afresh: Rust for WebAssembly has no unwinding |
| That function calls the library | Works | Works, also with what was only lent |
| The library keeps the function | Works in a later call | |
| `async` | | Tokio's timers work inside the module |
| A call back | 0.21 µs | |

In the ten Go packages above, functions stand in the way of 43 functions, many of them options. In Go's own strings, bytes, regexp, sort, slices and path/filepath it is 41.

### Sealing

| | |
|---|---|
| semver, regex, rust_decimal, slug and image together | 18 s in Cargo, then 5.4 s. 1.6 MB of WebAssembly, 2.9 MB in the program |
| Go's slug | 0.3 s in Go, then 24 s with Clang's `-O1` in 16 parts on four cores, for 8.6 MB. Without optimising 6 s, for 19 MB |
| ureq and reqwest, which need the network | Compile, yet nothing there can connect. Go's `net` is the same: "Connection refused" |
| rusqlite with SQLite's C in it | Did not compile as set up here |

### Holding Python back

`python_access.py`: a hook that Python calls before it opens a file, starts a program or connects refused all of
these, also from the native parts of numpy and Pillow, and the network. Native code that asks the system itself would not be seen.

### Leftovers: C callbacks, generic Go, Kotlin's defaults, big lists

One Linux machine, Go 1.27, Java 21, 2026-12-26.

| File | Shows |
|---|---|
| `callbacks.py` | Which functions of a C header take a function: 44 of 291 in SQLite, 32 of 197 in expat, 75 of 783 in libuv, 7 of 540 in libarchive. 14, 29, 71 and 0 of them have no `void *` beside it |
| `count_generic.go` | Go's generic functions: `slices` 40 of 40, `maps` 10 of 10, `cmp` 3 of 3, `lo` 282 of 318 |
| `generic_go.go` | A record carried through `lo` and `slices` as a type of its own that holds its bytes: `Uniq`, `Chunk`, `GroupBy` and `MaxFunc` work with it |
| `kotlin_defaults.py` | Kotlin functions and constructors with default inputs in the class files of clikt, kotlin-stdlib, kotlinx-serialization, mordant, okhttp and okio: 530 |
| `KotlinNotes.java` | The names of inputs, and which have a default, read from `kotlin.Metadata` by hand, without a library of Kotlin's |
| `shared_list.c`, `shared_list.py` | 10 million numbers shared with numpy: 0.6 ms to map, and what Python writes does not reach the program. A result copied back: 45 ms. The same as JSON inside Python alone: 2 s out and 1 s in |

Lidra as it is today took about 6.5 s to give 2 million numbers to a Python function, and 0.6 s more to get them back. Making a Python `list` of
them from shared memory took 34 ms.
