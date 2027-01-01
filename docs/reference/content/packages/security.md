---
title: What a package can do
summary: What a package can and cannot do to your program: access, sealed libraries, install scripts, fingerprints, and the checks on versions.
---

A package is somebody else's code running as part of your program. This page says what Lidra lets such code do, what it stops, what it only shows you, and where its protection ends. The short form:

| Question | Answer |
|---|---|
| Can a package run code while it is fetched or installed? | No, unless its line has `scripts` and a reason. |
| Can the package that you get differ from the one that you checked? | No. A fingerprint that differs stops the build. |
| Can a package written in Lidra reach your files or the network? | Only through what your code hands to its functions. |
| Can a library of another language reach them? | Only what the import's `access` line allows. How firmly that holds depends on the language. |
| Can a Lidra package bring a library of another language without your knowing? | No. Your import has to repeat what that library may reach. |
| Can an update quietly ask for more? | No. Newly needed access calls for a new first number, and your import is refused until it says so. |
| Can a package change a version that is already published? | Not without every program that locked it stopping. |

## Code written in Lidra

A package written in Lidra is held by the language itself. Lidra code reaches the outside only through values such as `system.Files`, `system.Network`, `system.Clock` and `system.Terminal`, and those enter a program in one place: the inputs of `main`. A function of a package that wants to read a file has to take a `system.Files` as an input, and your code has to hand it one. [Access](../guide/access.md) describes the model.

So the signature of a function says what it can reach:

```text
fn shade(brightness: Int) -> Shade fails TooBright
```

This function is given a number. It cannot read a file, open a connection, start a program or read the clock, because it has no value to do it with. There is no global to import and no way to make a `system.Files` from nothing.

When you do hand access to a package, you can hand less than you have. `files.inside("photos")` gives a `system.Files` that sees one folder, and a `system.Network` can be narrowed to one address. The package gets what you pass and nothing wider.

The two ways around the language, an import from another language and `unsafe`, are both shown to you, as the next sections say.

## Libraries that a package brings

A Lidra package may use libraries of other languages. Those are not Lidra code, so the language cannot see inside them. What they may reach is said by `access` lines under their import, as for any [library of another language](../interop/access-and-safety.md).

**Your import has to say it again.** The package `ann/photos` uses `node:path`, which runs in Node and is allowed files:

```lidra
module Photos "Handle photos."

import basename from js "node:path"
  access Files

export fn name(path: Text) -> Text fails JSError { try basename(path) }
```

A program that imports the package without a word about it is refused:

```console
$ lidra check album.lid
album.lid:3:1: ann/photos brings node:path, which runs in Node, so this import has to allow it
  try: access none
```

The line that the check asks for depends on what the library may reach. One that is allowed nothing asks for `access none`. One that is allowed files asks for `access Files`, and a line that says less than the package's own is refused as well, with `which may reach Files` and `try: access Files`. With the line in place the program checks and runs:

```lidra
module Album "Keep photos in order."

import name from lidra "ann/photos"
  access Files

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try name("trips/rome.png"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run album.lid
rome.png
```

So nothing that could reach outside enters your program on the strength of somebody else's file. The line is in your code, under your goal, written by someone who saw the message. This holds through any number of packages: a library three packages down still surfaces at your import.

| The library in the package | Your import says |
|---|---|
| runs in Node, Python or Java, with no access | `access none` |
| may reach files, the network or programs | `access Files`, `access Network`, `access Programs` |
| may reach everything | `access everything "why"`, with a reason of your own |
| is `unsafe` | `unsafe "why"` |
| uses a device, such as the camera, in a [view](../screens/package-views.md) | `device "camera" "why"` |
| wants install scripts | `scripts "why"` under the package's line in the project file |
| can reach the network in a test of yours | `test real "why"` |

**`lidra intent` shows the sum.** For each package it lists the goal that its import serves and every library that it brings:

```console
$ lidra intent album.lid
module Album: Keep photos in order.
packages
  lidra ann/photos 1.0.0 for Album
    brings js node:path, which may reach Files
  js together may reach: Files
```

**Devices work the same way.** The package `codercoco-studios/camera` offers a view that shows what the camera sees. A program that uses it has to say why it may:

```console
$ lidra check door.lid
door.lid:4:1: codercoco-studios/camera brings CameraView, which may use the camera, so this import has to allow it
  try: device "camera" "It shows what the camera sees, and takes a picture at a press."
```

```lidra
import CameraView,
  Which,
  Seen,
  takes from lidra "codercoco-studios/camera"
  device "camera" "People photograph the parcel at the door."
```

**A package cannot bring Python or Java files of its own.** Code in those languages comes only from their registries, by name and version, with a fingerprint.

### Sealed libraries

A library in Rust, Go or C whose source Lidra has is **sealed**: compiled to WebAssembly and built into your program. A sealed library has no way to reach the system at all. It asks Lidra for each file, and a call that reaches for more than its `access` line allows fails and names the line to add.

Because a sealed library is held by construction, your import does not have to repeat its access, and a package that adds one does not call for a new first number. A library that cannot be sealed, or is marked `unsafe`, is treated like the unsealed ones above: your import has to say so.

### How firmly a library is held

The `access` lines are enforced to different degrees, and a package that brings a library brings its degree with it:

| Where the library runs | Held to its `access` lines |
|---|---|
| Rust, Go or C, sealed | Yes |
| JavaScript, in Node | Against accidents. Node runs with its permission mode on. |
| Python | Against accidents. A hook refuses a file, a program or a connection that no line allows. |
| Java | No. The lines tell the reader, and nothing enforces them. |
| Rust, Go or C, in a helper or `unsafe` | No. `lidra check` says so. |

"Against accidents" means what it says. Node says of its own permissions that they do not stop malicious code, and native code inside a Python package can ask the system directly. `lidra check` tells you whenever nothing holds a library back:

```text
Node here cannot refuse the network, so nothing holds slugify back from it. Node 25 can
```

:::warning
Lidra does not make a harmful JavaScript, Python or Java package harmless. It makes sure that you chose it by name and version, that you got exactly those bytes, that it ran nothing while it was installed, and that what it may reach is written down in your program. Whether to trust the package is still your decision.
:::

## Install scripts

npm packages can name a script that runs on your machine while the package is installed, before any of your code has called anything. Harmful packages often act through such scripts.

**Lidra runs none of them.** Packages are installed with scripts turned off. When a package has one, `lidra add` says so and shows the line that would allow it:

```console
$ lidra add js shout from shout
Added shout 1.0.0.
shout has a script for when it is installed, which did not run. If it needs it, put this under its line:
  scripts "why it may run"
```

Many packages work without their script. This one reports whether it ran:

```console
$ lidra run sign.lid
OPEN!
Its install script did not run.
```

A package that needs its script, typically to fetch or compile a native part, gets a `scripts` line with the reason, under its line in the [project file](project-file.md#scripts):

```lidra
project Sign
  needs node 22.24
  js "shout" 1.0.0 from "shout"
    scripts "It writes a file that it reads later."
```

```console
$ lidra run sign.lid
Fetching shout 1.0.0
OPEN!
Its install script ran.
```

The reason is required, and `lidra intent` lists every package that has the line:

```console
$ lidra intent sign.lid
module Sign: Write the sign over the door.
packages
  js shout 1.0.0 for Sign
    scripts: It writes a file that it reads later.
    typings: 2 lines guessed
```

**Scripts cannot hide behind a Lidra package.** When a library that a Lidra package brings wants its install script, the script does not run because the package's author allowed it. Your own line for the package needs `scripts` and your reason. Until then the check refuses it and names the library, as in `ann/photos brings shout, whose install scripts want to run`.

**Nothing of a Lidra package runs while it is fetched.** Fetching is a Git fetch and a copy of files. The one thing that `lidra add` and `lidra update` run is the package's own tests, once, and only when the package has no library of another language that is not sealed. They run without any access.

:::why
The rule is the same as for `unsafe`: safe unless asked, and whoever asks writes down why. A reason in the file is something a reviewer can read and disagree with.
:::

## You get what you checked

**Exact versions.** The project file names one version of each package, and no command but `lidra add` and `lidra update` changes it. A new version of a package that was published an hour ago does not enter a build on its own.

**Fingerprints.** `packages.lock` holds a fingerprint of every package, including the ones that your packages need. Each fetch, on every machine, is compared with it:

```console
$ lidra run blog.lid
slugify 1.6.9 is not what it was when packages.lock was written, so it is not used.
```

For a Lidra package the fingerprint is a SHA-256 over the names and contents of all its files. A version is a Git tag, and a tag can be moved by whoever owns the repository. The lock catches it:

```text
ann/colors 2.0.1 is not what it was when packages.lock was written, so it is not used.
  Somebody moved its tag. Ask its author, and take another version
```

The lock protects you from the day you add a package. It cannot tell you that the version was good on that day. Commit `packages.lock`, and read its diff in review as you read code.

**`https` only.** C source and Git repositories are fetched over `https`. An address with `http://` is refused in the project file.

**Nothing leads out of a package.** A fetched Lidra package that holds a link, or a file whose name leads out of its folder, is refused. So is C source that links to a file outside its own folder.

**Private repositories.** Lidra fetches Lidra packages with your own Git and your own sign-in. It stores no token, and Git is never allowed to stop a check to ask for a password.

## Checks on versions

**The first number is a promise that Lidra checks.** [`lidra publish`](publishing.md#the-version-is-worked-out) compares what a package offers with its last version and refuses a number that is too low. Within one first number, nothing that you import is gone or reshaped, no function gives a new error, no rule is reworded, and nothing new has to be allowed.

**More access is a breaking change.** A version of a package that brings a library needing new `access`, `unsafe` or `scripts` has to carry a new first number. And even then it does not get in quietly: your import lacks the line, so the check refuses it and shows the line.

**`lidra update` says what changed before you take it**, from the code of the two versions:

```console
$ lidra update
lidra ann/colors 1.2.0, newest 2.0.0
  rule readable: "Text can be read on every shade." is now "Text can be read on light shades."
  new: fn blend(a: Shade, b: Shade) -> Shade
  try: lidra update lidra ann/colors
```

For packages of other languages it says when one newly wants scripts, or can no longer be sealed.

**Withdrawn versions are shown.** When an author withdraws a version, every program that uses it sees the reason at its next `lidra update`, and `lidra add` no longer picks it:

```text
ann/colors 1.2.0 was withdrawn: It calls dark shades light.
```

**Versions that disagree are not mixed silently.** When your line asks for less than a package needs, the check names both:

```text
ann/photos 1.0.0 needs shout 1.4.0, and project.lid lists 1.0.0.
  try: write 1.4.0 there
```

And when two sides need versions of a package of another language with different first numbers, the program is refused:

```text
The program needs shout 1.0.0, and ann/photos 1.0.0 needs shout 2.0.0. Only one of them can be there.
```

## Tests

A test hands your code [stand-ins](../testing/stand-ins.md) for files, clock and network, so that it does not touch the real ones. A library of another language does not go through those values. When a test of yours can reach the network through a library that a package brings, the import needs `test real` and a reason, or the check refuses the test.

## Publishing is guarded too

What you publish is checked for what would harm you: files that hold secrets or keys, files that were never committed, and Lidra's own notes. [Publishing a package](publishing.md#the-files) lists the checks. The [lidra MCP server](../agents/mcp.md) does not offer `publish`, so an agent that works through it cannot put a version out.

## What Lidra does not do

- **It does not review packages.** Nobody at Lidra reads what is published, and there is no registry that could. A Lidra package is a repository of its author.
- **It does not know of known vulnerabilities.** `lidra check` does not consult a list of reported problems.
- **It does not stop a harmful JavaScript, Python or Java library** that you allowed into your program, beyond the limits in [How firmly a library is held](#how-firmly-a-library-is-held).
- **It does not stop code that you marked `unsafe`.** That word hands the library the whole process.

## See also

- [Access: what a program can reach](../guide/access.md)
- [Access, crashes and unsafe](../interop/access-and-safety.md)
- [The project file](project-file.md)
- [Publishing a package](publishing.md)
- [Packages written in Lidra](lidra-packages.md)
- [lidra intent](../tool/intent.md)
