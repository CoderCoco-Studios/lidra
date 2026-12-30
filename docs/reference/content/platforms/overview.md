---
title: Where a program runs
summary: The places an app can open, how one is picked, the --on flag and LIDRA_ON, and what each place and each build output supports.
---

A Lidra program is written once and runs in several places. A program whose `main` asks for a `Terminal` is a command-line program. A program whose `main` asks for a `Screen` is an app, and the same views can be shown as a page in the browser, in a window of the app's own, with the system's own controls, as rows of characters in a terminal, or on a phone. No view names the place it is drawn in, and no code asks which place it got.

This page explains the places, the rule that picks one when an app starts, and the outputs that `lidra build` writes. Each place and each output has a page of its own in this section.

## Places

A place is what draws an app's screen and reports what the person did. The tool's own messages call a place a layer.

| Place | What draws the screen | Page |
| --- | --- | --- |
| `page` | The person's browser | [The browser](browser.md) |
| `window` | A window of the app's own, filled by the system's web view | [Its own window](window.md) |
| `native window` | A window with the system's own controls: GTK 4 on Linux, WinUI 3 on Windows | [The system's own controls](native-window.md) |
| `terminal` | Rows of characters in the terminal the program was started from | [Terminal programs](terminal.md) |
| `phone` | The phone's own controls, on Android | [Android](android.md) |

A program with no `Screen` has no place. It reads and prints in the terminal, and [Terminal programs](terminal.md) covers it.

## Listing places with `on`

An app can list the places it promises to work in, after `on` in its app line:

```lidra
app Counter for Counter on page, terminal
  state count: Int = 0
```

The list does two things:

- **It is checked.** The checker refuses anything that a listed place cannot show, and names the line. An app that lists `terminal` cannot hold a `Video`, for example.
- **It sets where the app opens.** The app opens in the first place of the list.

The names are `page`, `window`, `native window`, `terminal` and `phone`. Each may appear once. The grammar of the app line is in [Apps, actions and views](../reference/apps-and-views.md#the-app-line).

## The rule that picks a place

When an app starts, the first of these that applies decides where it opens:

1. `--on` on the command line of `lidra run`, or the environment variable `LIDRA_ON` for a program that is already built.
2. The first place in the app's `on` line.
3. For an app with no `on` line: a window of its own, drawn by the system's web view, if the machine has a desktop and a web view. Otherwise the browser.

Step 3 has a few fixed cases:

| Case | Where the app opens |
| --- | --- |
| The app has a view drawn by JavaScript, or a library that calls the browser | The browser, since a window cannot show these |
| macOS | The browser |
| No desktop, such as a server or an SSH session | Nowhere. The program prints the page's address, to be opened by hand |

An app is never put in the terminal or in a `native window` unless it asks for one of them, by its `on` line, `--on` or `LIDRA_ON`.

:::planned
In Lidra 0.2.0, step 3 is shorter: an app with no `on` line always opens in the browser, and `--on` accepts only `page` and `web` for it. The window rule above is approved and is not in that version.
:::

:::why
A person expects an app on a desktop to have a window, and a flag for every run is a burden. The place is picked as the program starts, not while it is built, because a program built on a desktop may run on a server. The terminal is never picked unasked, because most apps are started from a terminal while they are written, and few are drawn for one.
:::

## Picking a place for one run

`--on` comes right after the file's name. Words after it go to the program.

```console
$ lidra run counter.lid --on lines
Counter
Count: 0
[1] More
```

| `--on` | Runs the app |
| --- | --- |
| `page` | In the browser, fed by the native program |
| `window` | In a window of its own |
| `native window` | With the system's own controls. The two words are written without quotation marks |
| `terminal` | In the terminal |
| `phone` | On the Android phone that is plugged in. `--phone "Pixel 9"` after it picks one of several |
| `lines` | As plain numbered lines, for a screen reader or an agent. It needs `terminal` |
| `web` | As WebAssembly inside a page that the tool serves on this machine, which is what `lidra build --page` writes |

If the app lists places, `--on` must name one of them. Two words are not places and follow a place: `lines` is allowed wherever `terminal` is listed, and `web` wherever `page` is. If the app lists none, `--on` takes any place that can show the app.

Asking for a place the app does not list ends the program with exit code 2 and says how to add it:

```console
$ lidra run counter.lid --on window
This program does not run on window. It runs on page, terminal or lines.
  try: in the app line of the program, write on page, terminal, window
```

## `LIDRA_ON` for a built program

A program made by `lidra build` picks its place the same way each time it starts. The environment variable `LIDRA_ON` stands in for `--on`:

```console
$ lidra build counter.lid
Built counter
$ printf '1\n' | LIDRA_ON=lines ./counter
Counter
Count: 0
[1] More
Count: 1
```

`LIDRA_ON` takes the places in the app's `on` line, and `lines` where `terminal` is listed. For a built program whose app has no `on` line, it takes `page` or `window` only, because such a program holds only those two. For a native window, write `LIDRA_ON="native window"`.

## What `lidra build` writes

`lidra build` makes something to hand to someone. Which outputs it makes is set by the `builds` line of [the project file](../packages/project-file.md), or by a flag for one build.

| Output | Flag | Written beside the program | Runs in | Page |
| --- | --- | --- | --- | --- |
| A native program | none, or `--native` | `counter`, or `counter.exe` on Windows | The system it was built on | [Linux, Windows and macOS](systems.md) |
| A web page | `--page` | The folder `counter_page` | A browser, with no server of its own | [WebAssembly](webassembly.md) |
| A WebAssembly file | `--wasm` | `word_count.wasm` | Wasmtime, Node and other WASI hosts | [WebAssembly](webassembly.md) |
| An Android app | `--android` | `todo.apk` and `todo.aab` | Android 10 or newer | [Android](android.md) |

A native program of an app holds every place in its `on` line. With no `on` line it holds the window and the page, and picks one of them when it starts.

```lidra
project Todo
  app "com.example.todo" 1.2.0
  builds native, page, android
```

With a `builds` line, `lidra build` makes everything in it, or nothing if one part fails, and `lidra check` refuses whatever cannot run where the line says. With no line, `lidra build` makes a program for the computer it runs on.

:::planned
In Lidra 0.2.0, `lidra build` makes one output for each run: the native program, or the one named by `--page`, `--wasm` or `--android`. The project file is named `packages.lid` there, and its `builds` line takes `page`, `wasm`, `linux`, `mac` and `windows`, which `lidra check` enforces. There is no `--native` flag.
:::

## What each place can show

Every element and trait works on a page. The other places leave some out. A missing *finish* is dropped and the app works the same: no shadow, a jump in place of a movement. A missing *substance* cannot be shown at all.

| | `page` | `window` | `terminal` | `native window` and `phone` |
| --- | --- | --- | --- | --- |
| Elements, layout, fills, edges, corners | Yes | Yes | Yes, in cells | Yes |
| `Video`, `Sound` | Yes | Yes | No | No |
| Views drawn by JavaScript | Yes | No | No | No |
| `Drag`, `Picker`, `Landing` with `given` | Yes | Yes | Yes | No |
| `Drawing`, also with `frame` | Yes | Yes | Yes, in block characters | Yes |
| `Blur` | Yes | Yes | Dropped | Dropped |
| `Shade`, `Fade`, `Face`, `Letter`, `Turn`, `Scale` | Yes | Yes | Dropped | Yes |
| `Hovered` | Yes | Yes | Dropped | Dropped |
| `Moves`, `Calm` | Yes | Yes | Dropped | Yes |
| `Entering`, `Leaving`, `Same`, `Tied`, `Stages`, `Dragged` | Yes | Yes | Dropped | Dropped |

`lidra check` prints this for your program, for every place, whether the app lists it or not:

```console
$ lidra check photos.lid
OK: 1 goal, 1 function, 1 action, 1 view, 0 tests
Layers: page yes. terminal yes. window yes. phone no: Picker (photos.lid:12). native window no: Picker (photos.lid:12).
Finish dropped on terminal: Blur (photos.lid:10).
Finish dropped on phone: Blur (photos.lid:10).
Finish dropped on native window: Blur (photos.lid:10).
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (photos.lid:3).
```

The `Layers:` line is about what the views use. The last line is about what the program can be built as, and is explained next. When the app lists a place that lacks a substance, the same finding is an error. This is the same file with `on native window, page` in its app line:

```console
$ lidra check photos.lid
photos.lid:12:7: Picker cannot be shown on native window, which this app says it runs on
        Picker(label: "Add photos", given: took)
        ^
  goal Photos: Count the photos that someone hands over.
```

:::why
What a place has is declared and checked from the views alone, while building. No code asks a place what it can do at run time, so a program cannot behave differently by system without its author hearing of it from `lidra check`.
:::

## What each output can use

The outputs differ in what a program can reach through `main`, and in which libraries of other languages it can hold.

| | Native program | `--page` | `--wasm` | `--android` |
| --- | --- | --- | --- | --- |
| Values, dates, errors, rules | Yes | The same | The same | The same |
| `Clock`, `Random`, `Settings` | Yes | Yes | Yes | Yes |
| `Screen` | Yes | Yes, and required | No | Yes, and required |
| `Terminal` | Yes | Prints to the browser's console | Yes, without terminal views | Goes to the terminal of `lidra run`, or the phone's log |
| `Files` | Yes | A private folder that the browser keeps | The folders the host allows | A private folder of the app |
| `Network` | Yes | To sites that let pages ask them | No | Yes, without lines held open |
| Tasks, `Queue` | Yes | Tasks take turns | One task after another, no `Queue` | Yes |
| `Programs`, serving requests, serving agents | Yes | No | No | No |
| C, Rust and Go libraries | Yes | Sealed inside | Sealed inside | No |
| JavaScript libraries | In Node | Those that fit a browser | Those that can be compiled | No |
| Python and Java libraries | Yes | No | No | No |

`lidra check` ends with a line that says which of these your program fits, and names the first thing in the way of each:

```console
$ lidra check shell.lid
OK: 1 goal, 1 function, 0 tests
zlib runs in a helper, since it is the system's own and there is no source to seal
native: linux, mac. not windows: c "zlib" is not there (shell.lid:5). page: no, it has no Screen and 1 more. wasm: no, zlib cannot be sealed (shell.lid:5).
```

`native: yes` means Linux, macOS and Windows alike. Systems are named only when one of them is in the way. The `phone:` part appears for programs with a `Screen`.

## See also

- [Terminal programs](terminal.md): command-line programs and apps drawn in a terminal.
- [The browser](browser.md): the `page` place.
- [Its own window](window.md) and [The system's own controls](native-window.md).
- [WebAssembly](webassembly.md): the `--page` and `--wasm` outputs.
- [The project file](../packages/project-file.md): the `builds` and `app` lines.
- [lidra run](../tool/run.md) and [lidra build](../tool/build.md).
