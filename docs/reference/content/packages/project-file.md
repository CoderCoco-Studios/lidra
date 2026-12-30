---
title: The project file
summary: Every line that project.lid can hold, the lock file packages.lock beside it, and what lidra build and lidra check do with the builds line.
---

`project.lid` is the one file that says what a program is outside its own code: which packages it uses and at which versions, which runtimes it needs, what it is built as, what it is exported as, who it is as an app, and what it publishes. It stands in the folder of the program, beside the `.lid` files, and it is written in the same plain layout as they are.

You seldom write it from nothing. `lidra add`, `lidra remove`, `lidra update` and `lidra publish --withdraw` change it for you, and `lidra check` puts it into Lidra's layout. You do write the lines that are decisions: `builds`, `exports`, `version`, `app`, `publishes` and `scripts`.

:::planned
Lidra 0.2.0 reads the same lines from a file named `packages.lid`, whose first line is `packages for Name`. It does not read `project.lid`. Its `builds` line takes only `page`, `wasm`, `linux`, `mac` and `windows`, and is held by `lidra check` alone: `lidra build` makes a program for this computer unless a flag says otherwise. Everything else on this page is as 0.2.0 does it.
:::

## A whole file

```lidra
project Shop
  app "com.example.shop" 1.2.0
    name "Corner Shop"
    icon "shop.png"
  publishes "ben/shop" 1.2.0
    license "MIT"
    module Extras
    withdrawn 1.1.0 "It named two pages alike."
  needs lidra 0.2
  version 1.2.0
  needs node 22.13
  needs python 3.12 exactly
  builds linux, windows, page
  exports js "shop-names"
  exports python
  lidra "ann/colors" 1.2.0
  js "better-sqlite3" 11.8.1
    scripts "It fetches SQLite's native part."
  js "slugify" 1.6.6
  python "numpy" 2.2.1
  java "org.jsoup:jsoup" 1.18.3
  rust "image" 0.25.5
    features "png", "jpeg"
  go "github.com/gosimple/slug" 1.15.0
  c "openssl" from system
  c "sqlite3" 3.45.1 from "https://www.sqlite.org/2024/sqlite-amalgamation-3450100.zip"
```

Few programs have all of it. A program that uses one JavaScript package has three lines:

```lidra
project Blog
  needs node 22.24
  js "slugify" 1.6.9
```

A program that uses no package and is built for this computer needs no project file.

## Grammar

The file is read line by line. A line is words with spaces between them, and text in quotes is one word. A line never runs on to the next. There are no comments: where a reason belongs, the line has a place for it in quotes.

```grammar
File       = "project" Name { Line } .
Line       = App | Publishes | NeedsLidra | Version | Needs | Builds | Exports | Package .

App        = "app" Text Whole [ "name" Text ] [ "icon" Text ] .
Publishes  = "publishes" Text Whole { "license" Text | "module" Name | "withdrawn" Whole Text } .
NeedsLidra = "needs" "lidra" Numbers .
Version    = "version" Exact .
Needs      = "needs" ( "node" | "python" | "java" ) Numbers [ "exactly" ] .
Builds     = "builds" Kind { "," Kind } .
Kind       = "native" | "linux" | "mac" | "windows" | "page" | "wasm" | "android" .
Exports    = "exports" Language [ Text ] .
Language   = "c" | "js" | "python" | "java" | "rust" | "go" .

Package    = Other | System | Lidra .
Other      = Language Text Exact [ "from" Text ] [ Features ] [ Scripts ] .
System     = "c" Text "from" "system" .
Lidra      = "lidra" Text Whole [ "from" Text ] [ Scripts ] .
Features   = "features" Text { "," Text } .
Scripts    = "scripts" Text .

Whole      = digits "." digits "." digits .
Numbers    = digits [ "." digits [ "." digits ] ] .
Exact      = a version as its registry writes it, such as 1.6.6 or 2.0.0-beta.1 .
```

`Name` is a name that starts with a capital letter, and `Text` is text in quotes. Each line stands on its own line of the file. The lines `name`, `icon`, `license`, `module`, `withdrawn`, `features` and `scripts` each stand on a line of their own under the line that they belong to.

### Layout

`lidra check` rewrites the file in one layout and says so with `Put project.lid in Lidra's layout.` You can write the lines in any order and with any indentation, and the file ends up like this:

1. `project` and the name.
2. `app`, with `name` and `icon` under it.
3. `publishes`, with `license`, each `module` and each `withdrawn` under it.
4. `needs lidra`.
5. `version`.
6. The `needs` lines for runtimes, by name.
7. `builds`, as one line.
8. The `exports` lines, by language.
9. The packages: those in Lidra first, then JavaScript, Python, Java, Rust, Go and C, each group by name, with `features` and `scripts` under their package.

Lines under the first are indented by two spaces, and lines under another line by four. The name of a Lidra package is written in small letters.

A line that the file cannot hold stops the check with the place and what was expected:

```console
$ lidra check shop.lid
project.lid:2:3: cobol is no language that Lidra calls. It calls js, python, java, rust, go, c
    cobol "slugify" 1.6.6
    ^
```

## project

```lidra
project Shop
```

The first line names the program: the module whose `main` or `app` is the program, or the module that a library is named after. Every other line of the file is about that program. A file with another first line is refused: `this file starts with project and the name of the program`.

## app

```lidra
project Todo
  app "com.example.todo" 1.2.0
    name "To-do"
    icon "todo.png"
```

Who the program is when it is handed out as an app. An [app for Android](../platforms/android.md) needs it, and `lidra build` asks for it by name when it is missing.

| Part | Form | Meaning |
|---|---|---|
| identity | text of two or more words of small letters and digits with dots between them | the name by which a system tells this app from every other, and keeps its data |
| version | three numbers, each below 1000 | the version that the system and a store show |
| `name` | text | the name under the icon. Without it, the program's name. |
| `icon` | the path of a PNG picture | the icon: square, and at least 1024 points wide |

A file holds one `app` line. `name` and `icon` are refused anywhere but under it: `name stands under the line of the app`.

## publishes

```lidra
project Colors
  publishes "ann/colors" 1.2.0
    license "MIT"
    module Palettes
    withdrawn 1.1.0 "It loses the last color."
```

Says that this folder is a [package written in Lidra](lidra-packages.md), under which name, and at which version. [Publishing a package](publishing.md) walks through it.

| Part | Form | Meaning |
|---|---|---|
| name | text, `owner/repository` or `owner/repository/folder` | where the package lives on GitHub. Capital letters are read as small ones. |
| version | three numbers | the version that `lidra publish` publishes next |
| `license` | text | the name of the license, such as `"MIT"`. `lidra publish` refuses a package without one. |
| `module` | a module's name | one more module that the package offers, beside the one that the first line names. One line for each. |
| `withdrawn` | three numbers and text | a published version that should no longer be used, and why. Written by `lidra publish --withdraw`. |

A file holds one `publishes` line. The three lines under it are refused without it: `license stands under the line with publishes`.

## needs lidra

```lidra
project Colors
  needs lidra 0.2
```

The oldest version of Lidra that reads this code: one, two or three numbers. A package says with it which Lidra the programs that use it must have. Without the line, any version will do.

## version

```lidra
project Orders
  version 1.2.0
```

The version of the program itself, of three numbers or more parts, as in `1.2.0` or `1.2.0-beta.1`. It is the version of every package that [`lidra export`](../interop/export.md#the-packages-name-and-version) writes. Without the line that version is `0.1.0`. A file holds one.

A package in Lidra takes its version from `publishes`, and an app from `app`. `version` is for what is exported.

## needs

```lidra
project Blog
  needs node 22.24
  needs python 3.12 exactly
```

A runtime that has to be on the machine where the program runs, and its lowest version.

| Runtime | Needed by | Installed from |
|---|---|---|
| `node` | every `js` package, and `node:` modules | nodejs.org |
| `python` | every `python` package | python.org |
| `java` | every `java` package | a JDK |

The version is one, two or three numbers. `lidra add` writes the line the first time a language needs it, with the version that is installed where you run it. A program that imports from a language whose runtime has no line is refused:

```text
slugify needs Node, and project.lid has no line for it
  try: needs node 22.24
```

**Lowest, not only.** When the machine has an older runtime than the line says, the program warns and starts all the same:

```console
$ lidra run blog.lid
warning: Blog needs Node 30.1 or newer, and found 22.24.0. It starts anyway.
packages-in-lidra
```

**`exactly`** after the version turns that into a refusal, and holds as many numbers as you wrote. `needs node 22 exactly` takes every Node 22.

```console
$ lidra run blog.lid
Blog needs exactly Node 30.1, and found 22.24.0.
Install it from nodejs.org.
```

A built program checks the same when it starts, and `lidra build` says what travels with it:

```console
$ lidra build blog.lid
Built blog
Another machine needs Node 22.24 or newer, and the folder blog.js beside the program.
```

Go, Rust and C packages are compiled into the program and need no runtime, so they have no `needs` line.

## builds

```lidra
project Todo
  app "com.example.todo" 1.2.0
  builds linux, windows, page, android
```

What `lidra build` makes of the program, as a list with commas between its words.

| Word | `lidra build` makes | `lidra check` refuses |
|---|---|---|
| `native` | a program for the computer that it runs on | nothing more |
| `linux`, `mac`, `windows` | the same, on a computer with that system | what is not there on a [system](../platforms/systems.md) in the list |
| `page` | a folder with a [web page](../platforms/browser.md), such as `todo_page` | what cannot run in a browser, and a program without a `Screen` |
| `wasm` | one [`.wasm` file](../platforms/webassembly.md) for the command line, such as `todo.wasm` | what cannot run there, such as starting other programs |
| `android` | an [app for Android](../platforms/android.md) | what cannot run on a phone, and a file with no `app` line |

**Default.** With no `builds` line, the file is read as if it said `builds native`.

**One of `native` and a system.** A system's name says where the program has to work, and `native` says only "here". Both in one line is refused: `linux says more than native, so the line has only one of them`. A word that stands twice is refused too.

**The line belongs to the program that the first line names.** Another `.lid` file in the same folder is built for this computer, whatever the line says.

### What lidra build does

`lidra build shop.lid` makes everything in the line, one after another, and puts the results beside the program.

- **All or nothing.** Every part is made before the first file is put in its place. When one part cannot be made, the command says why, writes nothing, and ends with a failure.
- **Other systems are left for their own computers.** A program for Windows is built on Windows. On Linux, a line `builds linux, mac, windows` makes the Linux program and ends with what remains:

  ```text
  Built shop
  Still to be built: mac and windows. Run lidra build shop.lid there.
  ```

- **Nothing for this computer is an error.** When the line names only other systems, there is nothing to make:

  ```text
  project.lid lists only mac and windows, and this is linux, so there is nothing to build here.
    try: lidra build shop.lid --native
  ```

- **A flag replaces the line for one build.** `--native`, `--page`, `--wasm` and `--android` each make that one thing and nothing else. The word need not be in the line.
- **`--sign` and `--debug`** make only the program for this computer.
- **`android` asks for the `app` line**, and for an app that lists the phone among its layers. Without the `app` line:

  ```text
  An app that is handed out needs an identity of its own, which never changes, and a version.
    try: in project.lid beside the program, under project Shop, the line app "com.example.shop" 1.0.0
  ```

### What lidra check does

`lidra check` reads the line as a promise and holds the code to it, so a mistake shows when it is written and not when somebody builds on another computer. A program that prints to the terminal cannot be a page:

```text
a web page shows a Screen, and this program has none
  try: lidra build shop.lid --wasm
```

For every program, with or without the line, the check ends by saying where it could run:

```console
$ lidra check shop.lid
OK: 1 goal, 1 function, 0 tests
native: yes. page: no, it has no Screen. wasm: yes.
```

:::planned
`lidra run` does not read the `builds` line. The design is that with only `page` in the line, an app that lists no layer opens in the browser, unless `--on` or `LIDRA_ON` names another place.
:::

## exports

```lidra
project Orders
  version 1.2.0
  exports c
  exports js "shop-orders"
```

A language that the program is a package for, and optionally the package's name there. One line for each language: `c`, `js`, `python`, `java`, `rust` or `go`. Without a name the package is named after the module.

The line does two things. `lidra export` takes the name and the `version` from the file. And `lidra check` refuses, on every check, whatever cannot be exported to that language, and says what each language gets:

```console
$ lidra check orders.lid
OK: 1 goal, 3 functions, 0 tests
exports c: yes.
exports js: yes, for Node only, because save is given Files (orders.lid:7).
```

The name follows the rules of the language's own registry, and one that breaks them is refused on the line. [Calling Lidra from other languages](../interop/export.md#the-packages-name-and-version) lists them. `lidra export` works without the line as well. The line is there for the name and for the early check.

## Packages of other languages

```lidra
project Shop
  js "slugify" 1.6.6
  python "numpy" 2.2.1
  java "org.jsoup:jsoup" 1.18.3
  rust "slug" 0.1.6
  go "github.com/gosimple/slug" 1.15.0
```

One line for each package: the language, the name that the language's own registry uses, and one exact version.

| Language | Registry | Name |
|---|---|---|
| `js` | npm | `"slugify"`, `"@scope/name"` |
| `python` | PyPI | `"numpy"` |
| `java` | Maven Central | `"group:artifact"` |
| `rust` | crates.io | `"slug"` |
| `go` | the Go module proxy | the module's path |
| `c` | none | a name of your choosing, and `from` |

**The version is exact.** There are no ranges: `^1.6`, `~1.6` and `1.x` are refused with `expected an exact version, such as 1.6.6, but found ^1.6`. The version changes when you run `lidra update` and at no other time.

**An import names no version.** The code says `import slugify from js "slugify" for Blog`, and the file says which slugify. An import of a package that the file does not list is refused, and so is a line that nothing imports:

```text
blog.lid:5:1: slugify is not in project.lid
  try: lidra add js slugify
```

```text
nothing imports slugify
  try: lidra remove js slugify
```

**Standard modules need no line.** `node:path`, and the modules that come with Python, Go and Java, are part of their runtime.

**One line for each name.** A second line for the same package is refused: `there is already a line for slugify`.

### from

```lidra
project Shop
  js "shout" 1.0.0 from "shout"
  c "sqlite3" 3.45.1 from "https://www.sqlite.org/2024/sqlite-amalgamation-3450100.zip"
  c "openssl" from system
```

`from` and text says where a package is when it is not in a registry.

| Form | Meaning |
|---|---|
| `from "folder"` | a folder, relative to the project file. For a JavaScript package that is not published, and for C source of your own. |
| `from "https://..."` | for C: an archive of source, fetched over `https` |
| `from system` | for C only, and without a version: a library that is already installed on the machine |

C has no registry, so every `c` line has a `from`. [C](../interop/c.md) says how each of the three is found and built.

### features

```lidra
project Shop
  rust "image" 0.25.5
    features "png", "jpeg"
```

Optional parts of a Rust or Python package, which Python calls extras. Names in quotes with commas between them, under the package's line. Under any other line it is refused: `features stands under the line of a Rust or Python package`.

### scripts

```lidra
project Shop
  js "better-sqlite3" 11.8.1
    scripts "It fetches SQLite's native part."
```

Lets the package above run its install scripts, and says why. Without the line no package runs anything while it is installed. The reason is not optional: `scripts does not say why`. [What a package can do](security.md#install-scripts) explains what the line lets in.

## Packages written in Lidra

```lidra
project Paint
  lidra "ann/colors" 1.2.0
  lidra "ann/draft" 0.3.0 from "../draft"
```

| Part | Form | Meaning |
|---|---|---|
| name | `"owner/repository"` or `"owner/repository/folder"` | the package's place on GitHub. Capital letters are read as small ones. |
| version | three numbers | the version, which is the tag `v1.2.0` of that repository |
| `from` | a folder, or an `https` address of a Git repository | another place to take it from |

A name without an owner has to say where it is, since there is nowhere to look it up:

```text
colors has no owner before it, as in ann/colors, so its line says where it is: from and a folder or an address
```

With `from` and a folder, the package is read from that folder as it is at this moment, and the version on the line has to be the one that the package's own project file gives. This is how you work on a package and a program that uses it side by side. See [Packages written in Lidra](lidra-packages.md).

## The lock file

`packages.lock` stands beside `project.lid`. The project file says which versions you asked for. The lock file says exactly what those versions were when they were fetched, with a fingerprint of each, and it holds the packages that yours bring along.

Lidra writes it. You never edit it, and you commit it together with the project file. With both in the repository, every machine builds the same program from the same bytes.

```text
js "slugify" 1.6.9 "sha512-vZ7rfeehZui7wQs438JXBckYLkIIdfHOXsaVEUMyS5fHo1483l1bMdo0EDSWYclY0yZKFOipDy4KHuKs6ssvdg=="
lidra "ann/colors" 2.0.1 "1:fe30dac5370ac7be28d39ea9f4c0edb43b91a7da477a041663a0a18e905bc597"
```

One line for each package that is installed, whether the project file lists it or another package needs it:

| Language | A line holds |
|---|---|
| `js` | name, version, npm's own `sha512-` fingerprint. Then, where they apply: `in` and the place of a copy nested in another package, `needs` and each package it needs, and `os`, `cpu` and `libc` for a package made for one system. A package from a folder has a fingerprint that starts with `lidra-`. |
| `python` | name, version, the fingerprints of its files, its `features`, what it `needs`, and `when` it applies |
| `java` | name, version, a `sha256:` fingerprint, and what it `needs` |
| `rust` | name, version, the registry's fingerprint, and what it `needs` |
| `go` | name, version, and the two fingerprints that Go keeps for a module |
| `c` | name, version, a `sha256-` fingerprint of the archive, and `sealed` when Lidra built it [sealed](security.md#sealed-libraries) |
| `lidra` | name, version, and a fingerprint of the form `1:` and a SHA-256 over the names and contents of its files as Git holds them. The number before the colon names the way it was worked out. |

A package that comes `from` a folder of Lidra code has no line, because the folder is read fresh each time.

**Every fetch is checked against the lock.** A package that arrives with another fingerprint is not used:

```text
slugify 1.6.9 is not what it was when packages.lock was written, so it is not used.
```

**When it changes.** `lidra add`, `lidra remove` and `lidra update` rewrite it. `lidra check`, `lidra run`, `lidra test` and `lidra build` fetch what is missing from the machine's cache, check it against the lock, and add a line only for a package that the project file lists and the lock does not hold yet.

## The commands that write the file

| Command | Change |
|---|---|
| `lidra add js slugify` | adds the line with the newest version, the `needs` line if it is the first of its runtime, and the lock's lines |
| `lidra add js slugify 1.6.6` | the same with this version |
| `lidra add rust image features png jpeg` | the line with `features` under it |
| `lidra add c sqlite3 3.45.1 from "https://..."` | a C line with its source |
| `lidra add lidra ann/colors` | a line for a package in Lidra |
| `lidra remove js slugify` | takes the line and its lock lines away |
| `lidra update js slugify` | puts the newest version on the line, and checks the program again |
| `lidra publish --withdraw 1.1.0 "why"` | adds a `withdrawn` line under `publishes` |

[lidra add, remove, update and find](../tool/packages.md) describes each command in full.

## See also

- [Packages](overview.md)
- [Packages written in Lidra](lidra-packages.md)
- [Publishing a package](publishing.md)
- [What a package can do](security.md)
- [lidra build](../tool/build.md)
- [lidra add, remove, update and find](../tool/packages.md)
