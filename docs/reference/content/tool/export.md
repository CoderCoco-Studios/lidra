---
title: lidra export
summary: Reference for lidra export, which writes a package with what a Lidra file exports, for C, JavaScript, Python, Java, Rust or Go to call.
---

## Synopsis

```console
$ lidra export <file>.lid c | js | python | java | rust | go
```

## Description

`lidra export` turns a Lidra file into a package for another language. The package holds everything the file marks with `export`: functions, types and errors, under names in that language's own style. It looks like any other package of that language, and whoever uses it needs neither Lidra nor a C compiler, with the one exception of Go, whose own tool builds the native part.

The command works in four steps:

1. It checks the program and runs the tests that a change could affect, as every command does.
2. It checks that everything exported can be given to the language asked for, and reports what cannot.
3. It builds the library and writes the package into a folder beside the file, named `<file>_<language>`.
4. It tries the package in that language: it sends awkward values of each exported type through the package and back, and says how many.

The file needs no `main`. A rule without a test is a warning on standard error and does not stop the export.

[Calling Lidra from other languages](../interop/export.md) teaches what to export and how each type crosses over. [Exported packages, language by language](../interop/export-languages.md) shows the package of each language in use. This page is the reference for the command.

### What each language gets

| Language | Folder | Holds |
| --- | --- | --- |
| `c` | `<file>_c` | A header, `<file>.h`, and for each system built on, a folder with a library to link and one to load |
| `js` | `<file>_js` | An npm package with TypeScript types. Inside is one WebAssembly file, or a native add-on for Node when the library must wait or reach outside |
| `python` | `<file>_python` | A wheel with type hints |
| `java` | `<file>_java` | A jar, and a jar with its sources |
| `rust` | `<file>_rust` | A crate |
| `go` | `<file>_go` | A module |

A native package holds the systems it was made on. Running `lidra export` on another system adds that system to the same folder.

### Name and version

Without a project file, the package has the module's name and version `0.1.0`. [The project file](../packages/project-file.md) can give the version, and a name for each language:

```text
project Prices
  version 1.2.0
  exports python "shop-prices"
  exports java "com.example:shop-prices"
```

With an `exports` line, `lidra check` and `lidra test` also check that the file can be exported to that language, on every run, and say so in their summary.

:::note
`lidra export` works on Linux. On Windows the command says that it does not work there yet.
:::

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | The file whose exports become the package. Required |
| The language | One of `c`, `js`, `python`, `java`, `rust` and `go`. Required. One language for each run |

## Options

`lidra export` has no options.

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| The folder `<file>_<language>` beside the file | No | The package |
| `.lidra/<file>.passed` | Yes | The tests that passed |
| The cache folder | Yes | Runtimes, built once and kept |

The command needs the tools of the language it exports to, to build the package and to try it: a C compiler for all of them, and Node, Python, a JDK, Cargo or Go for the language asked for. A package for `js` that holds WebAssembly needs the tools that build WebAssembly, which [`lidra build`](build.md#what-each-option-needs) lists.

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | The package was written and tried |
| 1 | A problem in the program, a failing test, or something exported that the language cannot be given |
| 2 | The language is unknown or missing, a tool that the export needs is not installed, or the package could not be built or tried |

## Examples

The examples use `prices.lid`:

```lidra
goal Prices "Work out what an order costs."
  rule never_negative "A total is never below zero."

module Prices for Prices

export type Line {
  name: Text
  price: Decimal
  count: Int
}

export error NoLines "An order has one line or more."

export fn total(lines: List<Line>) -> Decimal fails NoLines
  keeps never_negative
{
  if lines.is_empty() { fail NoLines }
  lines.map(fn(line) { line.price * line.count })
    .sum()
    .within(low: 0, high: 1000000)
}
test never_negative: total([Line(name: "Refund", price: -2, count: 1)]) == 0
test total([Line(name: "Tea", price: 2.50, count: 3)]) == 7.50
test total([]) fails NoLines
```

### Export to each language

```console
$ lidra export prices.lid c
Wrote prices_c
Tried it in C with 10 values of its types.
$ lidra export prices.lid python
Wrote prices_python
Tried it in Python with 10 values of its types.
$ lidra export prices.lid java
Wrote prices_java
Tried it in Java with 10 values of its types.
$ lidra export prices.lid rust
Wrote prices_rust
Tried it in Rust with 10 values of its types.
$ lidra export prices.lid go
Wrote prices_go
Tried it in Go with 10 values of its types.
```

The folders hold:

```text
prices_c/prices.h
prices_c/linux-x64/libprices.a
prices_c/linux-x64/libprices.so
prices_python/README.md
prices_python/prices-0.1.0-py3-none-manylinux_2_17_x86_64.whl
prices_java/README.md
prices_java/prices-0.1.0.jar
prices_java/prices-0.1.0-sources.jar
prices_rust/Cargo.toml
prices_rust/README.md
prices_rust/build.rs
prices_rust/src/
prices_go/go.mod
prices_go/prices.go
...
```

The header for C starts with the goal of the file, so the reason travels with the code:

```c
/* Prices 0.1.0. Work out what an order costs.

   A call gives NULL when it worked, and otherwise an error, whose kind says which.
   A result that is a pointer, and an error, last until prices_free. What a call is given is
   copied, so it can change or go as soon as the call is over. */
```

### With a name and a version

With the project file shown above, the check says what each language named there can be given, and the wheel takes its name and version from the file:

```console
$ lidra check prices.lid
OK: 1 goal, 1 function, 3 tests (unchanged)
exports java: yes.
exports python: yes.
$ lidra export prices.lid python
Wrote prices_python
Tried it in Python with 10 values of its types.
```

```text
prices_python/README.md
prices_python/shop_prices-1.2.0-py3-none-manylinux_2_17_x86_64.whl
```

### An unknown language

```console
$ lidra export prices.lid ruby
lidra export writes a package for c, js, python, java, rust or go, not for ruby.
```

### Missing tools

```console
$ lidra export prices.lid js
what builds WebAssembly is not all here: 'bits/wordsize.h' file not found
  try: sudo apt install lld wasi-libc libclang-rt-dev-wasm32, or set WASI_SDK_PATH to the folder of a WASI SDK
```

## See also

- [Calling Lidra from other languages](../interop/export.md)
- [Exported packages, language by language](../interop/export-languages.md)
- [The project file](../packages/project-file.md)
- [lidra build](build.md)
- [How types cross over](../interop/types.md)
