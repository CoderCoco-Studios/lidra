---
prefix: PKG
---
# Packages

Status: approved by the owner, but for [what `lidra build` makes](#what-lidra-build-makes), which is proposed. That Lidra has a package manager of its own, with
one file for every language, is the owner's decision.

## Context and Design Philosophy

A program that mixes npm, Go, Rust, Python, Java and C would need six version files, six lock
files and six sets of commands. An agent would have to know them all, and nothing would show
the whole. Lidra has one file and one command. Underneath, each language's own installer still
works out which versions fit together, since each registry has its own rules and changes them.

## The file

`packages.lid` stands beside the program:

```
packages for Shop
  needs node 22.13
  needs python 3.12 exactly
  js "slugify" 1.6.6
  js "better-sqlite3" 11.8.1
    scripts "It fetches SQLite's native part."
  rust "slug" 0.1.6
  go "github.com/gosimple/slug" 1.15.0
  python "numpy" 2.2.1
  java "org.jsoup:jsoup" 1.18.3
  c "sqlite3" 3.45.1 from "https://www.sqlite.org/2024/sqlite-amalgamation-3450100.zip"
  c "openssl" from system
```

- **One line for each package**: language, the name its own registry uses, and an exact version.
- **`needs`** names a runtime and the lowest version, as described below.
- **An import names no version**: `import slugify from js "slugify" for Blog`. The checker
  rejects an import of a package that is not in the file, and a line in the file that nothing imports.
- **Standard modules need no line**: `node:path`, Go's and Python's own.
- **`features "png", "jpeg"`** under a Rust or Python line asks for optional parts of the package, which Python calls extras.
- **`builds`** lists what the program is built as, as [below](#what-lidra-build-makes) says.
- `lidra check` keeps the order and layout, as in every Lidra file.

C has no registry, so its line says where the source is: an address, a folder, or `system` for
one that is already installed. A JavaScript package can come `from` a folder too, for one that
is not published.

## What `lidra build` makes

Proposed. A `builds` line under the first one lists it:

```
packages for Todo
  app "com.example.todo" 1.2.0
  builds native, page, android
```

| Word | `lidra build` makes | `lidra check` refuses |
|---|---|---|
| `native` | A program for the computer it runs on | Nothing more |
| `linux`, `mac`, `windows` | The same, on a computer with a system in the list | What is not there on a [system](../systems/systems-design.md) named |
| `page`, `wasm` | [A folder, or one file](../wasm/wasm-design.md) | What cannot run there |
| `android` | [An app for Android](../phones/phones-design.md) | What cannot run on a phone, and a file with no `app` line |

- **With no `builds` line** it is as if the line were `builds native`.
- **A flag replaces the line for one build**: `--native`, `--page`, `--wasm` or `--android`. It need not be in the line.
- **All or nothing.** Everything in the line is made before the first file is put beside the program.
- **Systems named that are not this one** are listed at the end, to be built there. With nothing left for this one, that is an error.
- **`native` beside a system's name** is refused, since the name says more.
- **`--sign` and `--debug`** make only the program for this computer.
- **With only `page` in the line**, `lidra run` opens an app that lists no layer on `page`, unless `--on` or `LIDRA_ON` names another.

## Runtimes

JavaScript, Python and Java need a runtime on the machine where the program runs. A `needs` line says which,
and `lidra add` writes the first one for a language with the version it finds. The built
program carries these lines and checks them before `main` begins:

| On the machine | `needs node 22.13` | `needs node 22.13 exactly` |
|---|---|---|
| That version | Starts | Starts |
| A newer one | Starts | Does not start |
| An older one | Warns on standard error, and starts | Does not start |
| None | Does not start | Does not start |

A version with fewer parts covers all below it: `3.12 exactly` takes 3.12.0 and 3.12.9. Where a machine
has several, the first on the path that fits is used. A program that does not start names the
runtime, what it needs, what it found and how to install it, and ends with exit code 1:

```
Shop needs Node 22.13 or newer, and found none.
Install it from nodejs.org.
```

**Only what is used is needed.** While building, Lidra follows every call from `main`. If none leads
to a JavaScript library, the program does not look for Node and never starts it, even if a file
that it imports has such a call elsewhere. The same goes for Python, the JVM and any runtime added later. `lidra check` prints what is needed: `needs Node 22.13, for slugify`.

## The lock

`packages.lock` holds every package that those need in turn, with its exact version and a
fingerprint of its content. Lidra writes it, and both files belong in Git. On another machine
the same packages arrive, or the check stops and names the one that differs. Its lines name what
each package needs, so one that `lidra remove` leaves unused goes too:

```
js "slugify" 1.6.6 "sha512-h+z7HKHYXj6wJU..."
c "sqlite3" 3.45.1 "sha256-5592243caf28b2cd..." sealed
```

## Commands

| Command | Does |
|---|---|
| `lidra add js slugify` | Finds the newest version, writes the line, fetches it |
| `lidra add js slugify 1.6.6` | That version |
| `lidra add c sqlite3 3.45.1 from "https://..."` | That source. C has no registry, so the author gives its version |
| `lidra update` | Lists newer versions, and `lidra update js slugify` takes one and runs the tests |
| `lidra remove js slugify` | Takes the line out |

`lidra check`, `run`, `test` and `build` fetch what the lock lists and the machine lacks, and
say so. They never change a version.

## Where packages go

Fetched packages are kept once for the whole machine, in Lidra's folder for caches, and
the program is built with their place. A program for other machines gets them in a folder beside
it, `shop.js` for `shop`. A library that compiles is built there once for each version.

| Language | Fetched with | Needed to build | Needed to run |
|---|---|---|---|
| JavaScript | npm | Node | Node |
| Python | uv, or pip | Python | Python |
| Java | Maven | A JDK and Maven | Java |
| Rust | Cargo | Rust | Nothing |
| Go | go | Go | Nothing |
| C | Lidra | Clang | Nothing, or the system's library |

When a tool is missing, the check says how to install it.

## Safety

- **Nothing in a package runs while it is fetched**, unless its line has `scripts` and a
  reason. Harmful packages often act through install scripts.
- **A fingerprint that differs stops the build.**
- **Source comes over `https` only**, and nothing in it may link to a file outside its own folder.
- `lidra intent` lists each package with the goal that its imports serve, and those with `scripts`.
- `lidra update` says when a package newly wants scripts, or can no longer be
  [sealed](../libraries/libraries-design.md).

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| One file | `packages.lid` for all languages | Each language's own files | The owner's decision. The whole is seen in one place |
| | | Versions in the imports | Two files could ask for different versions |
| Working out versions | Each language's own installer, driven by Lidra | Lidra's own for all | Five sets of rules to copy and keep up with, and a mistake gives a different program |
| Versions | Exact, with a lock for the rest | Ranges | A range says nothing that `lidra update` does not |
| An older runtime | A warning, unless the line says `exactly` | Refuse | The owner's decision. Most libraries work with a version close by, and a program that refuses helps nobody |
| What is built | A list in this file | A second file, in JSON | Two files to keep in step, and JSON holds no comments |
| | | A build script, as Gradle has | It must run before anybody knows what is built |
| No `builds` line | This computer's program | An error; everything that fits | As with Cargo and Go, a new program needs no file |
| C sources | An address and a fingerprint | A registry of Lidra's own | It would need people to keep it up |
| Install scripts | Off, unless allowed with a reason | On, as npm does | Safe unless asked, as with `unsafe` |

## Open Questions & Future Decisions

### Deferred
1. Known security problems, shown by `lidra check`.
