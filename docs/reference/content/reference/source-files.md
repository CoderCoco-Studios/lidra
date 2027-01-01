---
title: Source files
summary: The kinds of Lidra file, the order of a file's parts, the module or app line, and imports and exports in full.
---

A Lidra program is made of source files. This page defines the kinds of file, what each must start with, how files find each other, and how names pass between them with `import` and `export`.

## Kinds of file

| File | Holds | Starts with |
| --- | --- | --- |
| `shop.lid` | A program file: one module or one app | `module` or `app` |
| `shop.tests.lid` | A tests file: the long tests of `shop.lid`, and what they need | `tests for Shop` |
| `typings/slugify.js.types.lid` | A typings file: what a library of another language offers | `typings for js "slugify"` |
| The project file | The packages the program uses, and what it builds | See [The project file](../packages/project-file.md) |

```grammar
SourceFile  = ProgramFile | TestsFile | TypingsFile .
ProgramFile = ( ModuleLine | AppLine ) { ImportDecl } { Declaration } .
```

`AppLine` is defined in [Apps, actions and views](apps-and-views.md), `Declaration` in [Declarations](declarations.md) and `TestsFile` in [Test declarations](tests.md). The grammar of a typings file is given in [Typings files](../interop/typings.md).

Every Lidra file is UTF-8 text with the ending `.lid`. The tool decides the kind of a file from its name: a name that ends in `.tests.lid` is a tests file, a name that ends in `.types.lid` is a typings file, and any other `.lid` file is a program file.

## Program files

A program file has three parts, in this order:

1. One `module` line, or one `app` line, with the goal of the file. The file's rules and choices stand under it, and an app's `state` lines after those.
2. The imports.
3. The declarations, in any order.

```lidra
module Orders "Keep what a customer ordered."

export type Payment = Cash | Card(last4: Text)

export type Order {
  buyer: Text
  payment: Payment
}

export const vat = 0.2

export fn total(order: Order) -> Decimal {
  if order.buyer == "" { 0 } else { 1 + vat }
}
test total(Order(buyer: "Ann", payment: Cash)) == 1.2

fn rounded(amount: Decimal) -> Decimal { amount + 0 }
test rounded(1.4) == 1.4
```

Static rules:

- A file starts with its `module` or `app` line, and has only one (`LANG-002`).
- A `goal` with a name is refused anywhere in a file, and so is a `rule` or `choice` that does not stand under the `module` or `app` line or on a declaration.
- Imports stand between the `module` or `app` line and the first declaration. An import anywhere else is refused (`STR-003`).
- `var` is not a declaration of a file. A value that changes lives in one function, or in the state of an app (`LANG-051`).
- Declarations may stand in any order. A function, type, error or `const` can be used above the line that declares it (`LANG-005`).

```console
$ lidra check no_goal.lid
no_goal.lid:1:1: NoGoal says neither what it is for nor which module it is in
  module NoGoal
  ^
  try: module NoGoal "What it is for."
```

```console
$ lidra check import_late.lid
import_late.lid:5:1: imports come straight after the module or app line
  import total from Orders
  ^
  module ImportLate: Show an import in the wrong place.
```

:::why
The fixed order means that the first lines of any file answer the same three questions in the same place: what the file is for, what it is called, and what it depends on. A reader who opens a file cold never has to search for them.
:::

## The module line

```grammar
ModuleLine = "module" upper_name [ "in" upper_name ] [ plain_text ] newline { Reason } .
```

The first name is the name of the module. The text is its goal: what this file exists for. The name after `in` is a larger module or app that this one is part of. `Reason` is a rule or a choice, defined in [Intent declarations](intent.md#rules-and-choices).

| Line | The file's goal |
| --- | --- |
| `module Shop "Sell tea."` | Its own |
| `module Receipts in Shop "Print what was paid."` | Its own, which serves the goal of `Shop` |
| `module Prices in Shop` | That of `Shop` |

Static rules:

- The module's name starts with a capital (`LANG-004`).
- The line has a text, a name after `in`, or both (`LANG-010`).
- The name after `in` is the module or app of a file in the same folder (`STR-020`). See [Modules in a larger one](intent.md#modules-in-a-larger-one).
- The file declares something, or another module is written `in` it (`LANG-011`).
- The file is named after its module (`STR-002`). The file's name is the module's name in small letters, with `_` before each capital after the first, and the ending `.lid`:

| Module | File |
| --- | --- |
| `Orders` | `orders.lid` |
| `WordCount` | `word_count.lid` |

```console
$ lidra check costs.lid
costs.lid:1:8: this file holds Prices, so its name should be prices.lid
  module Prices "Know what things cost."
         ^
  module Prices: Know what things cost.
```

A module is a set of declarations with no state of its own. It has no value at run time, and its name is used only after `from` in an import.

### The app line

A file may hold an app in place of a module. An `app` line has the same form, may name the places the app runs on after `on`, and its `state` lines follow its rules and choices:

```lidra
app Counter "Count what comes in."
  state count: Int = 0
```

The rules of this page apply to an app's file as they do to a module's, with two additions: a program has at most one app, and nothing can be imported from the file that holds it (`STR-040`). [Apps, actions and views](apps-and-views.md) defines `AppLine`, `state` and `action`.

```console
$ lidra check from_app.lid
from_app.lid:3:1: Counter is an app, and nothing is imported from an app
  import double from Counter
  ^
  module FromApp: Show an import from the file of an app.
from_app.lid:5:20: there is no function called double
  fn four() -> Int { double(2) }
                     ^
  module FromApp: Show an import from the file of an app.
```

## Programs

A program is the file that the tool is given, together with every file which that file imports, directly or through other files (`STR-001`). `lidra check shop.lid` reads, lays out and checks all of them.

An import of the module `Orders` is looked for in `orders.lid`, in the folder of the importing file. Modules of one program therefore share one folder. A module from somewhere else is a package: see [Packages written in Lidra](../packages/lidra-packages.md).

Static rules:

- The files of one program hold at most one function named `main` (`STR-011`). `main` is where the program starts. See [The main function](declarations.md#the-main-function).
- The files of one program hold at most one app (`STR-040`).
- Files do not import each other in a circle, and a file does not import itself (`STR-010`).

A program without `main` is a library of modules. `lidra check` and `lidra test` work on it, and `lidra run` refuses it:

```console
$ lidra run no_main.lid
no_main.lid:1:1: there is no main to run
  module NoMain "Show a file that cannot be run."
  ^
  try: fn main(terminal: system.Terminal) { ... }
  module NoMain: Show a file that cannot be run.
```

## Exports

The word `export` is part of `Declaration`, which is defined in [Declarations](declarations.md).

Every declaration is private to its file unless it starts with `export`. An exported declaration can be imported by another file.

Static rules:

- `export` stands before a function, a view, a type, an error or a `const` (`STR-005`).
- An action is not exported: it belongs to its app.
- A test is not exported.
- An import is not exported. A file that needs a name imports it from the file that declares it. There is no way to pass on an imported name.

```console
$ lidra check export_test.lid
export_test.lid:3:1: a test is not something another file can use, so it is not exported
  export test 1 + 1 == 2
  ^
  module ExportTest: Show an export of a test.
```

Exporting a type exports all of it. A file that imports a choice type can use its cases, and a file that imports a record can read its fields and make one, without importing those names separately (`STR-006`).

There is no visibility between private and exported, and no export of a whole module.

## Imports

```grammar
ImportDecl   = "import" ImportedName { "," ImportedName } "from" ImportSource newline .
ImportedName = name [ "as" name ] .
ImportSource = upper_name
             | "file" plain_text
             | "tests" upper_name
             | LibraryImport .
```

An import makes names that another file declares usable in this file. What follows `from` says where the names come from:

| After `from` | The names come from |
| --- | --- |
| `Orders` | The module `Orders`, in `orders.lid` beside this file |
| `file "logo.png"` | A file that is packed into the program |
| `js "slugify"` | A library of another language, or a Lidra package |
| `tests Orders` | The tests file of `Orders`. Only in a tests file |

The reader tells a module from a language by the first letter: a name that starts with a capital is a module.

```lidra
import Order, Payment, total as order_total, vat from Orders
import stamp from file "stamp.svg"

fn line(order: Order) -> Text {
  match order.payment {
    Cash => "{order.buyer} paid {order_total(order)} in cash, VAT {vat}"
    Card(last4) => "{order.buyer} paid by card {last4}"
  }
}
test line(Order(buyer: "Ann", payment: Cash)) == "Ann paid 1.2 in cash, VAT 0.2"

fn main(terminal: system.Terminal) {
  const paid: Payment = Card("4242")
  terminal.print(line(Order(buyer: "Bo", payment: paid)))
  terminal.print("The stamp is {stamp.bytes.count} bytes.")
}
```

```console
$ lidra run receipts.lid
Bo paid by card 4242
The stamp is 97 bytes.
```

### Static rules for every import

- Each name is declared in the source and is exported there (`STR-004`).
- With `as`, the name is known in this file by the new name only (`STR-007`). The new name starts with the same kind of letter as the original: a type stays a capitalized name, a function a small one.
- A name is imported once. A name that is imported cannot also be declared in the file, and two imports cannot give the same name. The checker suggests `as` (`STR-008`).
- Something in the file uses each imported name (`STR-009`).
- A name of the standard library needs no import. See [The standard library's names](names-and-scopes.md#the-standard-librarys-names).

```console
$ lidra check private.lid
private.lid:3:8: Orders keeps rounded to itself. Put export before it there
  import rounded from Orders
         ^
  module Private: Show an import of a name that is not exported.
private.lid:5:23: there is no function called rounded
  fn one() -> Decimal { rounded(1.4) }
                        ^
  module Private: Show an import of a name that is not exported.
```

```console
$ lidra check unused.lid
unused.lid:3:8: nothing in this file uses total
  import total from Orders
         ^
  module Unused: Show an import that nothing uses.
```

```console
$ lidra check twice.lid
twice.lid:5:4: total is already imported on line 3
  fn total() -> Int { 1 }
     ^
  try: import total as another_name from Orders
  module Twice: Show a name imported and declared.
```

:::why
An unused import is refused, and not only warned about, so that the imports of a file are an exact list of what it depends on. The tool uses that list to decide which tests a change can affect.
:::

### Importing from a module

The module after `from` is found as [Programs](#programs) describes. A file that is not there is refused:

```console
$ lidra check missing.lid
missing.lid:3:19: there is no file billing.lid beside this one
  import total from Billing
                    ^
  module Missing: Show an import from a file that is not there.
```

A case of a choice type is used through its type. The cases of `Payment` are usable in a file only if that file imports `Payment`, even where a value of the type arrives through an imported record (`STR-006`):

```console
$ lidra check cases.lid
cases.lid:7:5: this is a case of Payment, which this file does not import
      Cash => true
      ^
  try: import Payment from Orders
  module Cases: Show a case of a type that is not imported.
cases.lid:8:5: this is a case of Payment, which this file does not import
      Card(_) => false
      ^
  try: import Payment from Orders
  module Cases: Show a case of a type that is not imported.
```

Two files that import each other are refused, with the files of the circle named:

```console
$ lidra check pong.lid
pong.lid:3:1: files cannot import each other in a circle: Pong, Ping, Pong
  import ping from Ping
  ^
  module Pong: Show two files that import each other.
...
```

### Importing a packed file

`import name from file "path"` packs a file into the built program and gives it a name. The name is a value of the type `PackedFile`: it can be handed to an element that shows an image, plays a sound or sets a font, and its `bytes` are the content of the file.

Static rules:

- The path is a `plain_text`, relative to the folder of the importing file. It names a file inside that folder or a folder under it. A path that leads outside is refused.
- The file exists when the program is checked.
- The file's ending is one of `png`, `jpg`, `jpeg`, `gif`, `webp`, `svg`, `ttf`, `otf`, `woff2`, `mp4`, `webm`, `mp3`, `wav`, `ogg`, `vtt`, `wgsl`, `lottie` and `riv`.
- Each name starts with a small letter. Several names in one import all name the same file.

[Looks](../screens/looks.md) and [Video and sound](../screens/media.md) show packed files in use.

### Importing from a library or a package

```grammar
LibraryImport = lower_name plain_text [ "module" plain_text ] .
```

The `lower_name` is the language: `js`, `python`, `java`, `rust`, `go` or `c` for a library of that language, and `lidra` for a package written in Lidra. The `plain_text` is the name the library has in its own registry. `module` is read for `python` and `lidra` only, and names one module of the package. The import serves the goal of its file, so it names none.

```lidra
import slugify from js "slugify"
  access none
```

Static rules:

- The language is one that Lidra calls.
- The import names no goal. A `for` after the library's name is refused (`IMP-049`).
- The package is listed in the project file. An import of a package that was never added is refused, with the command that adds it (`IMP-041`).
- An import names no version. The project file holds the version of each package.

```console
$ lidra check library.lid
library.lid:3:1: slugify is not in project.lid
  import slugify from js "slugify"
  ^
  try: lidra add js slugify
  module Library: Show an import of a package that was never added.
```

```console
$ lidra check language.lid
language.lid:3:21: cobol is no language that Lidra calls. It calls js, python, java, rust, go, c
  import slugify from cobol "slugify"
                      ^
  module Language: Show an import from a language Lidra does not call.
```

### Lines under an import

```grammar
LibraryClause = "access" AccessList
              | "unsafe" plain_text
              | "together"
              | "error" ( name | plain_text ) "as" upper_name
              | "rule" lower_name plain_text
              | "test" "real" plain_text
              | DeviceLine .
AccessList    = "none" | "everything" plain_text | upper_name { "," upper_name } .
```

An import from a library or a package may be followed by lines that say what the library is allowed and how the program treats it. Each line stands on a line of its own and starts with a space or a tab. This is the one place where indentation is part of the syntax: a line that starts in the first column is a declaration of the file.

| Line | Says |
| --- | --- |
| `access none` | The library reaches nothing outside the program |
| `access Files, Network` | The library may reach these kinds of access: `system.Files`, `system.Programs`, `system.Network`, `Browser` |
| `access everything "why"` | The library is not limited. The reason is required |
| `unsafe "why"` | The library runs directly in the program, and is not sealed off from it. The reason is required |
| `together` | The library may run several calls at once. Without it, calls take turns |
| `error name as Name` | One of the library's errors, and the program's error for it |
| `rule name "why"` | A rule that the program relies on the library to keep. It needs a test, like any rule |
| `test real "why"` | Tests may call the library itself, for this reason |
| `device "name" "why"` | A device that a view of a Lidra package may use |

Static rules:

- An import of a Lidra package takes only `access`, `unsafe`, `device`, `rule` and `test real`. A package is called like the program's own code, so `together` and `error` do not apply.
- `device` stands only under the import of a Lidra package or under an `import view`.
- Two imports of one library say the same about `access` and `unsafe` (`IMP-015`).
- The standard layout puts the lines in the order `access` or `unsafe`, `error`, `rule`, `test real` (`IMP-009`).

These lines are part of the security model of Lidra, not of its syntax alone. [Access, crashes and unsafe](../interop/access-and-safety.md) defines what each one permits, and [What a package can do](../packages/security.md) does the same for packages.

### Importing a view drawn by JavaScript

A declaration that starts with `import view` declares a view whose drawing is done by a JavaScript file. It is a declaration, not an import: it stands among the declarations and can be exported. [Apps, actions and views](apps-and-views.md) defines `ImportViewDecl`, and [Views drawn by JavaScript](../screens/javascript-views.md) explains it.

## Tests files

Short tests stand in the program file, beside the code they test. Long tests, and the mocks they use, stand in a tests file: `shop.tests.lid` beside `shop.lid`.

The tests file of `tea.lid`, which declares `price`:

```lidra
tests for Tea

test fn two_teas() -> Decimal { price(2, count: 2) }

test {
  const paid = two_teas()
  paid == 4
}
```

```console
$ lidra test tea.lid
OK: 1 module, 2 functions, 2 tests (2 run)
```

Static rules:

- A tests file starts with `tests for` and the name of the module or app of the file beside it.
- It is checked and run with its program file, never alone. The tool refuses a command that is given the tests file:

```console
$ lidra check tea.tests.lid
tea.tests.lid holds the tests of tea.lid, which are run with it: lidra check tea.lid
```

- It can use every name of its program file, exported or not, and every name that file imports. It declares no name that its program file already has.
- Its own imports name Lidra modules, or `tests Name` for something that another tests file exports. It does not import from a library: what its program imports is there already.
- It holds tests and what they need: `test`, `speed`, `mock`, `test fn`, `fn`, `type`, `error` and `const`. It has no reasons, and no `main`.
- Only a `mock` or a `test fn` is exported from a tests file.

[Test declarations](tests.md) defines the grammar of a tests file. [Tests files and long tests](../testing/tests-files.md) shows how to use one.

## Typings files

A typings file says what a library of another language takes and gives back, in Lidra's types. It starts with `typings for`, the language and the library's name, and holds declarations without bodies:

```text
typings for js "slugify"

fn slugify(string: Text, options { lower: Bool, strict: Bool }) -> Text
```

The tool writes typings files and keeps them in a folder named `typings` beside the program, one file for each library, named `<library>.<language>.types.lid` (`IMP-012`). You read them, and correct a line where the tool could not be sure. Their syntax has forms that a program file does not have, such as a type that the program holds only by a handle and the function that frees it. [Typings files](../interop/typings.md) is their reference.

## Files beside your code

The tool reads and writes other files in the folder of a program. None of them is Lidra source that you write by hand from nothing.

| File or folder | What it is | Written by |
| --- | --- | --- |
| The project file | The packages of every language with their versions, and what the program builds. See [The project file](../packages/project-file.md) | `lidra add`, and you |
| `typings/` | Typings files, as above | `lidra check`, and you |
| `recordings/` | What a real service answered, kept for tests. See [Recordings and saved results](../testing/recordings.md) | `lidra record` |
| `saved/` | Results that tests compare against | `lidra test --save` |
| `.lidra/` | The tool's own notes: which tests passed, and the last timings. Not part of the program, and not kept in version control | The tool |

[Environment variables and files](../tool/environment.md) lists every file the tool touches.

## See also

- [Files, modules and imports](../guide/files-and-modules.md): the guide to this page
- [Intent declarations](intent.md)
- [Names and scopes](names-and-scopes.md)
- [Declarations](declarations.md)
- [Test declarations](tests.md)
- [Using libraries from other languages](../interop/overview.md)
