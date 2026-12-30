---
title: lidra add, remove, update and find
summary: Reference for the commands that manage a program's packages, of other languages and of Lidra, in the project file.
---

Four commands manage the packages that a program uses. `lidra add` and `lidra remove` put a package into the project file and take it out, `lidra update` lists and takes newer versions, and `lidra find` searches for packages written in Lidra.

These commands take no Lidra file. They work on the folder they are started in, and on [the project file](../packages/project-file.md) of that folder, `project.lid`.

:::planned
Lidra 0.2.0 reads and writes the project file under the name `packages.lid`. The output of the 0.2.0 tool on this page therefore says `packages.lid` where it names the file.
:::

## Synopsis

```console
$ lidra add <language> <name> [<version>]
$ lidra add <language> <name> from <folder>
$ lidra add rust|python <name> features <feature>...
$ lidra add c <name> from system
$ lidra add c <name> <version> from <address or folder>
$ lidra add lidra <owner>/<repository> [<version>] [from <folder or address>]
$ lidra remove <language> <name>
$ lidra update
$ lidra update <language> <name>
$ lidra find <words>...
```

`<language>` is one of `js`, `python`, `java`, `rust`, `go`, `c` and `lidra`.

## Description

A program names each package it uses in the project file, with an exact version. The package commands are the way to change those lines: they ask the language's own registry for versions, fetch the package and what it needs into Lidra's cache folder, and write the project file and the lock file together, so that the two never disagree. You can also edit the project file by hand. `lidra check` then fetches what is missing.

Adding a package does not make the program use it. An `import` does that, and `lidra check` treats a package that nothing imports as a problem:

```console
$ lidra check blog.lid
packages.lid:3:3: nothing imports slugify
    js "slugify" 1.6.9
    ^
  try: lidra remove js slugify
```

In a folder with no project file, `lidra add` writes one, named for the one program of the folder. If the folder holds no program or several, write the first line yourself.

[Packages](../packages/overview.md) explains how packages work, and [Using libraries from other languages](../interop/overview.md) how a program calls them.

### lidra add

`lidra add <language> <name>` asks the registry of that language for the newest version, fetches it with the packages it needs, and adds a line to the project file. A version after the name asks for that one.

| Language | Asked through | The name is |
| --- | --- | --- |
| `js` | npm | The package's name on npm, such as `slugify` or `@scope/name` |
| `python` | uv, or pip where uv is not installed | The package's name on PyPI |
| `java` | Maven | Group and artifact, with a colon: `org.apache.commons:commons-lang3` |
| `rust` | Cargo | The crate's name on crates.io |
| `go` | The `go` tool | The module's path, such as `github.com/google/uuid` |
| `c` | Nothing: C has no registry | The library's name, which is the name of its header |
| `lidra` | Git | Owner and repository on GitHub: `ann/colors` |

The language's own tool must be installed for its packages: Node with npm, Python, a JDK with Maven, Cargo, Go, or Git. A command that misses one says which, and how to get it.

Forms that go beyond a name and a version:

| Form | Meaning |
| --- | --- |
| `lidra add js name from ../folder` | A package in a folder, for one that is not published. The version is read from the folder. Also for `python`, `java`, `rust` and `go` |
| `lidra add rust name features more` | A Rust or Python package with optional parts, which Python calls extras. Several names may follow |
| `lidra add c name from system` | A C library that is installed on this machine, with its header. Its version is the one the system has |
| `lidra add c name 1.2 from address` | A C library from its source: an https address or a folder. C has no registry, so the version must be given |
| `lidra add lidra ann/colors` | A package written in Lidra, from `github.com/ann/colors`, in its newest version |
| `lidra add lidra ann/colors 1.2.0` | That version. A version of a package written in Lidra has three numbers |
| `lidra add lidra ann/colors from ../colors` | The same from a folder, or with an address from another Git host |

The first package of a language that needs a runtime also adds a `needs` line with the version of the runtime found on this machine, such as `needs node 22.24`.

A JavaScript package may bring a script that runs when it is installed. Lidra does not run it, and says so. The message gives the line that allows it, with a reason. See [What a package can do](../packages/security.md).

Adding a package that is in the file already is refused, with the command that updates it.

### lidra remove

`lidra remove <language> <name>` takes the package's line out of the project file, and takes it and what only it needed out of the lock file. It does not touch the program: an import of the package is then a problem that `lidra check` reports.

### lidra update

`lidra update` with nothing after it changes nothing. It lists each package that has a newer version, with the command that takes it. For a package written in Lidra it also lists what the newer version changes for those who use it, and says when the version in use was withdrawn by its author.

`lidra update <language> <name>` takes the newest version of one package: it rewrites the line, fetches, and then runs [`lidra test`](test.md) on the program, so you see at once whether the new version breaks a rule. The command ends with the exit status of that test run.

Packages are never updated by themselves. A version in the project file is exact, and stays until this command or an edit changes it.

| Package | `lidra update <language> <name>` |
| --- | --- |
| From a registry | Takes the newest version there |
| From a folder | Reads the version in the folder again |
| A C library from source | Changes nothing: write the new version and address in the project file |
| A C library `from system` | Changes nothing: the system's installer updates it |

### lidra find

`lidra find <words>` searches GitHub for repositories that carry the topic `lidra-package` and fit the words, and lists up to 20 of them with each version and the repository's description. It needs `curl` and the network, and changes nothing.

There is no registry of Lidra's own. A package written in Lidra lives in its Git repository, and its name says where it is. See [Publishing a package](../packages/publishing.md).

## Arguments

| Argument | Meaning |
| --- | --- |
| `<language>` | `js`, `python`, `java`, `rust`, `go`, `c` or `lidra` |
| `<name>` | The package's name in that language's registry, as the table above says |
| `<version>` | An exact version. For `lidra`, three numbers such as `1.2.0` |
| `from <folder or address>` | Where the package is, when it is not in the registry |
| `features <feature>...` | Optional parts of a Rust or Python package |
| `<words>...` | What `lidra find` searches for. One word or more |

## Options

These commands have no options that start with `--`. `from`, `features` and `system` are plain words.

## Files they read and write

| File | Read | Written |
| --- | --- | --- |
| The project file | Yes | By `add`, `remove` and `update <language> <name>` |
| `packages.lock` | Yes | The exact version and fingerprint of every package fetched, with those it needs |
| The cache folder | Yes | The packages themselves. Nothing is put into the program's folder: there is no `node_modules` beside it |
| The program, `<name>.lid` | By `update <language> <name>`, which tests it | Never |

Both the project file and `packages.lock` belong in version control. See [Environment variables and files](environment.md#the-cache-folder) for the cache folder.

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | Done. For `update` with no name: the list was printed, whether or not anything is newer. For `find`: the search ran, whether or not anything fits |
| 1 | After `update <language> <name>`: the program has a problem, or a test fails with the new version |
| 2 | The language is unknown, the package or version does not exist, it is in the file already, it is not in the file, the registry could not be reached, or the words do not fit a form above |

## Environment

| Variable | Effect |
| --- | --- |
| `LIDRA_CACHE` | The folder that packages are fetched into, in place of the usual one |
| `LIDRA_GITHUB` | The address that `lidra find` asks, in place of `https://api.github.com` |

## Examples

### Add a package and use it

```console
$ lidra add js slugify
Fetching slugify 1.6.9
Added slugify 1.6.9.
```

The project file then reads:

```text
project Blog
  needs node 22.24
  js "slugify" 1.6.9
```

and `packages.lock` holds its fingerprint:

```text
js "slugify" 1.6.9 "sha512-vZ7rfeehZui7wQs438JXBckYLkIIdfHOXsaVEUMyS5fHo1483l1bMdo0EDSWYclY0yZKFOipDy4KHuKs6ssvdg=="
```

The program imports it:

```lidra
goal Blog "Turn the title of a post into its web address."

module Blog for Blog

import slugify from js "slugify" for Blog

fn address(title: Text) -> Text fails JSError {
  const slug = try slugify(title)
  "/posts/{slug}"
}
test address("Green Tea") == "/posts/Green-Tea"

fn main(terminal: Terminal) fails JSError {
  terminal.print(try address("Green Tea"))
}
```

```console
$ lidra check blog.lid
Wrote typings/slugify.js.types.lid
OK: 1 goal, 2 functions, 1 test (1 run)
Needs Node 22.24, for slugify
Node here cannot refuse the network, so nothing holds slugify back from it. Node 25 can
native: yes. page: no, it has no Screen. wasm: yes.
```

### A version, and a newer one

```console
$ lidra add js left-pad 1.2.0
Fetching slugify 1.6.9, left-pad 1.2.0
Added left-pad 1.2.0.
$ lidra update
js left-pad 1.2.0, newest 1.3.0
  try: lidra update js left-pad
$ lidra update js slugify
slugify is at its newest version, 1.6.9.
```

`lidra update js left-pad` then takes 1.3.0 and tests the program. Here nothing imports the packages yet, so the test run reports that, and the command ends with exit status 1:

```console
$ lidra update js left-pad
Fetching left-pad 1.3.0, slugify 1.6.9
Updated left-pad from 1.2.0 to 1.3.0.
packages.lid:3:3: nothing imports left-pad
    js "left-pad" 1.3.0
    ^
  try: lidra remove js left-pad
...
$ lidra remove js left-pad
Fetching slugify 1.6.9
Removed left-pad.
```

### Other languages

```console
$ lidra add rust itoa
Fetching itoa 1.0.19
Added itoa 1.0.19.
$ lidra add rust serde features derive
Fetching itoa 1.0.19, serde 1.0.230
Added serde 1.0.230, and 6 packages that it needs.
$ lidra add python idna
Fetching idna 3.22
Added idna 3.22.
$ lidra add go github.com/google/uuid
Fetching github.com/google/uuid 1.6.0
Added github.com/google/uuid 1.6.0.
$ lidra add java org.apache.commons:commons-lang3
Fetching org.apache.commons:commons-lang3 3.22.0
Added org.apache.commons:commons-lang3 3.22.0.
```

The project file after these:

```text
project Tally
  needs java 21
  needs python 3.13
  python "idna" 3.22
  java "org.apache.commons:commons-lang3" 3.22.0
  rust "itoa" 1.0.19
  rust "serde" 1.0.230
    features "derive"
  go "github.com/google/uuid" 1.6.0
```

### A C library

C has no registry, so the command says what it needs to know:

```console
$ lidra add c zlib
C has no registry to fetch zlib from.
  try: lidra add c zlib from system
  or, from its source: lidra add c zlib 1.0 from "https://..."
$ lidra add c z from system
Lidra found no z.h on this machine.
  try: install z with its headers
  or, if its header has another name, start typings/z.c.types.lid with: typings for c "z" header "other.h"
```

### A package written in Lidra

```console
$ lidra add lidra ann/colors from ../colors
Added ann/colors 0.1.0.
$ lidra guide lidra ann/colors
ann/colors 0.1.0

import ... from lidra "ann/colors" for YourGoal

goal Colors: Name colors for people who paint walls.
  rule known: Every shade that is named has a color of the wheel under it.

fn shade(name: Text) -> Text
  keeps known
$ lidra update lidra ann/colors
ann/colors is at its newest version, 0.1.0.
$ lidra remove lidra ann/colors
Removed ann/colors.
```

The line it wrote:

```text
project Shop
  lidra "ann/colors" 0.1.0 from "../colors"
```

### Search

```console
$ lidra find colors
No package on GitHub fits colors.
```

A search that finds packages lists each as `owner/repository version`, with the repository's description under it, and ends with the line `See what one offers: lidra add lidra name, then lidra guide lidra name`.

### Mistakes

```console
$ lidra add js slugify
packages.lid has slugify 1.6.9 already.
  try: lidra update js slugify
$ lidra remove js left-pad
packages.lid has no line for left-pad.
$ lidra add ruby rails
ruby is no language that Lidra calls. It calls js, python, java, rust, go, c
$ lidra add js no-such-package-lidra-docs
npm has no package called no-such-package-lidra-docs.
$ lidra add lidra ann/colors 1.2
A version of a package has three numbers, such as 1.2.0, and 1.2 does not.
```

In a folder with no program:

```console
$ lidra add js left-pad
This folder has no packages.lid, and no one program to start it for.
  try: write packages.lid with the line: packages for Shop
```

## See also

- [The project file](../packages/project-file.md)
- [Packages](../packages/overview.md)
- [Packages written in Lidra](../packages/lidra-packages.md)
- [What a package can do](../packages/security.md)
- [Using libraries from other languages](../interop/overview.md)
- [Other commands](other-commands.md)
