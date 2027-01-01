---
title: Calling Lidra from other languages
summary: How lidra export turns a Lidra library into a package for C, JavaScript, Python, Java, Rust or Go, and how values, errors, bugs and access cross over.
---

A library written in Lidra can be used from another language. The command `lidra export` writes a package that looks like any other package of that language: an npm package, a wheel, a jar, a crate, a Go module, or a C header with a library. The people who use it need neither Lidra nor Clang.

Use it when one piece of logic has to serve programs in several languages, or when a program in another language should get a part whose reasons are written down and tested. This page teaches the whole path with one library, exported and called from JavaScript and C. [Exported packages, language by language](export-languages.md) gives the exact contents and types for each of the six languages, and [lidra export](../tool/export.md) is the command's own page.

:::note
`lidra export` works on Linux. On Windows the command stops with `lidra export does not work on Windows yet. It does on Linux.` On macOS it is untried. See [Systems](#systems).
:::

## A library to export

A library is a file with a `module` line and no `app`. Everything declared after the word `export` goes into the package, and nothing else does.

```lidra
module Prices "Work out what an order costs."
  rule never_negative "A total is never below zero."

export type Line {
  name: Text
  price: Decimal
  count: Int
}

export type Order {
  lines: List<Line>
  code: Option<Text>
}

export error NoSuchCode(code: Text) "No offer has the code {code}."

export fn total(order: Order) -> Decimal fails NoSuchCode
  keeps never_negative
{
  var full: Decimal = 0
  for line in order.lines { full += line.price * line.count }
  match order.code {
    None => full
    Some("TEN") => full * 0.9
    Some(code) => fail NoSuchCode(code)
  }
}
test never_negative: total(Order(lines: [], code: None)) == 0
test total(Order(
  lines: [Line(name: "Tea", price: 2.50, count: 3)],
  code: Some("TEN"),
)) == 6.75

export fn in_cents(amount: Int, rate: Int = 100) -> Int { amount * rate }
test in_cents(9) == 900

export fn keep_those(
  lines: List<Line>,
  pick: fn(line: Line) -> Bool,
) -> List<Line> { lines.filter(pick) }
```

The file exports two types, one error and three functions. `total` can fail with a listed error, `in_cents` has an input with a value to start from and can hit a bug when the product is too big for an `Int`, and `keep_those` takes a function. The rest of this page uses all three.

## Export it

Give `lidra export` the file and one of `c`, `js`, `python`, `java`, `rust` or `go`:

```console
$ lidra export prices.lid js
Wrote prices_js
Tried it in Node with 25 values of its types.
```

The command does three things.

1. It checks the file as `lidra build` does. A file that does not pass `lidra check` is not exported.
2. It writes the package into a folder beside the file, named after the module and the language: `prices_js`, `prices_c`, `prices_python` and so on.
3. It tries the package. Where the package's language is installed, the tool sends awkward values of every exported type through the package and back, and fails if one comes back different. Where the language is missing, the package is still written, and the output says `It was not tried, because Node is not installed here.`

For JavaScript the folder is ready for `npm publish`:

```text
prices_js/README.md
prices_js/index.d.ts
prices_js/index.js
prices_js/library.js
prices_js/library.wasm
prices_js/lidra.js
prices_js/node.js
prices_js/package.json
prices_js/wasm.js
```

Exporting to a second language adds a second folder and leaves the first alone:

```console
$ lidra export prices.lid c
Wrote prices_c
Tried it in C with 25 values of its types.
```

## Call it from JavaScript

The program below depends on the folder that was written. Its `package.json` holds `"dependencies": { "prices": "file:../prices_js" }`, and `npm install` puts the package in place.

```js
import { total, inCents, keepThose, NoSuchCode, LidraBug } from "prices";

const tea = { name: "Tea", price: "2.50", count: 3 };
const milk = { name: "Milk", price: "1000.50", count: 1 };

console.log(total({ lines: [tea], code: "TEN" }));
console.log(total({ lines: [tea] }));

try {
  total({ lines: [tea], code: "HALF" });
} catch (error) {
  if (error instanceof NoSuchCode) console.log(error.code, "|", error.message);
}

console.log(inCents({ amount: 9 }), inCents({ amount: 9, rate: 1000 }));

try {
  inCents({ amount: 2 ** 52, rate: 2 ** 20 });
} catch (error) {
  if (error instanceof LidraBug) console.log(error.message);
}

console.log(keepThose({ lines: [tea, milk], pick: (line) => line.count > 1 }));

try {
  total({ lines: [{ name: "Tea", price: 2.5, count: 3 }] });
} catch (error) {
  console.log(error.name, "|", error.message);
}
```

```console
$ node shop.js
6.75
7.5
HALF | No offer has the code HALF.
900 9000
prices.lid:34:59: amount * rate is too big for an Int
  module Prices: Work out what an order costs.
[ { name: 'Tea', price: '2.5', count: 3 } ]
TypeError | order.lines[0].price has to be text with a Decimal such as 2.50, and is 2.5
```

Each line of the output shows one rule of the boundary:

- A record is a plain object, and an `Option` field can be left out.
- A `Decimal` is text such as `"2.50"`, because a JavaScript `number` cannot hold one exactly. It is a number all the same, so `2.50` comes back as `2.5`.
- The listed error `NoSuchCode` is thrown as a class of its own, with its value `code` as a field and its words as the message.
- A function with two or more inputs takes them by name, in one object, and `rate` can be left out because it has a value to start from.
- A bug in the library is thrown as `LidraBug`. The JavaScript program goes on.
- `pick` is an ordinary JavaScript function.
- A value of the wrong kind is refused with JavaScript's own `TypeError` before any Lidra code runs.

## Call it from C

The C package is a header, a library to link in (`libprices.a`) and one to load (`libprices.so`):

```text
prices_c/prices.h
prices_c/linux-x64/libprices.a
prices_c/linux-x64/libprices.so
prices_c/linux-x64/made.txt
```

```c
#include "prices.h"
#include <stdio.h>

static bool more_than_one(void *with, prices_line line) {
  (void)with;
  return line.count > 1;
}

int main(void) {
  prices_line lines[] = {
    {prices_text_of("Tea"), prices_text_of("2.50"), 3},
    {prices_text_of("Milk"), prices_text_of("1000.50"), 1},
  };
  prices_text ten = prices_text_of("TEN");
  prices_order order = {{lines, 1}, &ten};

  prices_text *sum;
  prices_error *error = prices_total(order, &sum);
  if (!error) {
    printf("%s\n", sum->at);
    prices_free(sum);
  }

  prices_text half = prices_text_of("HALF");
  order.code = &half;
  error = prices_total(order, &sum);
  if (error && error->kind == PRICES_NO_SUCH_CODE) {
    printf("%s | %s\n", error->no_such_code.code.at, error->message);
  }
  prices_free(error);

  int64_t cents;
  error = prices_in_cents(INT64_MAX, 100, &cents);
  if (error && error->kind == PRICES_BUG) printf("%s\n", error->message);
  prices_free(error);

  prices_line_list *kept;
  error = prices_keep_those((prices_line_list){lines, 2}, more_than_one, NULL, &kept);
  if (!error) {
    printf("%d kept, the first is %s\n", (int)kept->count, kept->at[0].name.at);
    prices_free(kept);
  }
  return 0;
}
```

```console
$ clang -o call_c/shop call_c/shop.c -Iprices_c -Lprices_c/linux-x64 -l:libprices.a -lm -lpthread
$ ./call_c/shop
6.75
HALF | No offer has the code HALF.
prices.lid:34:59: amount * rate is too big for an Int
  module Prices: Work out what an order costs.
1 kept, the first is Tea
```

In C every function returns a `prices_error *`, which is `NULL` when the call worked. The result comes back through the last parameter. A result that is a pointer, and every error, lasts until you hand it to `prices_free`. What you give a call is copied, so your own values can change or go as soon as the call is over. GCC links the same library: the package is machine code, not C source.

## What a package holds

**Everything after `export`, and nothing else** (`CALLED-020`). A function, type, error or constant without `export` stays inside. An exported type that names others brings them along.

**Names follow the other language's style.** `keep_those` is `keepThose` in JavaScript and Java, `keep_those` in Python and Rust, `KeepThose` in Go and `prices_keep_those` in C. A name that the other language reserves gets an underscore after it.

**The reasons come along.** The documentation of each function holds the goal it serves, the rules it keeps and the errors it can give, in the words of the Lidra file (`CALLED-022`). This is the declaration of `total` in the TypeScript types of the package:

```js
/**
 * Work out what an order costs.
 * rule never_negative: A total is never below zero.
 * @returns a Decimal such as "2.50"
 * @throws {NoSuchCode} No offer has the code {code}.
 */
export function total(order: Order): string;
```

:::why
A package made by `lidra export` is often read by an agent working in the other language. The goal and the rules are what that agent needs in order to use a function as it was meant, so they are placed where its tools already look: doc comments, docstrings, Javadoc and `go doc`.
:::

## The package's name and version

Without further word the package has the module's name and the version 0.1.0. The [project file](../packages/project-file.md) can hold a `version`, and an `exports` line for each language with the package's name there:

```lidra
project Orders
  version 1.2.0
  exports c
  exports js "shop-orders"
```

An `exports` line is also a promise. With it, `lidra check` refuses whatever cannot be exported to that language, long before anybody runs `lidra export`, and says what each language gets:

```console
$ lidra check orders.lid
OK: 1 module, 3 functions, 0 tests
exports c: yes.
exports js: yes, for Node only, because save is given system.Files (orders.lid:5).
```

Each language has its own rules for names, and the check holds the line to them. A JavaScript name is small letters, digits and `-`, such as `shop-orders` or `@shop/orders`. A Java name has its group before it, such as `com.example:shop-orders`. A Go name is the place that Go gets the module from, such as `github.com/acme/shop-orders`. A name that the language has itself, such as `json` for Python, is refused.

## Values

Each value that crosses arrives equal, or the call fails (`CALLED-030`).

- **Everything is copied**, in and out. What the caller changes after a call does not change what the library had, and the other way round.
- **A value of the wrong kind** is the caller's own error before any Lidra code runs: `TypeError` in JavaScript and Python, `NullPointerException` or `IllegalArgumentException` in Java.
- **A number that does not fit** is refused in the same way. An `Int` that a JavaScript `number` cannot hold exactly is a `RangeError`, in either direction.
- **A type with a rule** is checked again as a value crosses, because another language can build a value without going through the rule. The call then fails with that rule's error before the function runs (`CALLED-031`).
- **An input with a value to start from** can be left out in JavaScript and Python. Java gets two forms of the function, with all such inputs or with none. Rust takes `None` and Go takes `nil` for "use the start value". C has no such form, so a C caller gives the value.

The table of every type in every language is on [Exported packages, language by language](export-languages.md#how-each-type-appears).

## Errors and bugs

Lidra keeps two things apart: an error, which a function lists after `fails` and its caller must deal with, and a bug, which should never happen (see [Errors](../guide/errors.md#bugs-what-should-never-happen)). Both cross the boundary in the other language's own way, and neither ends the caller's program.

| Language | A listed error | A bug in the library |
| --- | --- | --- |
| JavaScript, Python | Thrown, a class for each error | Thrown, as `LidraBug` |
| Java | A checked exception, so the compiler makes the caller handle it | `LidraBug`, unchecked |
| Rust | `Result`. Several errors of one function are an `enum` for that function, with exactly those | A panic |
| Go | An `error`, found with `errors.As` | A panic |
| C | The result of the call, `NULL` when it worked | The same, of the kind `PRICES_BUG` |

An error has its values as fields and its words as the message. A bug has the words that a Lidra program would have ended with: the place in the Lidra file, what went wrong, and the goal of the code.

After a call that ended with an error, a bug or an exception of the caller's own, the next call works as if it had not been, and the memory of the call has been given back (`CALLED-043`, `CALLED-044`).

:::why
A bug uses the language's way for bugs, not its way for errors, because Lidra lists no bugs. If every call could return "a bug happened", every caller would have to write code for a case that should not exist.
:::

## Access

A Lidra function reaches files, the network or the clock only through an [access](../guide/access.md) that it was handed. An exported function is no exception: it asks its caller.

```lidra
module Orders "Keep the orders of a shop."

export error Missing(name: Text) "There is no order {name}."

export fn save(
  name: Text,
  lines: List<Text>,
  files: system.Files,
) fails FileError { try files.write_text(name, text: lines.join("\n")) }

export fn load(name: Text, files: system.Files) -> List<Text>
  fails Missing, FileError
{
  match files.read_text(name) {
    text => text.lines()
    NoSuchFile => fail Missing(name)
    FileError(name: path, why) => fail FileError(name: path, why)
  }
}

export fn count(lines: List<Text>) -> Int { lines.count }
```

The package brings a type for each access that its functions ask for. The caller hands over all of it or a limited part, as a Lidra program would:

```js
import { mkdirSync } from "node:fs";
import { save, load, count, Files, FileError, Missing } from "shop-orders";

mkdirSync("shop", { recursive: true });
const files = Files.inside("shop");

await save({ name: "one.txt", lines: ["Tea", "Milk"], files });
console.log(await load({ name: "one.txt", files }));
console.log(count(["Tea", "Milk"]));

try {
  await load({ name: "two.txt", files });
} catch (error) {
  if (error instanceof Missing) console.log(error.message);
}

try {
  await load({ name: "../keep.js", files });
} catch (error) {
  if (error instanceof FileError) console.log(error.why);
}
```

```console
$ node keep.js
[ 'Tea', 'Milk' ]
2
There is no order two.txt.
it is outside the folder shop
```

The last line is the point: `Files.inside("shop")` holds the library to that folder, and the library's attempt to leave it is an error, not a file read.

| Access | Whole | Limited |
| --- | --- | --- |
| `system.Files` | `Files.all` | `Files.inside(folder)`, `Files.ofApp(name)` |
| `system.Network` | `Network.all` | `Network.only(address)` |
| `system.Programs` | `Programs.all` | `Programs.only(name)` |
| `system.Clock`, `system.Random`, `system.Settings`, `system.Terminal` | `Clock.all` and so on | None |

The table gives the JavaScript spelling. C spells them `orders_files_all()` and `orders_files_inside("shop")`, Python `Files.all` and `Files.inside("shop")`. A limit can be narrowed again: `Files.all.inside(".").inside("shop")`.

**In JavaScript such a function gives a promise**, and Node carries on with other work until it is kept. `save` and `load` above are awaited. `count` is given no access and answers at once. In the other languages a call waits, and in Python the other threads go on meanwhile.

**Access decides what the JavaScript package is made of.** A library in which nothing can wait or reach outside becomes one WebAssembly file that runs in Node and in browsers. As soon as one exported function is given access, the package is a native add-on for Node only. `lidra check` says which, and names the function that decides, as in the output under [The package's name and version](#the-packages-name-and-version). The package's `README.md` repeats it: `It is not for browsers, because save is given Files.`

A call that is handed the network needs libcurl on the machine. Without it the call fails with a bug that says so (`CALLED-055`).

## Giving Lidra a function

An input such as `pick: fn(line: Line) -> Bool` takes a function of the caller's language: an arrow function, a lambda, a closure, or in C a function pointer with a `void *` that is handed back to it.

- **It runs on the thread that made the call**, one call at a time, even when tasks inside the library ask for it at once. Nobody needs locks.
- **What it throws ends the call** and comes out of it as the very same exception, or the same panic in Rust and Go.
- **It may call the library again** while it runs.
- **The library cannot keep it** after the call. A function as a result, or one that the library stores, cannot be exported.

In JavaScript the function has to answer at once. An `async` function is refused, since the library cannot wait for a promise.

## Libraries that come along

A Lidra library may itself use libraries of other languages. They go into the package, so that people install one thing.

| Your library uses | In the package | The caller's machine needs |
| --- | --- | --- |
| C, Rust or Go, sealed | A part of the package's own native library or WebAssembly file | Nothing |
| C with `unsafe` | The same, as it is | Nothing |
| JavaScript, Python or Java | A helper, with the packages that it uses | Node, Python or Java |
| C, Rust or Go that cannot be sealed | A helper | Nothing |
| The system's own copy of a C library | Refused: `lidra export` says which import it is | |

Sealed, helper and `unsafe` are the three places a library can run, described in [Where a library runs](where-libraries-run.md). This library uses the npm package `slugify`:

```lidra
module Shop "Name the pages of a shop."

import slugify from js "slugify"

export fn slug(title: Text) -> Text fails JSError { try slugify(title) }

export fn shout(title: Text) -> Text { title.uppercase() }
```

Its project file asks for a JavaScript and a Python package:

```lidra
project Shop
  version 1.2.0
  needs node 22.24
  exports js "shop-names"
  exports python
  js "slugify" 1.6.9
```

```console
$ lidra check shop.lid
OK: 1 module, 2 functions, 0 tests
exports js: yes, for Node only, because slug uses slugify, which runs in Node (shop.lid:5).
exports python: yes.
```

A function that can reach a helper is treated like one that is given access: in JavaScript it gives a promise, and the package is an add-on for Node.

```js
import { slug, shout } from "shop-names";

console.log(shout("Green tea"));
console.log(await slug("Green tea, 100 g"));
```

```console
$ node names.js
GREEN TEA
Green-tea-100-g
```

How a library inside a package behaves:

- **A helper starts at the first call that needs it** and ends with the caller's program. Its files are inside the package. The first call unpacks them once into the user's cache folder.
- **The runtime is the machine's own.** Where Node, Python or Java is missing, the call fails with the import's error, such as `JSError`, which says what to install.
- **A crash of a library inside is an error of the call**, such as `CError`. The caller's program goes on, and the next call starts the library anew.
- **Its names are hidden**, so two packages in one program can each bring their own copy of the same library.

The package's documentation says what each library that came along may reach, and which runtime it needs: `It uses slugify for JavaScript, which may reach nothing outside it. The machine that runs it needs Node.`

## What cannot be exported

A package holds data and functions over data. `lidra export` names the function and what is in the way, and says what to write instead:

```lidra
module Open "Try what cannot cross."

export fn how_many<T>(items: List<T>) -> Int { items.count }
```

```console
$ lidra export open.lid c
open.lid:3:20: how_many cannot be exported, because its T is left open
  export fn how_many<T>(items: List<T>) -> Int { items.count }
                     ^
  instead: a function for each type that is wanted
  module Open: Try what cannot cross.
```

| In an exported function | The message says | Write instead |
| --- | --- | --- |
| A type left open, `fn how_many<T>` | `its T is left open` | A function for each type that is wanted |
| An input that is lent, `shared total: Int` | `its total is lent` | An input, and the new value as the result |
| A function as the result | `a function is not data` | Data, such as a record or a list |
| A `Queue`, a `Locked`, or a value held from another library | `a Queue<Int> is not data` | Data |
| `Option` within `Option`, or an `Option` of `Json` | `cannot say which of the two holds nothing` | A type with cases |
| A `system.Screen` or a `View` | `a system.Screen belongs to a program` | A program of its own |
| A call to `Network.serve` | `which has no end` | A program of its own |
| A file with an `app` | `an app cannot be exported` | A module with its types and functions, which the app imports |
| A file that exports nothing | `this file exports nothing, so there is nothing for another language` | `export fn ...` |

Two limits belong to one language each, and stop only the export to that language:

| Language | Cannot take | Write instead |
| --- | --- | --- |
| Python | A list, a map or a set as a key of a `Map` or a value in a `Set` | A list of records, each with the key and its value |
| Java | `Bytes` as a key of a `Map` or a value in a `Set` | A list |

```console
$ lidra export pykey.lid python
pykey.lid:3:11: tally cannot go to Python, because a key of a Map<List<Int>, Int> cannot be a list, a map or a set there
  export fn tally(of: Map<List<Int>, Int>) -> Int { of.count }
            ^
  instead: a list of records, each with the key and its value
  module Pykey: Try what cannot cross.
```

## How a call runs

```text
Your code --> wrapper in your language --copies the values in--> Lidra function
                         ^                                            |
                         +---------copies the result out--------------+
```

- **Each call stands alone.** Several threads can call the same library at the same time, and each gets what it would get alone (`CALLED-070`).
- **Deep calls have room.** Lidra allows 10,000 calls inside each other. Outside WebAssembly, a function that can go that deep runs on a thread that the library keeps for it, however little room the calling thread has (`CALLED-071`).
- **The library leaves its host alone.** It changes no signal, folder or setting of the caller's program, and starts nothing before the first call (`CALLED-072`).
- **Several Lidra libraries work in one program.** Each has names of its own.

### How fast a call is

These figures come from the project's trials on one Linux machine, for a call with a small order. A µs is a millionth of a second.

| From | One call |
| --- | --- |
| C | About 1 µs |
| Rust, Go, Java | About 1 µs |
| JavaScript | About 5 µs, or 70 µs where it gives a promise |
| Python | About 8 µs |
| A function that can go deep | About 25 µs, for the thread it runs on |

The cost is the copying of values in and out. A function called a million times in a loop is better exported as one function that takes the whole list.

## Systems

- **`lidra export` runs on Linux with glibc.** On a Linux with musl, such as Alpine, and on Windows it stops, says so and writes nothing. On macOS it is untried.
- **A native package holds the systems it was made on.** Each system's library is in a folder such as `linux-x64`. Running `lidra export` on another system over the same folder adds that system's library and keeps the ones that are there. If one of them was made from another version of the library, the output names it and says to run the export there again.
- **A JavaScript package of WebAssembly runs everywhere**: one file serves every system and browsers.
- **On Linux a native package needs a C library at least as new** as that of the machine it was made on.

:::planned
Not in Lidra 0.2.0: building a native package for a system other than the machine's own, an `app` whose actions another language calls, and a function as a result. Today you run `lidra export` once on each system, and export a module of types and functions.
:::

## See also

- [Exported packages, language by language](export-languages.md): the contents, types and calls for each of the six languages
- [lidra export](../tool/export.md): the command
- [The project file](../packages/project-file.md): the `version` and `exports` lines
- [Using libraries from other languages](overview.md): the other direction, Lidra calling them
- [Where a library runs](where-libraries-run.md): sealed, helper and `unsafe`
- [Access: what a program can reach](../guide/access.md)
