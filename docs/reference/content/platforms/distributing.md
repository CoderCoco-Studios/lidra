---
title: Giving your program to someone
summary: What lidra build writes, what must travel with a built program, signing with your own certificate, and the warnings that systems show for unsigned programs.
---

`lidra build` makes something you can hand to a person who does not have Lidra. What you hand over depends on the output: one file, a folder, or an app for a store. This page lists what each output consists of, what the other machine needs, and how signing works on Windows and macOS.

Programs you write in Lidra are yours. Lidra's license has an exception that leaves them to their authors under any terms, and their source can stay private, although parts of Lidra's runtime are inside every built program. See [License](../project/license.md).

## What each build writes

| Command | Writes | Hand over |
| --- | --- | --- |
| `lidra build shop.lid` | `shop`, or `shop.exe` on Windows | The file, and whatever the build names beside it |
| `lidra build todo.lid`, for an app `on native window`, on Windows | The folder `todo_window` | The whole folder |
| `lidra build counter.lid --page` | The folder `counter_page` | The folder, on any web host |
| `lidra build word_count.lid --wasm` | `word_count.wasm` | The file |
| `lidra build todo.lid --android` | `todo.apk` and `todo.aab` | The `.apk` directly, or the `.aab` through Google Play |

`lidra build` checks the file and runs its tests first. A program with a failing test is not built.

## A native program

```console
$ lidra build shop.lid
Built shop
$ ./shop
Total: 3.7
```

A program that uses only Lidra is one file, with Lidra's runtime inside. It needs nothing installed on the other machine:

| System | The built program needs |
| --- | --- |
| Linux, x64 or ARM64 | Nothing. It is static, with its C library inside, and runs on every distribution of the same chip, Alpine and an empty container included |
| Windows 11, x64 | Nothing |

On Linux, a program that uses `system.Network`, a window, a native window or a library of C, Rust or Go takes the C library of the system instead. `lidra build` then prints a second line that says where the program runs, such as `It uses Network, so it runs on Linux with glibc 2.17 or newer.` Such a program built on a distribution with glibc does not start on Alpine, which has musl, and the other way round. The rule is on [Linux, Windows and macOS](systems.md#static-programs-and-programs-of-the-system).

It runs on the kind of system and chip it was built on. For Linux and Windows, or for x64 and ARM64, build once on each. The systems are on [Linux, Windows and macOS](systems.md).

An app with a screen adds what its place needs, and looks for it when it starts:

| The app opens in | The other machine needs |
| --- | --- |
| The [browser](browser.md) | A browser |
| A [window](window.md) | A web view: WebKitGTK 6.0 on Linux, WebView2 on Windows 11. Without one, the app opens in the browser |
| A [native window](native-window.md) on Linux | GTK 4 |
| A native window on Windows | The folder the program came in, which holds Microsoft's files |
| A [terminal](terminal.md) | A terminal |

### What must be beside it

Libraries of other languages can add files and needs. The build says so in its last line, and that line is the list to follow:

```console
$ lidra build blog.lid
Built blog
Another machine needs Node 22.24 or newer, and the folder blog.js beside the program.
```

```console
$ lidra build shell.lid
Built shell
Another machine needs zlib, and the file shell.zlib beside the program.
```

| The program imports | Beside the program | On the other machine |
| --- | --- | --- |
| Nothing from other languages | Nothing | Nothing |
| A JavaScript library | The folder `NAME.js`, with the packages | Node, in the version that the `needs` line of [the project file](../packages/project-file.md) names, or newer |
| A Python or Java library | A folder of the same kind, named for the language | That language's runtime |
| A C, Rust or Go library, sealed | Nothing. It is inside the program | Nothing |
| A C library taken `from system` | A helper file, such as `shell.zlib` | The library itself |

Keep the program and what stands beside it together, with the same names. A built program carries the `needs` lines of the project file and checks them before `main` begins, so a person with a runtime that is too old is told so in words, not by a crash.

To hand over one file with nothing beside it, use libraries that can be sealed, or build a `.wasm` file, where JavaScript libraries are [compiled in](javascript-in-wasm.md).

### Size, and debug information

`lidra build` leaves out the lines and names that a debugger shows, to keep the file small. `lidra build shop.lid --debug` keeps them, for the debugger of an editor. The small example above is 65 KB without them and 68 KB with them. [How code becomes a program](compilation.md#finding-a-mistake) has more.

## A page, a .wasm file, an Android app

- **A page** is a folder of plain files. Put it on any web host. It needs no server of its own, and it must be served, not opened from disk. Visitors need Chrome or Edge 137, Firefox 153, Safari 27, or newer. See [WebAssembly](webassembly.md).
- **A `.wasm` file** is one file for every system. The other person needs a WASI host, such as Wasmtime or Node, and decides which folders the program may see.
- **An Android app** is signed with a key of your own, which Lidra makes at the first build. Keep that key: a phone takes a new version only when it is signed with the same one. See [Android](android.md#keep-your-key).

## What the system says about an unsigned program

macOS and Windows warn about programs whose maker they do not know. Linux does not.

| The person got the program by | macOS | Windows |
| --- | --- | --- |
| Building it on this machine | Runs | Runs |
| `curl`, or an install line | Runs: such files are not marked as downloaded | Runs, as a rule |
| A browser | Blocked until the person allows it in Settings | A warning to click through |

Only a paid certificate changes the last row. Apple's developer program costs 99 US dollars a year. Microsoft's signing service costs about 10 US dollars a month, is open to individuals only in the USA and Canada, and new files can still get a warning at first.

Lidra works without a certificate, and Lidra itself is handed out unsigned, through an install line. An unsigned program is a complete program. Tell the people you give it to what they will see.

## Signing

If you have a certificate, `--sign` uses it:

```console
$ lidra build shop.lid --sign
```

| System | What `--sign` runs | What it needs |
| --- | --- | --- |
| macOS | `codesign` with the hardened runtime and a timestamp, then Apple's notary service through `xcrun notarytool`, and waits for "Accepted" | A "Developer ID Application" certificate in the keychain, and your Apple account stored in the keychain under the name `lidra`: `xcrun notarytool store-credentials lidra` |
| Windows | `signtool sign` with SHA-256 and a timestamp | `signtool` from the Windows SDK on the path, and a code-signing certificate in your own certificate store |
| Linux | Nothing. Linux asks for no signature | |

On Linux the flag is refused, with the way out:

```console
$ lidra build shop.lid --sign
Programs are signed on macOS and Windows alone, and Linux asks for no signature.
  try: the same without --sign
```

Three rules hold everywhere:

- **Lidra never sees your certificate.** It stays in the system's own store, and the system's tools sign. No tool is handed a certificate file, a key or a password.
- **Nothing secret goes in the project file.** It has no line for a certificate or a password, and one written there is refused as an unknown line.
- **Helpers are signed too.** A helper file that stands beside the program is signed with it.

When a tool or a certificate is missing, the message names the tool, what it said, and what it needs.

`--sign` makes only the program for this computer. It was tried with stand-ins for the signing tools, not with a real certificate.

:::why
Signing is done by the author's own certificate through the system's tools, because a certificate must be kept safe for years and costs money every month. Lidra does not hold one for you, and does not ask you to trust it with yours.
:::

## A checklist

1. Run `lidra test` on the program. `lidra build` runs the affected tests anyway, and `lidra test --all` runs every one.
2. Read the last line of `lidra check`. It says which outputs the program fits, and which systems.
3. Build on each system you hand out for.
4. Read the last line of `lidra build`, and send what it names together with the program.
5. Try the result on a machine that does not have Lidra, started the way the other person will start it.

## Not built

:::planned
Not in Lidra 0.2.0: building for another system than your own, installers, automatic updates of a built program, and sending an app to the stores. Each is done today with the system's or the store's own tools.
:::

## See also

- [Linux, Windows and macOS](systems.md).
- [lidra build](../tool/build.md).
- [The project file](../packages/project-file.md): `needs`, `app` and `builds`.
- [Where a library runs](../interop/where-libraries-run.md).
- [Publishing a package](../packages/publishing.md): sharing code, not a program.
- [License](../project/license.md).
