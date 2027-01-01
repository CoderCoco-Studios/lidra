---
title: lidra build
summary: Reference for lidra build, which checks a program and writes it as a native program, a web page, a .wasm file or an Android app.
---

## Synopsis

```console
$ lidra build <file>.lid
$ lidra build <file>.lid --native | --page | --wasm | --android
$ lidra build <file>.lid --sign | --debug
```

## Description

`lidra build` checks the program, runs the tests that a change could affect, and writes what the program is built as beside the file. With no option and no `builds` line in the project file, that is one native program for the computer the command runs on.

A built program contains no tests and runs none. It needs neither `lidra` nor a compiler on the machine where it runs. If it uses a library that runs in a runtime, such as a JavaScript library that runs in Node, `lidra build` says what another machine needs.

Nothing is written when the checker finds a problem, when a test fails, or when the program has no `main`. A rule without a test is a warning on standard error and does not stop the build.

### What is built

| Built as | Asked for with | Written beside the file | For |
| --- | --- | --- | --- |
| A native program | No option, or `--native` | `<file>`, or `<file>.exe` on Windows | The system and processor the command runs on |
| A web page | `--page` | The folder `<file>_page` | A program with a `system.Screen`. Any web host can give the folder out. See [The browser](../platforms/browser.md) |
| WebAssembly for the command line | `--wasm` | `<file>.wasm` | A program without a `system.Screen`. It runs in Wasmtime, Node and similar tools on any system. See [WebAssembly](../platforms/webassembly.md) |
| An Android app | `--android` | `<file>.apk`, and `<file>.aab` for Google Play | An app that lists `phone` among its places. See [Android](../platforms/android.md) |

An existing file or folder of the same name is replaced.

On Windows, an app that uses the system's own controls is written into a folder of its own, `<file>_window`, with the files it needs, and the command says that the program needs the folder it is in.

### The `builds` line

A `builds` line in [the project file](../packages/project-file.md) lists what the program is built as, so that the command needs no options:

```text
project Todo
  app "com.example.todo" 1.2.0
  builds native, page, android
```

| Word | `lidra build` makes |
| --- | --- |
| `native` | A program for the computer it runs on |
| `linux`, `mac`, `windows` | The same, on a computer with a system in the list. Not beside `native` |
| `page` | The page folder |
| `wasm` | The `.wasm` file |
| `android` | The Android app |

- With a `builds` line, `lidra build` makes everything in it, or nothing: every part is built before the first file is put beside the program.
- With no line, it is as if the line were `builds native`.
- `--native`, `--page`, `--wasm` or `--android` makes only that for one build. It need not be in the line.
- Systems in the line that are not the one the command runs on are listed at the end as still to be built there.
- `--sign` and `--debug` make only the program for this computer.

`lidra check` reads the same line and refuses code that cannot run where the line says. See [lidra check](check.md#what-the-project-file-adds).

:::why
What a program is built as is a fact about the program, so it is written once, in the project file, where every agent and every build server reads the same thing. With no line, a new program still builds with one short command, as with Cargo and Go.
:::

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | The file that holds `main`, or a file that imports it. Required. It takes no words after it |

## Options

At most one option is given.

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--native` | None | Off | Makes only the native program for this computer, whatever the `builds` line says. |
| `--page` | None | Off | Writes the folder `<file>_page`, which any web host can show as a page |
| `--wasm` | None | Off | Writes one `.wasm` file for the command line of any system |
| `--android` | None | Off | Writes an app that Android phones install |
| `--sign` | None | Off | Builds the native program and signs it with your certificate, on macOS and Windows |
| `--debug` | None | Off | Builds the native program with the lines and names that a debugger shows, and without the optimizations that would hide values from it |

### What each option needs

| Option | Needs on the machine that builds |
| --- | --- |
| None | Nothing but `lidra`. Clang is needed only for programs that import C, Rust or Go libraries |
| `--page`, `--wasm` | The tools that build WebAssembly: `lld`, `wasi-libc` and the WebAssembly runtime library of Clang, or a WASI SDK named by `WASI_SDK_PATH` |
| `--android` | An Android SDK with build tools, a platform and the NDK, found through `ANDROID_HOME`, and a JDK. The project file must give the app an identity and a version: `app "com.example.todo" 1.0.0` |
| `--sign` on macOS | A "Developer ID Application" certificate in the keychain, and notary credentials stored under the name `lidra` |
| `--sign` on Windows | `signtool` from the Windows SDK in `PATH`, and a certificate for signing code in your certificate store |

`--sign` never takes a password or a key file on the command line: the certificate comes from the system's own store. On Linux there is nothing to sign, and the option is refused.

The first Android build makes a key of your own and says where it is. Keep a copy of it: a phone takes a new version of an app only when it is signed with the same key. See [Giving your program to someone](../platforms/distributing.md).

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| `<file>` or `<file>.exe` | No | The native program |
| `<file>.js`, and the like for other runtimes | No | A folder with the packages of a library that runs beside the program |
| `<file>_page/` | No | With `--page` |
| `<file>.wasm` | No | With `--wasm` |
| `<file>.apk`, `<file>.aab` | No | With `--android` |
| The Android key, `android.jks` in Lidra's data folder | Yes | The first time. See [Environment variables and files](environment.md#files-in-your-home-folder) |
| `.lidra/<file>.passed` | Yes | The tests that passed |
| The cache folder | Yes | Runtimes and libraries, built once and kept |

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | Everything asked for was built |
| 1 | A problem in the program, a failing test, no `main`, or code that cannot run where it is built for |
| 2 | An option is unknown, two options were given, a tool that the build needs is missing, or the tool could not write the result |

## Examples

### A native program

```console
$ lidra build greet.lid
Built greet
$ ./greet Ann
Hello, Ann!
```

The program is one file. It runs without `lidra`:

```console
$ ./greet
Give a name or more.
```

That run ends with exit status 1, which `main` gives to `system.exit`.

### A program of the system, on Linux

On Linux a native program is static, with its C library inside, unless it uses `system.Network`, a window, a native window or a library of C, Rust or Go. For such a program the command prints a second line that says which use it is and where the program runs:

```console
$ lidra build weather.lid
Built weather
It uses Network, so it runs on Linux with glibc 2.17 or newer.
```

See [Static programs, and programs of the system](../platforms/systems.md#static-programs-and-programs-of-the-system).

### For a debugger

```console
$ lidra build greet.lid --debug
Built greet
```

See [lidra debug](debug.md) for running a program in a debugger in one step.

### A program with a library beside it

```console
$ lidra build blog.lid
Built blog
Another machine needs Node 22.24 or newer, and the folder blog.js beside the program.
```

### The wrong kind of program

A page shows a `system.Screen`, and a `.wasm` file for the command line has none. The checker says which option fits:

```console
$ lidra build greet.lid --page
greet.lid:13:4: a web page shows a Screen, and this program has none
  fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
     ^
  try: lidra build greet.lid --wasm
  module Greet: Greet whoever is named on the command line.
$ lidra build counter.lid --wasm
counter.lid:28:9: a .wasm file for the command line has no Screen
  fn main(screen: system.Screen) { screen.run(Front) }
          ^
  try: lidra build counter.lid --page
  app Counter: Count things, one press at a time.
```

### An app that does not list phone

```console
$ lidra build counter.lid --android
counter.lid:1:1: this app does not say that it runs on a phone
  app Counter on terminal, page, window "Count things, one press at a time."
  ^
  try: add phone to its layers, after on
  app Counter: Count things, one press at a time.
```

### Missing tools

```console
$ lidra build greet.lid --wasm
what builds WebAssembly is not all here: 'bits/wordsize.h' file not found
  try: sudo apt install lld wasi-libc libclang-rt-dev-wasm32, or set WASI_SDK_PATH to the folder of a WASI SDK
$ lidra build greet.lid --sign
Programs are signed on macOS and Windows alone, and Linux asks for no signature.
  try: the same without --sign
```

Both end with exit status 2.

## See also

- [The project file](../packages/project-file.md)
- [How code becomes a program](../platforms/compilation.md)
- [Giving your program to someone](../platforms/distributing.md)
- [WebAssembly](../platforms/webassembly.md)
- [lidra run](run.md)
- [lidra export](export.md)
