---
title: Packages
summary: How a Lidra program uses packages of other languages and of Lidra: one file, exact versions, a lock file, and where packages come from.
---

A package is code that somebody else wrote and that your program imports. Lidra uses two kinds. A **package of another language** comes from that language's own registry: npm, PyPI, Maven Central, crates.io or the Go module proxy, or is C source from an address. A **package written in Lidra** is a repository on GitHub.

Both kinds are listed in one file, the [project file](project-file.md), each with one exact version. Both are added, updated and removed with the same commands. A second file, `packages.lock`, records what each version was when it was fetched, so that it cannot change under you.

:::why
A program that mixes npm, Go, Rust, Python, Java and C would otherwise need six version files, six lock files and six sets of commands. An agent would have to know them all, and nothing would show the whole. Lidra has one file and one command. Underneath, each language's own installer still works out which versions fit together, since each registry has its own rules.
:::

## The model in one table

| | Packages of other languages | Packages written in Lidra |
|---|---|---|
| Line in the project file | `js "slugify" 1.6.9` | `lidra "ann/colors" 1.2.0` |
| Import | `import slugify from js "slugify"` | `import shade from lidra "ann/colors"` |
| Comes from | the language's registry, a folder, or for C an `https` address | GitHub, or a folder, or a Git address |
| A version is | what the registry calls it | the Git tag `v1.2.0` |
| Types and errors | from a [typings file](../interop/typings.md) | Lidra's own, checked like your code |
| What it can reach | what the import's `access` line allows | what you hand to its functions |
| Needs a runtime | JavaScript, Python and Java do | no |

A package is in the program for a reason: that of the file which imports it. `lidra intent` shows each package with the goal it serves.

## Add a package

This program gives a blog post an address, and wants the JavaScript package slugify for it:

```lidra
module Blog "Give every post an address."

import slugify from js "slugify"

fn address(title: Text) -> Text fails JSError {
  try slugify(title, lower: true, strict: true)
}
test address("Hello, World!") == "hello-world"

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try address("Packages in Lidra"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
```

The import alone is not enough. The checker refuses a package that the project file does not list, and says how to add it:

```console
$ lidra check blog.lid
blog.lid:3:1: slugify is not in project.lid
  try: lidra add js slugify
```

`lidra add` fetches the package and writes both files:

```console
$ lidra add js slugify 1.6.6
Fetching slugify 1.6.6
Added slugify 1.6.6.
```

Without a version it takes the newest. The project file has two lines under the first, one for the package and one for the runtime that JavaScript needs:

```lidra
project Blog
  needs node 22.24
  js "slugify" 1.6.6
```

And `packages.lock` has the fingerprint of what was fetched:

```text
js "slugify" 1.6.6 "sha512-h+z7HKHYXj6wJU+AnS/+IH8Uh9fdcX1Lrhg1/VMdf9PwoBQXFcXiAdsy2tSK0P6gKwJLXp02r90ahUCqHk9rrw=="
```

The program checks and runs:

```console
$ lidra check blog.lid
Wrote typings/slugify.js.types.lid
OK: 1 module, 3 functions, 1 test (1 run)
Needs Node 22.24, for slugify
Node here cannot refuse the network, so nothing holds slugify back from it. Node 25 can
native: yes. page: no, it has no Screen. wasm: no, Lidra could not compile its libraries (blog.lid:3).
$ lidra run blog.lid
packages-in-lidra
```

The check says more than `OK`. It wrote a [typings file](../interop/typings.md), which gives slugify's functions Lidra types. It names the runtime that the program needs on another machine. It says how well the package is [held back](security.md) from what the import did not allow. And it says where the program can be built for.

Commit `project.lid`, `packages.lock` and the `typings` folder. The packages themselves stay out of the repository.

## Versions

**A version is exact.** The project file holds `1.6.6`, never `^1.6` or `1.x`. Two people who check out the same commit build with the same slugify, and a new version of a package arrives only when somebody asks for it.

**`lidra update` shows what is newer**, and changes nothing:

```console
$ lidra update
js slugify 1.6.6, newest 1.6.9
  try: lidra update js slugify
```

**`lidra update js slugify` takes it**, rewrites both files, and checks the program against the new version at once, so you learn right away whether it still fits:

```console
$ lidra update js slugify
Fetching slugify 1.6.9
Updated slugify from 1.6.6 to 1.6.9.
OK: 1 module, 2 functions, 1 test (unchanged)
Needs Node 22.24, for slugify
Node here cannot refuse the network, so nothing holds slugify back from it. Node 25 can
```

For a package written in Lidra the update also says what changed in what the package offers, read from its code and not from a change log:

```console
$ lidra update
lidra ann/colors 1.2.0, newest 1.3.0
  new: fn blend(a: Shade, b: Shade) -> Shade
  try: lidra update lidra ann/colors
```

**Packages that your packages need** are chosen by each language's own installer, by that registry's rules, and then written into the lock file. From then on they are as fixed as the ones you named.

**When several packages ask for one package**, the highest version that anyone asked for is taken, as long as the first numbers agree. No newer one is ever chosen, so nothing changes until somebody asks. When the first numbers differ, a package written in Lidra is built in once for each, and a package of another language, which can be there only once, stops the check with the names of both sides. [Packages written in Lidra](lidra-packages.md#versions) explains how.

## How a version is checked

Every package is checked each time it is fetched, by fingerprint, against the lock file.

| Kind | Fingerprint |
|---|---|
| `js`, `python`, `java`, `rust`, `go` | the one that the registry itself publishes for that version |
| `c` from an address | a SHA-256 of the archive |
| `lidra` | a SHA-256 over the names and contents of every file of the package |

When the bytes that arrive do not match, the package is not used and nothing is built:

```console
$ lidra run blog.lid
slugify 1.6.9 is not what it was when packages.lock was written, so it is not used.
```

For a package in Lidra the same check catches a tag that was moved to another commit after you added it:

```text
ann/colors 2.0.1 is not what it was when packages.lock was written, so it is not used.
  Somebody moved its tag. Ask its author, and take another version
```

The lock file is what makes this work. A machine that has never seen the package fetches it and holds it to the fingerprint that your machine wrote down. [The lock file](project-file.md#the-lock-file) lists what each line holds.

## Where packages come from

| Kind | Fetched from | With |
|---|---|---|
| `js` | registry.npmjs.org | npm |
| `python` | pypi.org | uv, or pip |
| `java` | Maven Central | Maven |
| `rust` | crates.io | Cargo |
| `go` | proxy.golang.org | Go |
| `c` | the `https` address on its line, a folder, or the system | Lidra and a C compiler |
| `lidra` | github.com | Git |

**Lidra packages come from GitHub only.** The name `ann/colors` is the repository `github.com/ann/colors`, and the version `1.2.0` is its tag `v1.2.0`. There is no registry of Lidra's own, no account to make and nothing to upload: publishing is a tag. For a repository elsewhere, or a folder on your disk, the line says so with `from`:

```lidra
project Paint
  lidra "ann/colors" 1.2.0
  lidra "ann/draft" 0.3.0 from "../draft"
  lidra "work/tools" 2.1.0 from "https://git.example.com/work/tools"
```

A private repository on GitHub works when Git on your machine is signed in there, since Lidra fetches with your own Git. A package that cannot be read says so:

```text
There is no package ann/nothing that you can read at https://github.com/ann/nothing.
  try: for a private one, sign Git in there first
```

**Source comes over `https` only.** An address that starts with `http://` is refused.

**Packages are kept once for the whole machine.** They go to Lidra's cache folder and every program on the machine shares them.

| System | Cache folder |
|---|---|
| Linux | `$XDG_CACHE_HOME/lidra`, or `~/.cache/lidra` |
| macOS | `~/Library/Caches/lidra` |
| Windows | `%LOCALAPPDATA%\lidra` |

The variable `LIDRA_CACHE` names another folder. The cache can be deleted at any time: the next command fetches what is missing and checks it against the lock.

## Find a package

`lidra find` searches GitHub for packages written in Lidra, which are the repositories that carry the topic `lidra-package`:

```console
$ lidra find color
No package on GitHub fits color.
```

For packages of other languages, search the language's own registry and add what you find by its name there.

Before you import from a Lidra package, `lidra guide` prints what it offers, with its goals and rules:

```console
$ lidra guide lidra ann/colors shade
fn shade(brightness: Int) -> Shade fails TooBright
  keeps readable: Text can be read on every shade.
```

## Remove a package

```console
$ lidra remove js slugify
Removed slugify.
```

The line and its lock lines go. The `needs node` line stays until you take it out, and so does the typings file. A line that nothing imports does not go unnoticed, because the check refuses it:

```text
nothing imports slugify
  try: lidra remove js slugify
```

## Runtimes

JavaScript, Python and Java packages run in their own runtime, beside your program. The project file names each one with a `needs` line and its lowest version, and the program checks it when it starts. A built program brings its packages along in a folder beside it, and `lidra build` says so:

```console
$ lidra build blog.lid
Built blog
Another machine needs Node 22.24 or newer, and the folder blog.js beside the program.
```

Rust, Go and C packages are compiled into the program, and packages in Lidra are compiled as part of it. They need nothing on the other machine. [Where a library runs](../interop/where-libraries-run.md) has the whole picture, and [needs](project-file.md#needs) the rules of the line.

## Where to go from here

| You want to | Read |
|---|---|
| know every line of the file | [The project file](project-file.md) |
| use or write a package in Lidra | [Packages written in Lidra](lidra-packages.md) |
| publish one | [Publishing a package](publishing.md) |
| know what a package can do to your program | [What a package can do](security.md) |
| use a library of one language | [Using libraries from other languages](../interop/overview.md) |
| offer your Lidra code to another language | [Calling Lidra from other languages](../interop/export.md) |

## See also

- [The project file](project-file.md)
- [Packages written in Lidra](lidra-packages.md)
- [What a package can do](security.md)
- [Using libraries from other languages](../interop/overview.md)
- [lidra add, remove, update and find](../tool/packages.md)
