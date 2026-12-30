---
title: Environment variables and files
summary: Every environment variable that the lidra tool and built programs read, and every file and folder the tool reads or writes.
---

The `lidra` tool has no settings file and no global options. What it does is decided by the command, by the program's own files, and by a small number of environment variables. This page lists all of them, and every file and folder that the tool reads or writes, so that you know what belongs in version control, what can be deleted, and what a build server must provide.

## Environment variables the tool reads

### Lidra's own

| Variable | Read by | Value | Effect |
| --- | --- | --- | --- |
| `LIDRA_ON` | `lidra run`, and built programs | A place: `page`, `window`, `native window`, `terminal` or `lines` | Where an app with a screen runs, when `--on` is not given. See [lidra run](run.md#where-an-app-opens) |
| `LIDRA_CACHE` | Every command, and exported libraries | A folder | Lidra's cache folder, in place of the usual one. See [The cache folder](#the-cache-folder) |
| `LIDRA_DEBUGGER` | `lidra debug` | The name or path of a debugger | The debugger to start, in place of the first of GDB and LLDB that is installed |
| `LIDRA_VALGRIND` | `lidra test --race` | The name or path of Valgrind | The program that watches a ready-built library for data races, in place of `valgrind` |
| `LIDRA_ANDROID_KEY` | `lidra build --android`, `lidra run --on phone` | A file | The key store that signs the Android app, in place of `android.jks` in Lidra's data folder |
| `LIDRA_FROM` | `lidra upgrade` | An `https` address | A mirror that holds the same files as Lidra's releases page |
| `LIDRA_GITHUB` | `lidra find` | An address | Where packages are searched, in place of `https://api.github.com` |
| `LIDRA_KEEP` | Commands that build the program: `run`, `build`, `debug` | A file to write | Keeps the LLVM code that Lidra made for the program, as text. For reporting a fault in Lidra |

### Of other tools

| Variable | Read by | Effect |
| --- | --- | --- |
| `PATH` | Every command | Where the tool finds what it starts: Clang, Git, `curl`, `tar`, Node and npm, Python, Java and Maven, Cargo, Go, a debugger |
| `WASI_SDK_PATH` | `--page`, `--wasm`, `--on web`, `test --wasm`, `export ... js`, and sealed libraries | The folder of a WASI SDK, whose Clang then builds WebAssembly. Without it the tool uses the system's Clang |
| `ANDROID_HOME`, `ANDROID_SDK_ROOT` | `build --android`, `run --on phone` | The folder of the Android SDK. Without them the tool looks in the usual places: `~/Android/Sdk`, `~/Library/Android/sdk`, `%LOCALAPPDATA%\Android\Sdk` |
| `ANDROID_NDK_HOME` | The same | The NDK, in place of the newest one inside the SDK |
| `BROWSER` | `run --on web`, and an app that opens a page | The browser that shows the page. On Linux `xdg-open` heeds it, and on Windows Lidra starts the program it names |
| `HOME`, `USERPROFILE`, `XDG_CACHE_HOME`, `XDG_DATA_HOME`, `LOCALAPPDATA`, `APPDATA` | Every command | Where your own folders are. See [Files in your home folder](#files-in-your-home-folder) |
| `TMPDIR` on Linux and macOS, `TMP` or `TEMP` on Windows | Every command | The system's temporary folder, where programs are built |
| The names in a recording's `keys` | `lidra record` | The secrets that tests send to the real service. See [lidra record](speed-record.md#keys) |

The language tools that Lidra starts read their own variables, such as npm's registry settings or Cargo's, as they always do. Go is the exception: Lidra clears `GOOS`, `GOARCH`, `GOFLAGS`, `GOWORK`, `GO111MODULE` and `CGO_ENABLED` for the Go tool, so that a setting of your shell cannot change what a program is built from.

### Set by the tool, not by you

The tool passes work to the programs it builds through variables of its own. They are listed so that you recognize them. Setting them yourself has no supported effect.

| Variable | Set for | Carries |
| --- | --- | --- |
| `LIDRA_TRIES`, `LIDRA_SEED` | The test program | `--tries` and `--seed` |
| `LIDRA_ORDERS`, `LIDRA_ORDER`, `LIDRA_ORDERS_FROM` | The test program | `--orders`, `--order`, and where new orders start |
| `LIDRA_LIMIT` | The test program | `--limit`, in seconds |
| `LIDRA_SAVE`, `LIDRA_RECORD` | The test program | The saved result to write, and the recording to make |
| `LIDRA_SAW`, `LIDRA_WATCHED` | The test program and library helpers | Where they note what libraries gave back, and what a race watch found |
| `LIDRA_STARTED` | `lidra run`, when the MCP server starts it | A file that marks the moment the program itself starts, so that building does not count toward its time limit |
| `LIDRA_ONLY_SEALED` | A command that tries a package somebody else wrote | Makes the command do nothing for a program with a library that is not sealed |
| `LIDRA_HOLD`, `LIDRA_FOR` | The build of the `lidra` tool itself | Nothing that concerns a program |

## Environment variables a built program reads

A program that `lidra build` wrote has no `lidra` beside it, and reads these by itself:

| Variable | Effect |
| --- | --- |
| `LIDRA_ON` | The place where the app opens, in place of the first in its `on` line. A value that the app does not list ends the program with exit status 2 and a message that names the places it runs on. For an app with no `on` line, it takes `page` or `window`, and only `page` when the app has a view drawn by JavaScript or a library with `access Browser` (in Lidra 0.2.0, only `page`) |
| `LIDRA_BY_LINE` | When set to anything, `terminal.print` sends each line at once, also into a pipe. Without it, output into a pipe or a file is gathered and sent in blocks, which is faster |
| `NO_COLOR` | When set and not empty, a terminal view uses no colors |
| `TERM`, `COLORTERM` | How many colors a terminal view uses: none for `TERM=dumb`, all for `COLORTERM=truecolor` or `24bit`, 256 where `TERM` says so, and the basic colors otherwise |
| `TZ` | The time zone of `Clock`, in place of the system's: a zone's name such as `Europe/Berlin`, or the path of a zone file |
| `BROWSER` | On Windows, the browser that an app opens its page in |
| `PATH` | Where the program finds the runtime that a library needs, such as Node, and the programs it starts through `Programs` |
| `HOME`, `XDG_DATA_HOME`, `APPDATA` | Where the program's own private files are. See [Files](../library/files.md) |
| `XDG_STATE_HOME`, `LOCALAPPDATA` | Where a window keeps its size between runs |
| Any other | Read only when the program asks, with `settings.variable("NAME")`. See [Clock, random, environment and the rest](../library/system.md) |

A program reads its environment only through `Settings`, which `main` must be handed. A function that was not given `Settings` cannot see a variable. See [Access](../guide/access.md).

### Seeing LIDRA_BY_LINE

This program prints a line, waits two seconds and prints another:

```lidra
goal Lines "Print two lines with a wait between them."

module Lines for Lines

fn main(terminal: Terminal, clock: Clock) {
  terminal.print("first")
  clock.wait(2.seconds)
  terminal.print("second")
}
```

Into a pipe, both lines arrive together at the end. With `LIDRA_BY_LINE` set, the first arrives two seconds before the second. Set it when another program reads the output while yours runs.

### Seeing LIDRA_ON

```console
$ lidra build counter.lid
Built counter
$ printf '2\n' | LIDRA_ON=lines ./counter
Counter
Count: 0
[1] Less
[2] More
Count: 1
$ LIDRA_ON=nowhere ./counter
This program does not run on nowhere. It runs on terminal, page, window or lines.
```

## Files beside the program

Everything a program is made of lives in its folder. Nothing about it is kept anywhere else.

| File or folder | What it is | Written by | In version control |
| --- | --- | --- | --- |
| `<name>.lid` | A source file. Its name is its module's name in small letters, with `_` between words | You, and `lidra check` for the layout | Yes |
| `<name>.tests.lid` | The tests file of `<name>.lid`. See [Tests files and long tests](../testing/tests-files.md) | You, and `lidra check` | Yes |
| `project.lid` | The project file: packages, runtimes, what is built and exported. See [The project file](../packages/project-file.md) | You, `lidra add`, `remove`, `update`, `publish --withdraw`, and `lidra check` for the layout | Yes |
| `packages.lock` | The exact version and fingerprint of every package, with those each needs | The package commands, and any command that fetches | Yes |
| `typings/<library>.<language>.types.lid` | What a library of another language takes and gives. See [Typings files](../interop/typings.md) | `lidra check`, the first time, and you | Yes |
| `recordings/<name>.json` | What a real service answered. See [Recordings and saved results](../testing/recordings.md) | `lidra record` | Yes |
| `saved/<name>.txt` | A saved result that tests compare with | `lidra test --save` | Yes |
| `.lidra/` | What the tool remembers. See below | Most commands | No |

:::planned
Lidra 0.2.0 reads the project file under the name `packages.lid`.
:::

### The .lidra folder

| File | Holds | Written by |
| --- | --- | --- |
| `.lidra/<name>.passed` | The fingerprint of each test that passed, and what each test ran | Every command that runs tests |
| `.lidra/typings.passed` | Which typings were held to their library's own types | Commands that check a program with libraries |
| `.lidra/<name>.speeds` | The last time of each `speed` on this machine | `lidra speed` |
| `.lidra/saw` | What tests saw each library function give back | Commands that run tests of a program with libraries |

The folder only saves time and keeps notes. When it is missing, damaged or cannot be written, the tool runs the tests it cannot account for and carries on. Delete it whenever you like. Keep it out of version control with a line `.lidra/` in `.gitignore`: `lidra publish` refuses a package that has it committed.

### What commands write on request

| File or folder | Written by |
| --- | --- |
| `<name>`, or `<name>.exe` on Windows | `lidra build` |
| `<name>.js/` and the like, beside a built program | `lidra build`, for a library that runs in a runtime beside the program |
| `<name>_window/` | `lidra build` on Windows, for an app with the system's own controls |
| `<name>_page/` | `lidra build --page` |
| `<name>.wasm` | `lidra build --wasm` |
| `<name>.apk`, `<name>.aab` | `lidra build --android` |
| `<name>_c/`, `<name>_js/`, `<name>_python/`, `<name>_java/`, `<name>_rust/`, `<name>_go/` | `lidra export` |
| `<name>.cover.html` | `lidra cover --page` |
| The file named after `--lcov` or `--junit` | `lidra cover --lcov`, `lidra test --junit` |

These are results. Whether they go into version control is your decision, and usually they do not.

A file that the tool keeps is written under another name first, ending in `.half`, and then renamed, so that no command ever reads half a file. Such a file left behind by a run that was killed can be deleted.

## Files in your home folder

### The cache folder

Lidra fetches and builds some things once for the whole machine: the packages of every program, the tools it needs for JavaScript, and the runtime that every program is linked with.

| System | The cache folder |
| --- | --- |
| Linux | `$XDG_CACHE_HOME/lidra`, or `~/.cache/lidra` |
| macOS | `~/Library/Caches/lidra` |
| Windows | `%LOCALAPPDATA%\lidra` |

`LIDRA_CACHE` names another folder on every system.

| In it | Holds |
| --- | --- |
| `js/`, `python/`, `java/`, `rust/`, `go/`, `c/` | The packages of each language, and what Lidra builds from them: helpers, sealed libraries, bridges |
| `runtime/` | The runtime of Lidra programs, compiled once for each kind of build |
| `tools/` | Tools that Lidra fetches when a program first needs them, such as esbuild and Porffor for JavaScript libraries |
| `types/`, `compiled/`, `views/`, `page/`, `android/` | What was worked out or built from libraries for typings, for `.wasm` files, for views and pages, and for Android |
| `called/` | What a library made by `lidra export` unpacks when another language loads it |

Nothing in the cache folder is the only copy of anything. Deleting it costs time and network on the next run, and nothing else. Packages are held there under their fingerprints, so two programs that use the same version share it, and a program's folder has no `node_modules`.

### Other folders

| File or folder | What it is |
| --- | --- |
| `android.jks`, in `$XDG_DATA_HOME/lidra` or `~/.local/share/lidra` on Linux, `~/Library/Application Support/lidra` on macOS, `%APPDATA%\lidra` on Windows | The key that signs your Android apps, made at the first build. Keep a copy: a phone takes a new version of an app only when it is signed with the same key |
| `<app>.window`, in `$XDG_STATE_HOME/lidra` or `~/.local/state/lidra` on Linux | The size of an app's window, kept by the app between runs |
| A program's private files | Where a built program keeps what it saves through `Files`. See [Files](../library/files.md) |

## Temporary files

Each command that builds a program does so in a folder of its own, `lidra-<number>-<number>`, in the system's temporary folder. Only your user can read it. The folder is removed when the command ends, also when it fails. `lidra run` removes it as soon as the program has started on Linux and macOS, so that stopping the program with Ctrl+C leaves nothing.

`lidra upgrade` works in a folder `.lidra-upgrade-<number>` beside the tool itself, and removes it.

## What a build server needs

- The `lidra` tool. Nothing else for a program that uses no library of another language.
- The program's folder as it is in version control, with `packages.lock`, `typings`, `recordings` and `saved`.
- For libraries: the tool of each language used, and network to fetch packages, or a cache folder that holds them. Keeping the cache folder between runs saves the fetching.
- For `--page`, `--wasm` and `--android`: the tools that [lidra build](build.md#what-each-option-needs) lists.
- No secrets. Tests answer from recordings, and only `lidra record` needs a key.

`lidra test file.lid --all --junit report.xml` runs every test and writes a report that build servers read. See [lidra test](test.md).

## See also

- [The lidra command](overview.md)
- [lidra run](run.md)
- [The project file](../packages/project-file.md)
- [Clock, random, environment and the rest](../library/system.md)
- [Files](../library/files.md)
- [Install Lidra](../start/install.md)
