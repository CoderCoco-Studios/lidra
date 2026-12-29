---
prefix: CARRIED
---
# Libraries that a package brings along

Status: approved by the owner as a part of [calling Lidra from other languages](../called/called-design.md). Built, and tried on Linux only.

## Context

A Lidra library may import libraries in other languages. A package that `lidra export` writes holds them too, so its users install one thing. How it holds one
goes by where the library runs in a [program](../libraries/libraries-design.md).

| The library | In a package | The machine needs |
|---|---|---|
| C, Rust or Go, sealed | A part of the package's own native library or WebAssembly file | Nothing |
| C with `unsafe` | The same, as it is | Nothing |
| JavaScript, Python or Java | A helper, with the packages that it uses | Node, Python or Java |
| C, Rust or Go that cannot be sealed | A helper | Nothing |
| The system's own copy, with `unsafe` | `lidra export` refuses, and says which import that is | |

## Libraries inside

- **A crash is an error of the call**, such as `CError`. The next call starts the library anew.
- **What a call lent to it or holds in it** is let go of when that call ends, also when a bug cuts it short.
- **A big list that Python keeps an array over** is the exception. The array stays as it was after the call, until Python lets go of it.
- **It makes one call at a time**, so other threads wait for their turn.
- **Each use of its memory is checked**, which costs some speed: a program catches a signal in place of that, but signals belong to the caller's program.
- **All its names are hidden**, so two packages in one program can each bring their own copy.

## Helpers

A helper runs beside the caller's program, as it does for a [program](../js/js-design.md).

- **It starts at the first call that needs it**, and ends with the caller's program. After a `fork` the copy starts its own, with lists of its own.
- **Its files are inside the package.** The first call unpacks them into the user's cache folder, under a name made from what they hold, so a later run finds them there.
- **The runtime is the machine's own.** Where it is missing, the call fails with the import's error, such as `JSError`, which says what to install.
- **In JavaScript** the package is an add-on for Node, and a function that can reach a helper gives a promise.

A function given to a library, in either form, may call the package again while the library waits.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Libraries inside | Sealed, with checks in the code | Caught signals, as in a program | They belong to the caller's program |
| Files of a helper | One block in the library, unpacked when needed | Files beside the library | A static library, a jar and a Go module have no place beside them |
| The runtime | The machine's own | One inside the package | Node alone is about 100 MB |

## Open Questions & Future Decisions

### Deferred
1. A library of the system's own, linked on the user's machine.
