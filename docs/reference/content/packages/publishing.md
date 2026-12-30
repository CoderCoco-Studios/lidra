---
title: Publishing a package
summary: Publish a package written in Lidra: what lidra publish checks, how the version is worked out, what --now sends, and how to withdraw a version.
---

A package written in Lidra is published by giving a commit of its repository on GitHub a version tag. `lidra publish` checks that the commit is fit to be a version, works out the lowest version number that its changes allow, and shows what would be published. `lidra publish --now` does the same and then pushes the tag. Nothing is uploaded anywhere else, and Lidra has no account system: whoever may push to the repository may publish.

This page follows the package `ann/colors` from [Packages written in Lidra](lidra-packages.md) through its first version, three later ones, and a withdrawal.

## Before the first version

A package needs four things in its [project file](project-file.md#publishes):

```lidra
project Colors
  publishes "ann/colors" 1.2.0
    license "MIT"
    module Palettes
  needs lidra 0.2
```

- **`publishes`** with the name, which has to be the repository's place on GitHub, and the version.
- **`license`**, since without one nobody knows what they may do with the code.
- **`needs lidra`**, the oldest Lidra that reads the code.
- **`module`** lines for every module that programs may import from, beside the main one.

And it needs a home: a Git repository whose remote is `github.com/ann/colors`, with the package committed and pushed. Add one line to `.gitignore` first, so that Lidra's own notes stay out:

```text
.lidra/
```

A package can also live in a folder of a larger repository. Then its name has the folder after the repository, `"ann/tools/colors"`, and its tags have the folder before the version, `colors/v1.2.0`.

## The dry run

`lidra publish` on its own changes nothing, anywhere. Run it in the package's folder:

```console
$ lidra publish
ann/colors 1.2.0 is ready, its first version.
  5 files, 2 KB, from https://github.com/ann/colors at 39b75e8:
    .gitignore
    colors.lid
    numbers.lid
    packages.lid
    palettes.lid
Others may keep copies of it, as its license (MIT) allows, so it cannot be taken back.
Nothing is sent yet. Publish it: lidra publish --now
```

It names the version, the commit, and every file that a program would fetch. Read the list: it is exactly what everyone will be able to read. The project file in it is `packages.lid` because that is its name in Lidra 0.2.0, as [The project file](project-file.md) says.

## What is checked

Everything below is checked on every run, with or without `--now`. All that is wrong is listed at once, each with what to do:

```console
$ lidra publish
ann/colors 1.2.0 cannot be published:
  not committed: colors.lid
    try: git add and git commit
  1.2.0 is published already, and a version never changes
    try: a higher version in packages.lid
```

### The repository

| Check | Message |
|---|---|
| The folder has a `publishes` line | `This folder holds no package: its packages.lid has no line with publishes.` |
| The folder is in a Git repository | `This folder is in no Git repository, and a package is published from one.` |
| Something is committed | `Nothing is committed here yet.` |
| The repository has a remote at GitHub that fits the name | `This repository is not known to be github.com/ann/colors, where ann/colors would be fetched from.` |
| The name's folder is this folder | `ann/colors would be in the repository's own folder, and this folder is tools.` |
| Every file of the package is committed | `not committed: colors.lid` |
| The commit is in the online repository | `the commit 39b75e8 is not online yet`, with `try: git push` |

The version is a tag on a commit that is already online, so what is published is what anyone can already fetch from the repository, and nothing else.

### The package

| Check | Message |
|---|---|
| A license is named | `no license says what others may do with it` |
| The Lidra it needs is named | `packages.lid does not say which Lidra it needs`, with the line to add |
| No package line names a folder | `ann/draft comes from the folder ../draft, which others do not have` |
| The version is new | `1.2.0 is published already, and a version never changes` |
| The version is high enough | see [The version is worked out](#the-version-is-worked-out) |
| The tests pass, and every rule has a test | `its tests do not pass: lidra test --all colors.lid`, and the failure |

The tests run on the files of the commit alone, copied to a fresh folder. A file that exists only on your disk cannot make them pass. A failing test is shown as `lidra test` shows it:

```console
$ lidra publish
ann/colors 1.4.0 cannot be published:
  its tests do not pass: lidra test --all colors.lid
colors.lid:20:1: test failed
  test shade(20) == Light
  ^
  shade(20) gave Dark
  expected Light
  goal Colors: Make every color easy to read.
```

### The files

A published version cannot be taken back, so the files are searched for what should not be read by everyone and for what some system cannot hold.

| A file that | Message |
|---|---|
| is `.env` or `.env.something`, `.netrc`, `.pypirc`, `.git-credentials`, or an SSH key such as `id_ed25519` | `.env is a file that usually holds secrets, and everyone could read it` |
| ends in `.p12`, `.pfx`, `.jks` or `.keystore` | `is a store of keys` |
| has a private key in it | `holds a private key` |
| has text in it that looks like a key for GitHub, npm, Amazon, Google, Anthropic and others | `holds what looks like a key for GitHub` |
| lies in a `.lidra` folder | `is Lidra's own note`, with the Git command that takes it out |
| has a name that Windows cannot hold, such as `aux.lid` or one with `:` in it | `Windows cannot hold a file called aux.lid` |
| differs from another only in capital letters | `Colors.lid and colors.lid are one name on macOS and Windows` |
| is a link | refused, since a link can lead out of the package |

A file named `.env.example`, `.env.sample` or `.env.template` is let through.

## Publish

```console
$ lidra publish --now
```

`--now` runs every check again. When nothing is refused it pushes one thing: the tag `v1.2.0`, on the commit that was checked, to the remote that is the package's home. It uses your own Git and your own access to the repository. Lidra holds no password or token of yours.

The output is that of the dry run with `is published` where `is ready` stood. After a first version it adds:

```text
So that others find it, give the repository the topic lidra-package on its page at GitHub.
```

and it ends with how to use the package:

```text
Use it: lidra add lidra ann/colors
```

The topic is how [`lidra find`](overview.md#find-a-package) knows that a repository is a Lidra package. Without it the package still works for everyone who knows its name.

When Git cannot push, nothing is published and the message says so, with what Git said: `Git could not send v1.2.0, so nothing is published`.

:::warning
A published version is permanent in practice. Others may have fetched it and may keep their copy, as its license allows, and their lock files hold its fingerprint. Deleting or moving the tag does not take it back. It makes every program that locked it stop with `Somebody moved its tag`. To say that a version should not be used, [withdraw](#withdraw-a-version) it.
:::

:::why
Publishing is the one command that an agent cannot run through the [lidra MCP server](../agents/mcp.md), which does not offer it. An agent can do the dry run, read what it says and fix what is refused. The step that cannot be undone, and that the world can see, is left to a command that a person or their own shell runs.
:::

## The version is worked out

Lidra compares what the package offers at this commit with what it offered at the last published version: every exported function, type, error and constant of the offered modules, the rules of their goals, and what a program has to allow. From the changes follows the lowest version that the new one may have. A lower one is refused, with each change that calls for more.

| Since the last version | The next is at least | After 1.2.0 |
|---|---|---|
| nothing that is offered changed | a new third number | 1.2.1 |
| something new is offered | a new second number | 1.3.0 |
| something offered is gone, or has another shape | a new first number | 2.0.0 |
| a function can give a new error | a new first number | 2.0.0 |
| a type has a new field or a new case | a new first number | 2.0.0 |
| a rule of an offered module is gone, or worded differently | a new first number | 2.0.0 |
| a program must newly allow an `access`, an `unsafe` or `scripts` | a new first number | 2.0.0 |

While the version is below 1.0.0, what would call for a new first number calls for a new second one. The access of a library in C, Rust or Go does not count, since such a library is [sealed](security.md#sealed-libraries) and the program allows nothing for it.

You may always go higher than the lowest allowed.

### A new function

Ann adds a function `blend`, sets the version to 1.2.1, commits and pushes:

```console
$ lidra publish
ann/colors 1.2.1 cannot be published:
  after 1.2.0 the version must be 1.3.0 or higher, since:
    new: fn blend(a: Shade, b: Shade) -> Shade
```

With 1.3.0 the dry run passes, and shows what a user of the package will see in `lidra update`:

```console
$ lidra publish
ann/colors 1.2.0 -> 1.3.0 is ready.
  new: fn blend(a: Shade, b: Shade) -> Shade
  5 files, 2 KB, from https://github.com/ann/colors at e3e0c78:
    .gitignore
    colors.lid
    numbers.lid
    packages.lid
    palettes.lid
Others may keep copies of it, as its license (MIT) allows, so it cannot be taken back.
Nothing is sent yet. Publish it: lidra publish --now
```

### A reworded rule

A rule is a promise that programs rely on, so its words are part of what the package offers. Ann changes `readable` and tries 1.4.0:

```console
$ lidra publish
ann/colors 1.4.0 cannot be published:
  after 1.3.0 the version must be 2.0.0 or higher, since:
    rule readable: "Text can be read on every shade." is now "Text can be read on light shades."
```

### Only the inside

A version that changes nothing of what is offered says so:

```text
ann/colors 2.0.0 -> 2.0.1 is ready.
  nothing that it offers changed, only what is inside
```

:::why
In most ecosystems the version number is the author's judgment, and both agents and people forget what counts as breaking. The program that then breaks is somebody else's. Lidra can read what a package offers, including its rules, so it works the number out and refuses one that promises more than the code keeps.
:::

## What users of the package see

A program that uses 1.2.0 learns of newer versions from `lidra update`, with the same change lines that the author saw:

```console
$ lidra update
lidra ann/colors 1.2.0, newest 1.3.0
  new: fn blend(a: Shade, b: Shade) -> Shade
  try: lidra update lidra ann/colors
```

Nothing changes in that program until its owner runs `lidra update lidra ann/colors`:

```console
$ lidra update lidra ann/colors
Updated ann/colors from 1.2.0 to 2.0.1.
  rule readable: "Text can be read on every shade." is now "Text can be read on light shades."
  new: fn blend(a: Shade, b: Shade) -> Shade
OK: 1 goal, 2 functions, 2 tests (unchanged)
```

## Withdraw a version

A version with a serious fault cannot be unpublished, but it can be marked. `--withdraw` takes the version and the reason, as one line of words:

```console
$ lidra publish --withdraw 1.2.0 "It calls dark shades light."
Wrote in packages.lid that 1.2.0 is withdrawn. Others learn of it from the next version:
  give it a higher version, commit, push, and lidra publish
```

The command writes a line under `publishes` and sends nothing:

```lidra
project Colors
  publishes "ann/colors" 2.0.1
    license "MIT"
    module Palettes
    withdrawn 1.2.0 "It calls dark shades light."
  needs lidra 0.2
```

The withdrawal travels with the next version that you publish. From then on:

- `lidra add lidra ann/colors` passes over the withdrawn version when it picks the highest.
- `lidra update` shows the reason to every program that still uses it:

  ```console
  $ lidra update
  ann/colors 1.2.0 was withdrawn: It calls dark shades light.
  lidra ann/colors 1.2.0, newest 2.0.1
    rule readable: "Text can be read on every shade." is now "Text can be read on light shades."
    new: fn blend(a: Shade, b: Shade) -> Shade
    try: lidra update lidra ann/colors
  ```

- A program that has the withdrawn version locked keeps building. Withdrawing warns, it does not break anybody.

Mistakes are caught before anything is written:

| You ran | The tool says |
|---|---|
| `lidra publish --withdraw 1.1.0 "..."` for a version that has no tag | `ann/colors 1.1.0 was never published.` |
| `lidra publish --withdraw 1.2.0` | `Say which version, and why.` with an example |
| the same withdrawal twice | `ann/colors 1.2.0 is withdrawn already.` |
| `--withdraw 1.2 "..."` | `A version of a package has three numbers, such as 1.2.0, and 1.2 does not.` |

## A checklist

1. The project file has `publishes`, `license`, `needs lidra` and a `module` line for each offered module.
2. `.lidra/` is in `.gitignore`.
3. Every rule has a test, and `lidra test --all` passes.
4. No package line has `from` and a folder.
5. Everything is committed and pushed.
6. `lidra publish` says `is ready`. Read the list of files.
7. `lidra publish --now`.
8. After the first version, give the repository the topic `lidra-package`.

## See also

- [Packages written in Lidra](lidra-packages.md)
- [The project file](project-file.md)
- [What a package can do](security.md)
- [Packages](overview.md)
- [lidra add, remove, update and find](../tool/packages.md)
