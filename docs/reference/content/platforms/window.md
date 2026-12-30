---
title: Its own window
summary: The window place, where an app opens in a window of its own drawn by the system's web view, on Linux and Windows.
---

The `window` place gives an app a window of its own, as any desktop app has, in place of a tab among the person's other tabs. The window is filled by the web view that the system already holds: the engine of a browser, offered to programs. Lidra puts the same page inside it that the [browser](browser.md) shows, so every element, look and movement works there unchanged.

No browser is packed into your program. A window is also where an app with no `on` line opens on a desktop.

## Opening an app in a window

List `window` first in the `on` line, or list no place at all:

```lidra
app Counter for Counter on window, page
  state count: Int = 0
```

```console
$ lidra run counter.lid
```

The first place in the list is where the app opens. `lidra run counter.lid --on window` picks the window for an app that lists it later, and `LIDRA_ON=window` does so for a built program.

An app that lists no place opens in a window when the machine has a desktop and a web view, and its views can all be shown there. Otherwise it opens in the browser. The full rule is on [Where a program runs](overview.md#the-rule-that-picks-a-place).

:::planned
In Lidra 0.2.0, an app with no `on` line always opens in the browser. To get a window there, list `window` in the `on` line. Opening in a window by default is approved and is not in that version.
:::

## What draws it on each system

| System | Web view | Is it there |
| --- | --- | --- |
| Linux | WebKitGTK 6.0 | Often. It is a package of the distribution |
| Windows 11 | WebView2, from Edge | Yes |
| macOS | | Not built. The app opens in the browser and says so |

The web view is looked for when the program starts. The program is not linked to it, so a program that never opens a window does not need one, and the same built program runs on a server.

### When the web view is missing

The app is not lost. It opens as a page in the browser, and says on standard error which package gives it a window:

```console
$ lidra run counter.lid
This program shows its window through WebKitGTK, which is not on this system, so it opens in the browser. Install the package libwebkitgtk-6.0-4 (Debian, Ubuntu), webkitgtk6.0 (Fedora) or webkitgtk-6.0 (Arch) for a window.
Showing Counter at http://127.0.0.1:50843/#...
```

On Windows the message points to Microsoft's Evergreen Runtime of WebView2. A program finds WebView2 where Windows records it, or in the folder that the environment variable `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` names.

:::why
Falling back to the browser lets the person still use the app, and installs nothing unasked. Ending with an error would leave them with nothing.
:::

### What the machine needs

| | Linux | Windows |
| --- | --- | --- |
| To build | The `lidra` tool | The `lidra` tool |
| To run in a window | A desktop (Wayland or X11) and the WebKitGTK 6.0 package | Windows 11 |
| Without them | The browser | The browser |

## What a window adds to a page

| Part | In a window |
| --- | --- |
| Title bar | The `title` of the `Page` shown, or else the app's name |
| Size | The size it had when the same app was last closed. The first time, 1000 by 700 points. Never more than the largest screen |
| Position | On Windows, where it last stood, if that is still on a screen. On Linux the system places the window |
| Back | Alt+Left and the mouse's back button send the `back` of the page shown |
| Film and sound | May start by themselves. In a browser the person has to press something first |
| Right click | A menu appears only on fields and selected text. The web view's other choices, such as Reload, belong to a browser |
| Opening the app again while it runs | A second window. Each run is its own program |

The title is also drawn inside the page, as a heading, so that a screen reader and a test meet the same lines in every place.

The size is kept in a small file named after the app: under `$XDG_STATE_HOME/lidra`, or `~/.local/state/lidra`, on Linux, and under `%LOCALAPPDATA%\lidra` on Windows.

:::why
The size is kept by the place and never said in the code. A view does not know its size, and the person's choice counts more than the author's guess.
:::

## Kept to this person

A window is more private than a page in the browser:

- **No port is opened.** Messages pass through the web view's own link to the program. They are the same messages the page has.
- **Nothing reaches the network** unless the app asks. The web view loads only what the program packs, and the addresses that the `net` given to `screen.run` allows. It runs no script but Lidra's own.
- **On Windows** the page has the address `http://lidra.localhost/`, and the program itself answers what the page asks for there. The name never leaves the machine.

## What does not work in a window

| In the views | In a window |
| --- | --- |
| A view drawn by JavaScript, such as the camera | An error from the checker for an app that lists `window` |
| A library imported with `access Browser` | The app opens in the browser when it lists no place |
| Everything else a page has | Works |

```console
$ lidra check counter.lid
OK: 1 goal, 1 function, 1 action, 1 view, 1 test (1 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (counter.lid:3).
```

The `Layers:` line says `window yes` when every view can be shown in a window, and names the line that is in the way when one cannot.

On Linux, WebKitGTK does not play a film or sound that a program serves in parts. The page therefore reads a packed film or sound whole before it plays, so a large packed film starts later than in a browser.

## When it ends

| What happens | Then |
| --- | --- |
| The person closes the window | `screen.run` stops every job and the program ends at once |
| The program meets a bug that ends it | The window stays and shows the bug's words until the person closes it |
| The program ends by itself | The window closes |

A program started by its icon has no terminal. A bug's words are therefore shown in the window. What the program prints goes where the system keeps such output. On Windows, the console that the system opens for a program started by its icon is left as soon as the window can open, and what the program prints after that goes nowhere.

## Building and handing it out

`lidra build counter.lid` writes one program. It holds the window and the page, and no files of the web view, which is why it stays small.

:::planned
The app's name and icon in the system's lists come from the `app` lines of [the project file](../packages/project-file.md), as they do on [Android](android.md). In Lidra 0.2.0 a window on a computer uses only the title, and has the system's default icon.
:::

## `window` or `native window`

| | `window` | `native window` |
| --- | --- | --- |
| Looks | The same on every system | Like the other apps of that system |
| Has | All that a page has, except views drawn by JavaScript | Less: see [The system's own controls](native-window.md) |
| Drawn by | The system's web view | GTK 4 or WinUI 3 |
| Built on Windows | One `.exe` | A folder of about 56 MB |

You choose, since it decides how the app looks. The two never swap by themselves.

## Not built

:::planned
Not in Lidra 0.2.0: a window on macOS, drawn by WKWebView, with a menu bar that lists every `Shortcut` and Command+[ for going back. Today an app `on window` opens in the browser on macOS and says so. Also not designed yet: several windows of one app, an icon beside the clock, installers and updates.
:::

## See also

- [Where a program runs](overview.md): the places and the rule that picks one.
- [The browser](browser.md): the page that the window holds.
- [The system's own controls](native-window.md): `native window`.
- [Giving your program to someone](distributing.md).
- [Linux, Windows and macOS](systems.md).
