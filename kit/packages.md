# Packages written in Lidra

A package is a folder of Lidra files in a repository on GitHub. Its name is where it is: `ann/colors`.

## Use one

1. `lidra find color` lists packages. `lidra add lidra ann/colors` writes the newest version into
   `packages.lid`. After the name can stand a version, or `from` and a folder.
2. `lidra guide lidra ann/colors` shows what it offers, with its goals and rules.
3. `import shade, Shade from lidra "ann/colors" for Paint`. For another of its modules:
   `from lidra "ann/colors" module "Palettes" for Paint`.

- **Its functions** are like your own: they fail with the errors that they list, and reach only
  what you hand them.
- **What it brings** from other languages has to be allowed. `lidra check` names the library and
  the line to put under the import, such as `access Files`. Tell the person what you allowed.
- **`lidra update`** lists newer versions with what they change. A rule that says something else
  now can break a program that still builds, so read it.

## Make one

`packages.lid` in its folder:

    packages for Colors
      publishes "ann/colors" 0.1.0
        license "MIT"
        module Palettes
      needs lidra 0.1

- **Others see** what the first line's module exports, and that of each `module` line. A function
  that others see needs its types and errors exported too.
- **Rules count.** Whoever uses the package reads its goals and rules, so write them for them.
- **An app** cannot be in a package. Views can.
- **`lidra publish`** runs every test, shows what changed since the last version, and names the lowest
  honest number for the new one. It sends nothing.
- **`lidra publish --now` cannot be undone.** Show the person what `lidra publish` said, and run it only
  after they said yes to that version. Never choose the license for them.
- **A bad version**: `lidra publish --withdraw 1.3.0 "why"`, then publish the next one.
