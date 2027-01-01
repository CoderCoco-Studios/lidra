---
title: JavaScript
summary: How a Lidra program adds, imports and calls npm packages, Node's own modules and JavaScript files of your own: classes, promises, access, Node versions.
---

Any package on npm works in a Lidra program as it is published, and so do Node's own modules. The library runs in the Node that is installed on the machine, in a helper process beside the program. Its types are read from its TypeScript declarations.

This page is the whole of JavaScript in one place. It assumes [Using libraries from other languages](overview.md), which explains the model that all languages share.

## Adding a package

```console
$ lidra add js semver
Fetching semver 7.8.6
Added semver 7.8.6.
```

`lidra add js name` takes the newest version from npm. A version after the name takes that one: `lidra add js slugify 1.6.5`. The command writes two lines into the project file, if they are not there yet:

```text
project Cart
  needs node 22.24
  js "semver" 7.8.6
```

- `js "semver" 7.8.6` is the package at an exact version. The lock file holds its checksum, and those of the packages it depends on.
- `needs node 22.24` is the Node that the program needs. `lidra add` writes the version of the Node on this machine. See [Node versions](#node-versions).

A name that npm does not have is refused: `npm has no package called no-such-package-zzzz-lidra.`

A package that runs a script of its own when it is installed does not get to run it, unless its line in the project file says `scripts` and a reason. See [The project file](../packages/project-file.md) and [What a package can do](../packages/security.md).

Packages are kept in Lidra's cache folder, once for the whole machine, not in a `node_modules` folder beside the program.

## Importing and calling

```lidra
import slugify from js "slugify"

fn address(title: Text) -> Text fails JSError {
  try slugify(title, lower: true, strict: true)
}
```

An import names something that the package exports:

| The package exports | Import | Call |
| --- | --- | --- |
| A function | `import chunk from js "lodash"` | `chunk(array: prices, size: 2)` |
| Its default export, a function | `import slugify from js "slugify"` | `slugify(title)` |
| A class | `import SemVer from js "semver"` | `SemVer(version: "1.2.3")` |
| A type with only values | `import Person from js "./values.js"` | `Person(first_name: "Ann")`, an ordinary record |

- **Names are written Lidra's way.** `readFileSync` is `read_file_sync`, and `dropWhile` is `drop_while`. A class keeps its capital letter.
- **The default export is used** where it has the name that the import asks for, or the package's own name.
- **An options object is written as named inputs.** JavaScript's `slugify(title, { lower: true })` is `slugify(title, lower: true)`.
- **Every call can fail with `JSError`**, so it stands after `try` or in a `match`. See [Errors](#errors).

`lidra guide js semver` lists what a package offers before you import anything.

### Generic functions and functions as inputs

`lodash` has no types of its own. The tool finds the community's, in `@types/lodash`:

```lidra
import drop_while, chunk, sort_by_size from js "lodash"

fn dear(prices: List<Int>) -> List<Int> fails JSError {
  try drop_while(
    array: prices,
    predicate: fn(price) { price < 10 },
  )
}

fn run(terminal: system.Terminal) fails JSError {
  const left = try dear([4, 8, 12, 3, 20])
  terminal.print(left.map(fn(price) { "{price}" }).join(" "))
  const pairs = try chunk(array: left, size: 2)
  terminal.print("{pairs.count} rows")
  const names = try sort_by_size(
    collection: ["kettle", "tea", "milk"],
    by: fn(name) { name.characters.count },
  )
  terminal.print(names.join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test cheap_first: dear([4, 12, 3]) == [12, 3]
```

```console
$ lidra add js lodash
Fetching lodash 4.18.1
Added lodash 4.18.1.
$ lidra run prices.lid
12 3 20
2 rows
tea milk kettle
```

The typings file after `lidra check`, with one line added by hand:

```lidra
typings for js "lodash" by "@types/lodash 4.17.28"

fn drop_while<T>(array: List<T>, predicate: fn(T) -> Any) -> List<T>

fn sort_by_size "sortBy"(collection: List<Text>, by: fn(Text) -> Int) -> List<Text>
  own "sortBy also takes one function that gives the value to sort by."

fn chunk<T>(array: List<T>, size: Int) -> List<List<T>>
```

- `drop_while<T>` keeps TypeScript's generic type: a list of `Int` in gives a list of `Int` out.
- `predicate` is a function of the program that lodash calls for each price. See [Classes and callbacks](classes-and-callbacks.md#functions-a-library-calls-back).
- `sortBy` has many forms in lodash's types. The tool writes the first form that fits a call. For another one, give it a name of your own and the library's name in quotes, as `sort_by_size "sortBy"` does. See [Typings files](typings.md#several-forms-of-one-function).

## A class

```lidra
module Cart "Say which version of a package comes next."
  rule minor "The next minor version of 1.2.3 is 1.3.0."

import SemVer from js "semver"
  access none

fn next(text: Text) -> Text fails JSError {
  const version = try SemVer(version: text)
  const after = try version.inc(release: "minor")
  try after.format()
}

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try next("1.2.3"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test minor: next("1.2.3") == "1.3.0"
```

```console
$ lidra check cart.lid
Fetching @types/semver, if there is one
Wrote typings/semver.js.types.lid
OK: 1 module, 3 functions, 1 test (1 run)
Needs Node 22.24, for semver
Node here cannot refuse the network, so nothing holds semver back from it. Node 25 can
native: yes. page: no, it has no Screen. wasm: no, Lidra could not compile its libraries (cart.lid:4).
$ lidra run cart.lid
1.3.0
```

`SemVer(version: text)` is JavaScript's `new SemVer(text)`. The object stays in Node, and `version` is a handle to it. `version.inc(...)` and `after.format()` call its methods. A field of an object is read like a function: `version.major()`.

The typings that `lidra check` wrote:

```lidra
typings for js "semver" by "@types/semver 7.8.0"

type SemVer

fn SemVer(version: Text) -> SemVer
fn SemVer.format() -> Text
fn SemVer.inc(
  release: "major" or "premajor" or "minor" or "preminor" or "patch" or "prepatch" or "prerelease" or "release"
) -> SemVer
```

`release` takes one of eight texts. A text written in a call is checked against them before the program runs (`JS-004`):

```console
$ lidra check cart.lid
cart.lid:9:42: release is "major" or "premajor" or "minor" or "preminor" or "patch" or "prepatch" or "prerelease" or "release", not "tiny"
    const after = try version.inc(release: "tiny")
                                           ^
  its shape: fn SemVer.inc( release: "major" or "premajor" or "minor" or "preminor" or "patch" or "prepatch" or "prerelease" or "release" ) -> SemVer
  module Cart: Say which version of a package comes next.
```

[Classes and callbacks](classes-and-callbacks.md) covers held objects, `freed by` and static members.

## Node's own modules

A module of Node itself is imported with its `node:` name. It needs no `lidra add`, only the `needs node` line in the project file.

```lidra
module Names "Name a file without its folder."
  rule short "Only the last part is left."

import basename from js "node:path"

fn name_of(path: Text) -> Text fails JSError { try basename(path) }

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try name_of("photos/cat.png"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test short: name_of("photos/cat.png") == "cat.png"
```

```console
$ lidra run names.lid
cat.png
```

Lidra's standard library covers files, the network and time, with access that the checker tracks. Prefer it over `node:fs` and `node:http`. See the [Standard library overview](../library/index.md).

## A JavaScript file of your own

Some things are easier to write in JavaScript, such as a class that extends a library's. Put them in a file beside the program. This is `steps.js`:

```js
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

The import starts with `./`, as JavaScript's own does, because a package can have a name such as `decimal.js`:

```lidra
module Releases "Name each release of a package."
  rule named "A release is named by its version."

import release from js "./steps.js"
  access none

fn name_of(text: Text) -> Text fails JSError {
  const made = try release(text)
  try made.label()
}

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try name_of("1.2.3"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test named: name_of("1.2.3") == "Release 1.2.3"
```

```console
$ lidra run releases.lid
Release 1.2.3
```

- **It can use** the packages that the project file lists, and other files of the program's folder. A package that such a file uses counts as imported (`IMP-047`).
- **Its types** come from a file `steps.d.ts` beside it, where there is one. Types in its `/** @param */` comments are read too, as guesses:

  ```lidra
  typings for js "./steps.js"

  type Release

  fn release(text: Text) -> Release
    guess

  fn Release.label() -> Text
    guess
  ```

- **It is read anew** each time the program runs. What it says now counts.
- **It goes where packages go**: `lidra build` copies it into the folder beside the built program.

The checker refuses an import that is not written as a file:

| Written | Message |
| --- | --- |
| `from js "./other.js"`, which is not there | `there is no file ./other.js beside this one` |
| `from js "steps.js"` | `try: from js "./steps.js", since steps.js is a file beside this one` |
| `from js "../steps.js"` | `../steps.js is outside the program's folder` |

## How TypeScript types are read

Types come from the package's TypeScript declarations, or from its `@types` package (`JS-001`). The tool turns each TypeScript type into a typings line:

| TypeScript | In the typings |
| --- | --- |
| `string`, `boolean`, `bigint` | `Text`, `Bool`, `Int` |
| `number` | `Int` for an input where the program gives one, otherwise `Float`. A result is `Float` |
| `T \| undefined`, `T \| null`, `x?: T` | The type itself for an input that the program always gives, otherwise `Option<T>` |
| `T[]`, `Set<T>` | `List<T>` |
| `Record<string, T>`, `Map<string, T>` | `Map<Text, T>` |
| `Promise<T>` | `T`. The call waits |
| `Uint8Array`, `Buffer` | `Bytes` |
| `Date` | `Time` |
| An object with only values | A record with the name it has there |
| A class, or an object with functions | A held `type` |
| An object of options | `options { lower: Bool }`. Each is named at the call |
| One of several types, `string \| Buffer` | The one that the program gives (`JS-003`) |
| One of several texts, `"asc" \| "desc"` | `"asc" or "desc"` |
| `...words: string[]` | `each words: List<Text>`. The call gives one list |
| A generic type, `T` | The same: `fn chunk<T>(array: List<T>, size: Int) -> List<List<T>>` |
| `(item: T) => unknown` | `fn(T) -> Any` |
| `any`, `unknown`, or a result of several kinds | `Any`, or a guess from the code |

A package with no types at all still works. The tool reads its code, marks what it works out as `guess`, and writes `Any` for the rest. [Typings files](typings.md#libraries-with-no-types) walks through such a package.

[How types cross over](types.md#into-javascript) shows what each Lidra value becomes at run time, and the limits of JavaScript's one number type.

## Promises

A call that gives back a promise waits for it. Nothing in the Lidra program says `await`: the typings line of `Promise<string>` is `-> Text`, and the call gives the text (`JS-011`).

```js
/** Answers after a second, as a supplier's server would. */
export function priceOf(item) {
  return new Promise((done) => setTimeout(() => done(`${item}: 4.50`), 1000))
}

export function each(items, ask) { return items.map((item) => ask(item)) }
```

```lidra
module Prices "Ask a supplier what things cost."

import price_of, each from js "./supplier.js"

fn run(terminal: system.Terminal, clock: system.Clock) fails JSError {
  const start = clock.now()
  terminal.print(try price_of("tea"))
  const all = try ["milk", "cups", "kettle"].map_together(fn(item) {
    try price_of(item)
  })
  terminal.print(all.join(", "))
  terminal.print("{(clock.now() - start).whole_seconds()} seconds")

  match each(
    items: ["tea"],
    ask: fn(item) { try price_of(item) },
  ) {
    JSError(said) => terminal.print(said)
    answers => terminal.print(answers.join(", "))
  }
}

fn main(terminal: system.Terminal, clock: system.Clock) exits 1 {
  match run(terminal, clock) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run prices.lid
tea: 4.50
milk: 4.50, cups: 4.50, kettle: 4.50
2 seconds
price_of gives its answer later, and a function given to a library cannot wait for that
```

- **While one call waits, others carry on.** The three calls in `map_together` wait at the same time, so four one-second calls took two seconds. JavaScript works on several calls together by itself, so a JavaScript import needs no `together` line. See [Doing things at once](../guide/at-once.md).
- **A function given to a library cannot wait.** JavaScript expects a function to return at once. The last call hands `each` a function that calls `price_of`, and that inner call fails.
- **Timers and connections carry on between calls.** While no call is running, Node keeps doing its own work (`JS-013`). It cannot call a function of the program then. See [Classes and callbacks](classes-and-callbacks.md#a-function-that-the-library-keeps).

## Access

A JavaScript library reaches nothing outside its own packages unless its import says so. Node runs with its permission mode on (`JS-020`).

```lidra
import read_file_sync from js "node:fs"
  access Files
```

| Line | Allows |
| --- | --- |
| None, or `access none` | Reading the program's packages, and nothing else |
| `access Files`, `access Programs` | That |
| `access Network` | The network, where Node can refuse it at all |
| `access Browser` | The library runs on the page and not in Node |
| `access everything "reason"` | All, native code included |

A library that tries more fails with a `JSError` that names the line to add (`JS-021`):

```text
node:fs may not reach files here. Its import needs: access Files
```

A package with a native part, such as a database driver, needs `access everything`, because Node cannot limit native code.

Three limits apply:

- This guards against accidents. Node says of its permission mode that it does not stop malicious code.
- Node 22 cannot refuse the network. `lidra check` says so for each import that does not list `system.Network`, as in the output above. Node 25 can.
- One Node serves every JavaScript import, so what one import may do, the others can do too. `lidra intent` shows the sum: `js together may reach: system.Files`.

[Access, crashes and unsafe](access-and-safety.md) has the full account. A JavaScript import cannot be `unsafe`.

## Errors

A thrown error becomes a `JSError`, with the error's class as `name`, its `code` where it has one, its message as `said` and its stack as `trace`. A value that is thrown without being an error object keeps its text as `said`.

```lidra
match reserve(item: "kettles", amount: 5) {
  JSError(library, name, code, said) => terminal.print(
    "{library} | {name} | {code} | {said}",
  )
  done => terminal.print(done)
}
```

```text
./stock.js | RangeError | E_SOLD_OUT | only 3 kettles left
```

An `error` line under the import turns one of the library's errors into one of the program's, matched by name or code: `error E_SOLD_OUT as SoldOut`. [Access, crashes and unsafe](access-and-safety.md#the-errors) shows the whole program.

If Node ends during a call, the call fails with `JSError` (`Node stopped with exit code 3 while ./stock.js ran shut_down`), the next call gets a fresh Node, and objects from before fail with the name `LibraryRestarted`.

What a library prints with `console.log` goes to standard error, not into the program's output.

## Node versions

The project file says which Node the program needs:

| Line | Means |
| --- | --- |
| `needs node 22.24` | The lowest version it needs |
| `needs node 22.24 exactly` | Only that version will do. A later patch of it, such as 22.24.1, counts |

`lidra build` says what another machine needs:

```console
$ lidra build addresses.lid
Built addresses
Another machine needs Node 22.24 or newer, and the folder addresses.js beside the program.
```

The built program checks the version before `main` begins, and only if it can reach a call to a JavaScript library:

| On the machine | The program |
| --- | --- |
| No Node | Does not start: `Addresses needs Node 22.24 or newer, and found none.` and `Install it from nodejs.org.` |
| An older Node | Starts, with a warning: `warning: Addresses needs Node 30.0 or newer, and found 22.24.0. It starts anyway.` |
| Another version than `exactly` names | Does not start: `Addresses needs exactly Node 22.13, and found 22.24.0.` |
| Several Nodes on the path | Uses the first that fits |
| A Node too old for its permission mode | Starts, with a warning that its libraries may reach anything |

The folder `addresses.js` holds the packages and the helper. Copy it with the program.

## How it runs

- **One Node serves all JavaScript imports of a program** (`JS-010`), because one library's objects are often given to another.
- **It starts in the background as `main` begins**, loads the imported libraries, and ends with the program. `main` does not wait for it. A program that can reach no call to a JavaScript library never looks for Node.
- **A call is a message to the helper.** It costs tens of microseconds, which matters in a loop that runs a million times and not otherwise. See [Where a library runs](where-libraries-run.md).
- **TypeScript is needed only to check.** The tool fetches TypeScript's compiler once to read types. A built program runs without it (`JS-005`).

In a web page, a JavaScript library runs in the browser, and in a `.wasm` file it is compiled into the program. See [JavaScript libraries in pages and .wasm files](../platforms/javascript-in-wasm.md). A view can also be drawn by JavaScript: see [Views drawn by JavaScript](../screens/javascript-views.md).

## What cannot be called

| In JavaScript | What happens | What to do |
| --- | --- | --- |
| A static member of a class, `Shelf.empty()` | The tool writes no line for it | A line of your own with the whole name: `fn empty_shelf "Shelf.empty"() -> Shelf`, with `own` |
| A second form of an overloaded function | `lidra check` shows `another form:` with a line to copy | Give the form a name of its own in the typings |
| A function that must be given a `bigint` | It gets a `number`, and most such functions refuse that | A small JavaScript file that converts |
| A function that takes a function which takes a function | The checker refuses the typings line | A small JavaScript file |
| A function given to a library that must wait for a promise | The inner call fails | Do the waiting in JavaScript, or call the functions one after the other from Lidra |
| A function that a library calls from a timer or an event, with no call running | The library gets an error | Keep one call running in a task for as long as the program listens |
| A stream, or values that arrive piece by piece | Read to the end, as one `Bytes` or one list | A small JavaScript file that gives the data in parts |
| A value that a `number` cannot hold exactly | The call fails | Hand over a `Text` |
| A subclass of a library's class | Lidra has no classes | A JavaScript file beside the program |

In each case the way out is the same: a few lines of JavaScript in a file beside the program, which give the function a form that Lidra can call.

:::planned
Bun and Deno in place of Node, and sharing big lists with JavaScript without copying, are not in Lidra 0.2.0. A list crosses to Node as a message.
:::

## See also

- [Using libraries from other languages](overview.md)
- [Typings files](typings.md)
- [Classes and callbacks](classes-and-callbacks.md)
- [How types cross over](types.md#into-javascript)
- [JavaScript libraries in pages and .wasm files](../platforms/javascript-in-wasm.md)
- [Python](python.md), the next page
