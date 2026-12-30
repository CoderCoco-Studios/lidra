---
title: Packages written in Lidra
summary: Use a package written in Lidra and write one of your own: the publishes line, what a package offers, imports, versions and working from a folder.
---

A package written in Lidra is a folder of ordinary Lidra files with one more line in its [project file](project-file.md). A program that imports from it gets Lidra's own types, errors and rules, checked exactly as its own code is. There is no typings file and no boundary to cross: the package is compiled into the program.

This page writes a small package, `ann/colors`, and a program that uses it. [Publishing a package](publishing.md) puts it on GitHub.

## Use a package

### Add it

```console
$ lidra add lidra ann/colors
Fetching ann/colors 1.2.0
Added ann/colors 1.2.0.
```

The name is the owner and the repository on GitHub. Without a version, `lidra add` takes the highest that is not withdrawn. The project file gets one line, and `packages.lock` the package's fingerprint:

```lidra
project Paint
  lidra "ann/colors" 1.2.0
```

```text
lidra "ann/colors" 1.2.0 "1:4d6a7033f7903bc64aadbe00eda27d741f9f4760d6879d64df36733239164895"
```

Capital letters in a name do not count: `Ann/Colors` is `ann/colors`, and Lidra writes it small.

When every library of another language in the package is [sealed](security.md#sealed-libraries), or it has none, `lidra add` runs the package's own tests once, without any access, and reports one that fails.

### See what it offers

`lidra guide lidra` prints what you can import, in Lidra's own words, with the goals and the rules:

```console
$ lidra guide lidra ann/colors
ann/colors 1.2.0

import ... from lidra "ann/colors" for YourGoal

goal Colors: Make every color easy to read.
  rule readable: Text can be read on every shade.

type Shade = Light | Dark
error TooBright(brightness: Int) "{brightness} is over 100."
fn shade(brightness: Int) -> Shade fails TooBright
  keeps readable

import ... from lidra "ann/colors" module "Palettes" for YourGoal

goal Palettes: Colors that go together.

fn both() -> List<Shade>
```

Name one thing after the package to see only that:

```console
$ lidra guide lidra ann/colors shade
fn shade(brightness: Int) -> Shade fails TooBright
  keeps readable: Text can be read on every shade.
```

### Import from it

```lidra
goal Paint "Paint walls in colors that can be read."

module Paint for Paint

import shade, Shade, TooBright from lidra "ann/colors" for Paint
import both from lidra "ann/colors" module "Palettes" for Paint

fn wall(brightness: Int) -> Text {
  match shade(brightness) {
    Light => "a light wall"
    Dark => "a dark wall"
    TooBright(brightness: asked) => "no wall as bright as {asked}"
  }
}
test wall(80) == "a light wall"
test wall(120) == "no wall as bright as 120"

fn main(terminal: Terminal) {
  terminal.print(wall(80))
  terminal.print(wall(120))
  terminal.print("{both().count} shades")
}
```

```console
$ lidra run paint.lid
a light wall
no wall as bright as 120
2 shades
```

An import from a package has the same form as an import from a file of your own, with `lidra` and the package's name in quotes where the module's name would stand:

```grammar
Import = "import" Names "from" "lidra" Text [ "module" Text ] "for" Name .
```

- **Without `module`** the names come from the package's main module, the one that its project file names on its first line.
- **With `module "Palettes"`** they come from another module that the package offers.
- **`for` and a goal** says why your program has the package. `lidra intent` lists it:

  ```console
  $ lidra intent paint.lid
  goal Paint: Paint walls in colors that can be read.
  packages
    lidra ann/colors 1.2.0 for Paint
  ```

- **Import the type to name its cases.** `Light` and `Dark` are cases of `Shade`, so the `match` above needs `Shade` in the import.

Everything that holds for your own code holds across the import. The error `TooBright` has to be handled, as the `match` does. A function that needs access is handed it by your `main`, in plain sight. The package's rules stay rules: `shade` keeps `readable`, and the package's tests prove it.

### Mistakes that the check catches

| You wrote | The check says |
|---|---|
| an import of a name that is not exported | `ann/colors has nothing called half` |
| a module that the package does not offer | `ann/colors has no module called Numbers. It offers Colors and Palettes` |
| a package that the project file does not list | `ann/colours is not in project.lid`, with `try: lidra add lidra ann/colours` |
| an import without `for` | `expected for and the name of a goal, but found the end of the line` |
| a line that nothing imports | `nothing imports ann/colors`, with `try: lidra remove lidra ann/colors` |

## Write a package

### The files

A package is a folder with a project file that has a `publishes` line:

```lidra
project Colors
  publishes "ann/colors" 1.2.0
    license "MIT"
    module Palettes
  needs lidra 0.2
```

| Line | Says |
|---|---|
| `project Colors` | the main module, which an import without `module` reads |
| `publishes "ann/colors" 1.2.0` | the name, which is its place on GitHub, and the version |
| `license "MIT"` | under which license others may use it |
| `module Palettes` | one more module that the package offers. One line for each. |
| `needs lidra 0.2` | the oldest Lidra that reads this code |

The main module, in `colors.lid`:

```lidra
goal Colors "Make every color easy to read."
  rule readable "Text can be read on every shade."
  choice two "There are two shades. More lost: a scale of shades, which nobody asked for."

module Colors for Colors

import half from Numbers

export type Shade = Light | Dark

export error TooBright(brightness: Int) "{brightness} is over 100."

export fn shade(brightness: Int) -> Shade fails TooBright
  keeps readable
{
  if brightness > most { fail TooBright(brightness) }
  if half(brightness) > 25 { Light } else { Dark }
}
test readable: shade(80) == Light
test shade(20) == Dark

const most = 100
```

A second offered module, in `palettes.lid`:

```lidra
goal Palettes "Colors that go together."

module Palettes for Palettes

import Shade from Colors

export fn both() -> List<Shade> { [Light, Dark] }
test both().count == 2
```

And a module that the package keeps to itself, in `numbers.lid`:

```lidra
goal Numbers "Count."

module Numbers for Numbers

export fn half(number: Int) -> Int { number.quotient(2) }
test half(9) == 4
```

### What a package offers

**What is exported by the main module and by the modules with a `module` line, and nothing else.** `Numbers` exports `half`, and `Colors` uses it, but `Numbers` has no `module` line, so no program can import `half`. Inside a package `export` means what it always means: other files of the package may import it. The `module` lines decide what leaves the package.

**What is offered has to be whole.** When a function that you offer takes or gives a type that the package does not offer, a program could not name that type, so the check refuses the package and names the type. The same holds for an error.

**A package is a library.** A folder with a `publishes` line cannot hold an `app`.

**Goals and rules travel.** The guide of the package is made from its goals, rules, signatures and `keeps` lines. Write them for the reader who has only that.

### What a package may bring

A package may import other packages: ones in Lidra, and ones of other languages, each on a line in its own project file. A program that uses the package gets them along, and never lists them itself.

What the package brings is visible to the program, and where it could reach something, the program has to agree:

- A library of another language that is not sealed shows up in the program's import, which has to repeat the `access` line. [What a package can do](security.md) shows how.
- The typings for such a library come from the package. The program writes none.
- A package cannot bring a file of Python or Java of its own. It can bring a JavaScript file for a [view](../screens/package-views.md).

### Try it before it is published

A line with `from` and a folder takes the package from your disk as it is at this moment:

```console
$ lidra add lidra ann/colors from ../../ann/colors
Added ann/colors 1.2.0.
```

```lidra
project Paint
  lidra "ann/colors" 1.2.0 from "../../ann/colors"
```

Every check of the program reads the folder afresh, so you can change the package and the program together. Such a package has no line in `packages.lock`. The version on the line has to be the one in the package's own project file, and the name has to be its name:

```text
ann/colors in ../../ann/colors is version 1.2.0, not 1.3.0.
```

```text
The folder ../../ann/colors holds ann/colors, and not ann/shades.
```

A package that still has a folder line of its own cannot be published, since nobody else has your folder.

## Versions

A version has three numbers. What each may change is not left to judgment: [`lidra publish`](publishing.md#the-version-is-worked-out) compares what the package offers with what the last version offered and refuses a number that is too low.

| Change | Lowest next version after 1.2.0 |
|---|---|
| only the inside changed | 1.2.1 |
| something new is offered | 1.3.0 |
| something offered is gone or has another shape, a function has a new error, a type has a new field or case, a rule is gone or reworded, or a program must newly allow access | 2.0.0 |

Below 1.0.0 everything moves one place to the right: what would call for a new first number calls for a new second one.

So the first number means something you can rely on: within it, your program keeps compiling and the package's rules keep their wording.

### When two packages need the same package

- **Same first number: the highest that anyone asked for.** When one package asks for `ann/colors` 1.2.0 and another for 1.4.1, both get 1.4.1. No version is ever chosen that nobody asked for, so the answer does not change from one day to the next.
- **Different first numbers: one of each.** 1.4.1 and 2.0.0 are both built into the program. Their types are different types: a `Shade` of one is not a `Shade` of the other, and the checker says so if you mix them.
- **Your own line counts as an ask, and may not be lower than what a package needs.** The check names both and tells you which version to write.

### Updates

`lidra update` lists each package that has a newer version, with what changed in what it offers:

```console
$ lidra update
lidra ann/colors 1.2.0, newest 2.0.0
  rule readable: "Text can be read on every shade." is now "Text can be read on light shades."
  new: fn blend(a: Shade, b: Shade) -> Shade
  try: lidra update lidra ann/colors
```

`lidra update lidra ann/colors` takes the newest, rewrites the line and the lock, and checks your program against it. A version that its author withdrew is shown with the reason, and `lidra add` passes over it:

```text
ann/colors 1.2.0 was withdrawn: It calls dark shades light.
```

### The Lidra that a package needs

The `needs lidra` line of a package names the oldest Lidra that can read it. A tool that is older refuses the package and says which version it needs. `lidra publish` refuses a package without the line.

## Where a package is fetched from

| Line | Fetched from |
|---|---|
| `lidra "ann/colors" 1.2.0` | the tag `v1.2.0` of `https://github.com/ann/colors` |
| `lidra "ann/tools/colors" 1.2.0` | the folder `colors` of `https://github.com/ann/tools`, at the tag `colors/v1.2.0` |
| `lidra "ann/colors" 1.2.0 from "https://git.example.com/ann/colors"` | the tag `v1.2.0` of that repository |
| `lidra "ann/colors" 1.2.0 from "../colors"` | that folder, as it is |

Lidra fetches with the Git on your machine, so a private repository works wherever your Git is signed in. Git is never allowed to stop and ask for a password in the middle of a check. Nothing of a package runs while it is fetched, and a package that holds a link, or a file whose name leads out of its folder, is refused. A name without an owner is only good with `from`.

## See also

- [Publishing a package](publishing.md)
- [What a package can do](security.md)
- [The project file](project-file.md)
- [Files, modules and imports](../guide/files-and-modules.md)
- [Views from a package](../screens/package-views.md)
