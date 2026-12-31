---
title: Linux, Windows and macOS
summary: Which systems Lidra 0.2.0 runs on, what differs on Windows, exactly what exists for macOS, and how a program says which systems it must run on.
---

Lidra 0.2.0 runs on Linux and on Windows 11. The same program gives the same answers on both. macOS has code in the tool and the runtime, but no download and no promise.

One rule decides the wording on this page: a system is promised only once Lidra's own tests run there. Elsewhere the tool says once, on each machine, that it is not tested there, and goes on.

## Which systems

| System | State | Not covered |
| --- | --- | --- |
| Linux on x64 and on ARM64, any distribution | Works. Every change is tested on x64 Ubuntu. A quick set of tests runs daily on ARM64 Ubuntu and on Alpine on both chips, and more before a release | 32-bit ARM, RISC-V and other chips |
| Windows 11 on x64 | Works. A quick set of tests runs daily, and all tests before a release | Windows 10, and programs built for ARM. Windows on ARM can run the x64 programs |
| macOS 15 or newer, on Apple silicon | Not promised. See [macOS](#macos) | Macs with Intel |

A program built with `lidra build` runs on the system and the chip it was built on. To have a program for Linux and for Windows, or for x64 and for ARM64, build it once on each.

:::planned
Building for another system than your own, as in `lidra build shop.lid --for windows`, or `--for` the other chip, is designed and not built. So is ARM Windows.
:::

## The same answers everywhere

Three things could make one program answer differently on two systems. Lidra settles each itself:

| Could differ | What Lidra does |
| --- | --- |
| Math: `sin`, `cos` and the like differ between systems in their last digit | It brings its own, so a saved result holds on another machine |
| Line ends | It writes `\n` everywhere. It reads a `.lid` file with Windows line ends, and tidies them away |
| The order of files in a folder | Files are listed by name, not as the system happens to give them |

A program can still ask which system it is on, through `settings.system`, described under [Settings](../library/system.md#settingssystem). No other code differs by system.

## Linux

Lidra runs on x64, and on ARM64 with a 64-bit system: a Raspberry Pi 3 or later, and ARM servers. The distribution does not matter, and the kernel must be Linux 3.2 or newer. The tool itself is static: it loads no library of the system, so it starts with glibc, with musl as on Alpine, on a distribution from 2014 such as CentOS 7, and in an empty container.

:::note
The newest release, 0.1.0, has a download for x64 only, and that one needs glibc 2.34 or newer. The static tool and the download for ARM64 come with the next release. Until then, [build from source](../start/install.md#build-from-source) on such a system.
:::

| | On Linux |
| --- | --- |
| A built program | One file. Whether it needs anything of the system is under [Static programs, and programs of the system](#static-programs-and-programs-of-the-system) |
| To build programs | The `lidra` tool alone, which holds LLVM, its linker and the runtime |
| Clang | Only for programs that import C, Rust or Go libraries: `sudo apt install clang`, or your system's own installer |
| A [window](window.md) | Needs the WebKitGTK 6.0 package, and falls back to the browser without it |
| A [native window](native-window.md) | Needs GTK 4 |
| `Network` | The system's libcurl, 7.66 or newer, looked for when the program starts |
| An app's private files, `files.of_app("Todo")` | Under `~/.local/share` |

### Static programs, and programs of the system

Distributions differ in their C library, the part of the system through which a program opens files and starts tasks. Most have glibc, in versions from many years, and Alpine has musl. One rule decides what a built program does about that: it brings its C library along, unless it uses a library that only the system has.

| The program uses | It is | It runs |
| --- | --- | --- |
| Nothing below: files, tasks, the terminal, a page, serving, other programs | Static | On every Linux of the same chip, also in an empty container |
| Libraries of JavaScript, Python or Java | Static | The same, where Node, Python or Java is |
| `Network` | Of the system | Where the same kind of C library is: glibc 2.17 or newer, or musl 1.2 or newer |
| A [window](window.md) or a [native window](native-window.md) | Of the system | The same |
| Libraries of C, Rust or Go | Of the system, and built with the system's Clang | With the C library of the machine that built it, or a newer one |

A static program holds musl as its C library, and takes its memory from mimalloc, which keeps it as fast as a program of the system. It is about 120 KB larger. Both are under the MIT license, and `NOTICES.md` in the download says what to pass on with a program.

A program of the system is built for the kind of C library that the machine has, glibc or musl. One built on Ubuntu does not start on Alpine, and one built on Alpine does not start on Ubuntu. `lidra build` says so when it makes one:

```console
$ lidra build weather.lid
Built weather
It uses Network, so it runs on Linux with glibc 2.17 or newer.
```

That is the line on a machine with glibc. On one with musl, such as Alpine, it names musl: `It uses Network, so it runs on Linux with musl 1.2 or newer.`

For a program with a library of C, Rust or Go the second line is `It uses a library of C, Rust or Go, so it runs on Linux with the glibc of this machine or a newer one.`, with `musl` in place of `glibc` on a machine that has musl.

`lidra run`, `lidra test` and `lidra build` go by the same rule, so what you test is what you hand on.

A web app opens in a window by default, so it is of the system. With `on page` it is static.

What to know on older and smaller systems:

- A program that uses `Network` starts where libcurl is older than 7.66, as on CentOS 7 and Debian 10, and says there that it needs a newer one.
- An app on a window needs WebKitGTK 6.0, which older distributions do not have. It opens in the browser there.
- The Clang of an old distribution may be too old for libraries of C, Rust and Go.
- `lidra export` works where glibc is. On Alpine it says `lidra export does not work on a Linux with musl yet, such as Alpine. It does on one with glibc.` and writes nothing.
- On ARM64 a program uses nothing that only newer chips have, and runs with memory pages of 4, 16 and 64 KB. A Raspberry Pi 5 has pages of 16 KB.

## Windows

A Lidra program on Windows is an ordinary `.exe`. It needs no Visual Studio, no WSL and nothing installed, except a runtime such as Node when a library uses it.

| Part | On Linux | On Windows |
| --- | --- | --- |
| Tasks | The system's threads | The same calls, from a small library that is built in |
| The page, and serving | Sockets | Winsock |
| `Network` | libcurl | WinHTTP, whose updates come with Windows |
| Other programs and helpers | Started and ended as a group | The same with a job object, so that no helper is left behind |
| What a program is started with | Words | One line of text, which Lidra quotes so that each word arrives as given. Words that a `.bat` or `.cmd` file could not get safely are refused |
| Ctrl-C, closing the window | Signals | Console events, with the same result |
| Terminal views | The terminal's own codes | The same codes, once Lidra has turned them on |
| `files.of_app("Todo")` | `~/.local/share` | `%APPDATA%` |

**Files.** Names are written with `/` everywhere. Long paths and every letter work. A name that Windows cannot hold, such as `a:b` or `con`, gives a `FileError` there. `lidra check` cannot see such names in advance. A folder opened with `inside` holds on Windows as well: links that lead out of it are refused, of every kind that Windows has.

**To build programs** you need nothing but the `lidra` tool. Clang is only for programs that import C, Rust or Go libraries: `winget install MartinStorsjo.LLVM-MinGW.UCRT`. Sealing a library needs a few more tools, and `lidra check` names what is missing.

**Libraries of other languages** work as elsewhere, with these differences:

| Language | On Windows |
| --- | --- |
| C, sealed | The system does not catch a reach outside the library's memory there, so the code checks each one itself |
| C, taken `from system` | Windows has no shared place for headers and libraries, so `lidra check` says that the library is not there. A library that comes as source works |
| Rust | Built for `x86_64-pc-windows-gnullvm`, whatever Rust itself is built for. Run `rustup target add x86_64-pc-windows-gnullvm` once |
| Go, with `unsafe` | Such a program has 60 MB for its deepest calls, not 512, because Go refuses larger stacks there |
| Java | What a library prints goes to standard error |

**Not on Windows in 0.2.0:** `lidra export`, which says "lidra export does not work on Windows yet. It does on Linux." Compiling JavaScript libraries into a `.wasm` file has not been tried there.

:::why
A Windows program is built with MinGW and Microsoft's UCRT, not with Visual Studio's tools, which need gigabytes from Microsoft that Lidra may not pass on. Running only inside WSL was rejected, because a program could then not be handed to somebody with an ordinary PC.
:::

## macOS

macOS is not a supported system in Lidra 0.2.0. This is exactly what exists:

| Part | On macOS in 0.2.0 |
| --- | --- |
| A download | None. The install script and `lidra upgrade` say that there is no download for the system |
| The tool | Its source has the branches for macOS, and builds there from source. Its quick tests passed there once. They run only when a person starts them, not on every change |
| A note | The tool says once on each machine: "Lidra is not tested on macOS yet. It goes on, and may fail in ways of its own." |
| Building programs | Through an installed Clang (`xcode-select --install`). The LLVM inside the tool has not been tried for linking there |
| An app as a page | Written: the browser is opened with `open` |
| An app `on window` | Opens in the browser, and says that it cannot open a window of its own on this system yet |
| An app `on native window` | Says that Lidra cannot use the controls of macOS yet, and ends |
| An app with no `on` line | Opens in the browser |
| `lidra build --sign` | Written, through `codesign` and Apple's notary service. Tried only with stand-ins for those tools |
| `files.of_app("Todo")` | `~/Library/Application Support` |
| Building for the iPhone | [Not built](ios.md) |

:::planned
A window drawn by WKWebView, a native window with AppKit, a download, and tests on every release are designed for macOS. None is in Lidra 0.2.0.
:::

## Which systems a program runs on

`lidra check` names a system only when something is in the way:

```console
$ lidra check shell.lid
OK: 1 goal, 1 function, 0 tests
zlib runs in a helper, since it is the system's own and there is no source to seal
native: linux, mac. not windows: c "zlib" is not there (shell.lid:5). page: no, it has no Screen and 1 more. wasm: no, zlib cannot be sealed (shell.lid:5).
```

Here the program imports a C library `from system`, which Windows does not have. The check knows this from the package, not by trying: a C library taken from the system is not there on Windows, and npm's packages name the systems they support.

If your program must run on all three, say so in [the project file](../packages/project-file.md). Then the check refuses anything that cannot:

```lidra
project Shell
  builds linux, mac, windows
  c "zlib" from system
```

```console
$ lidra check shell.lid
shell.lid:5:1: c "zlib" is not there on windows, and project.lid says that the program must run there
  import zlibVersion from c "zlib" for Shell
  ^
  goal Shell: Say which zlib this machine has.
```

With the `builds` line, `lidra build` makes the program for the system it runs on, and lists the other systems named as still to be built there.

## Getting and upgrading Lidra

One line in a terminal installs Lidra on Linux and on Windows. It needs no administrator, and nothing else has to be installed first. The lines, and what the installer changes, are on [Install Lidra](../start/install.md).

| Command | Does |
| --- | --- |
| `lidra version` | Prints the version, such as `lidra 0.2.0` |
| `lidra upgrade` | Reads the newest release, fetches its file, compares its fingerprint, starts the new tool once, and only then puts it in the old one's place. If a step fails, the old one stays |

The environment variable `LIDRA_FROM` names another address to fetch releases from, such as a company's own copy.

## How Lidra is tested

| When | What is tested |
| --- | --- |
| Every change | All tests, on Linux |
| Once a day, if something changed | A quick set, on Windows: every example is built and run, with each test of files, programs, tasks, the terminal and the page |
| Before a release | All tests, on Linux and Windows. Then a person tries it for ten minutes on a real PC |
| Only when a person starts it | macOS |

What each example and each `lidra test` prints on Linux is kept, and compared letter by letter with what the other systems print. That is how "the same answers" is held.

## See also

- [Install Lidra](../start/install.md).
- [Giving your program to someone](distributing.md): signing, and what must be beside a program.
- [How code becomes a program](compilation.md): what the tool holds.
- [Where a library runs](../interop/where-libraries-run.md).
- [What works today](../project/stability.md).
- [License](../project/license.md).
