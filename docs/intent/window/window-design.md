---
prefix: WINDOW
---
# An app in its own window

Status: approved by the owner. Built on Linux and Windows. On macOS an app with `on window` opens in
the browser for now.

## Context and Design Philosophy

In a browser an app stands beside the person's other tabs. On a computer it should have a window, an icon and a name of its own, as
any app has. A browser packed into every program, as Electron does, is ruled out by the [page design](../page/page-design.md).

Windows, macOS and most Linux desktops already hold a web view: the engine of a browser, for programs to use. The window layer puts the
page that Lidra has inside it. Every element, look and movement of the [page](../page/page-design.md) therefore works from the first day.

```
app Todo on window, page "Keep track of what is left to do."
```

`window` is one more [layer](../layers/layers-design.md) that an app lists after `on`. `lidra run todo.lid --on window` picks it, and so does
`LIDRA_ON=window` for a built program.

## When an app names no place

Most apps list no layer. Such a program picks one each time it starts, but for `lidra run` in a [project that builds only a page](../packages/packages-design.md#what-lidra-build-makes):

```mermaid
flowchart LR
  A["The app starts"] --> B{"--on or LIDRA_ON?"}
  B -->|yes| C["That layer"]
  B -->|no| D{"Can a window open, and show all its views?"}
  D -->|yes| E["window"]
  D -->|no| F["page"]
```

- **The views are known while building.** An app with a view that JavaScript draws, or a [library that runs on the page](../webjs/webjs-design.md),
  holds only the page.
- **The desktop is known when it starts.** On Linux there is one if `WAYLAND_DISPLAY` or `DISPLAY` names it and GTK can open it. On Windows there is one if the
  program's window station can be seen, which that of a service or of SSH cannot. macOS
  counts as having none until its window is built.
- **With no desktop it says nothing of windows**, and prints the page's address. With a desktop but no web view, it names the package, as below.
- **`lidra run --on` takes any layer for such an app.** The tool checks and builds it as if the app listed that one alone. A built program holds only `window` and
  `page`, so `LIDRA_ON` takes those two, or `page` alone where the app needs it.
- **`lidra build` makes one program for every case.** Another kind of machine is still named: `--page`, `--wasm`, `--android`.

An app that lists layers opens on the first, whatever the system. `native window` is never picked unasked.

## What draws it

| System | Web view | Is it there? |
|---|---|---|
| Windows | WebView2, from Edge | On Windows 11, yes. Older ones may lack it [R1] |
| macOS | WKWebView, from Safari | Always |
| Linux | WebKitGTK | Often. It is a package of the distribution |

- **It is looked for when the program starts**, as libcurl is. A program is not linked to it.
- **Where it is missing**, the app opens as a page in the browser instead, and says in the terminal which package gives it a window.
- **No server and no port.** Messages pass through the web view's own link to the program. They are the ones that the page has now.
- The web view loads only what the program packs, and what the `net` given to `screen.run` allows.
- On Windows the page has the address `http://lidra.localhost/`, and the program itself answers what the page asks for there. Nothing reaches the
  network. The address has no `https`, since the web view would then ask for every `http` picture by `https` too.
- On Linux the page reads a packed film or sound whole before it plays, since WebKitGTK plays none that a program serves in parts.

In a [trial](../../trials/window/README.md) on Linux, the to-do example ran in such a window unchanged. The window itself was a program of 17 KB,
and the page was there after about a quarter of a second.

## What a window adds

| Part | Where it comes from |
|---|---|
| Name in the title bar | The `title` of the `Page` shown |
| Icon, and name in the system's lists | The `app` lines in `project.lid`, as the [phones design](../phones/phones-design.md) says |
| Size and place | Those it had last time. The first time, 1000 by 700 points, or the screen if that is smaller. On Linux only the size, since GTK leaves the place to the system |
| Menu bar on a Mac | The usual menus, and one called Actions with every `Shortcut` shown, by its label and keys |
| Closing it | Ends the program, as closing the page does, but at once |
| Opening the app again while it runs | A window for the second run too. Each is its own program |
| Back | The mouse's back button, Alt+Left, or Command+[ on a Mac, sends the `back` of the page shown |

Film and sound may start by themselves, unlike on a page. A right click opens a menu only on fields and selected text, since the web
view's other choices, such as Reload, are a browser's.

The title is drawn in the page as well, as a heading, so that a screen reader and a test meet the same lines everywhere.

A program in a window has no terminal to a person who starts it by its icon. A bug's words are shown in the window, as the page does. What the program prints
goes where the system keeps such words. On Windows it goes nowhere then, and the console that Windows opens for such a program closes at once.

The window belongs to one thread, and the program ends only when that thread rests, since the system's libraries take themselves down at the end.

## The system's own controls

`on native window` asks for the [system's own controls](../native/native-design.md) in place of the web view.

| | `window` | `native window` |
|---|---|---|
| Looks | The same on every system | As other apps of that system |
| Has | All that a page has | All but what the native design lists |
| Memory in the trial, for the window alone | 460 to 510 MB over three processes, what they share counted more than once | About 120 MB, of which part is the trial's Python |

The author chooses, since it decides how the app looks. The two never swap by themselves.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| What draws | The system's web view | A browser packed inside | About a whole browser in every program |
| | | The system's controls only | Four sets of controls before the first window opens |
| | | Elements drawn by a graphics library | Text entry, screen readers and keys would need building again |
| Web view missing | The browser, and a word about the package | End with an error; install it | The person can still use the app, and nothing is installed unasked |
| No layer listed | `window` where one can open, or else `page` | Always `page` | A person expects an app on a desktop to have a window, and a flag for each run is a burden |
| | | `native window` where the views allow it | The look would change when a line is added, and every app built on Windows would be a folder of 56 MB |
| | | `terminal` when started from one | Most apps are started from a terminal while they are written, and few are drawn for it |
| When it is picked | As the program starts | While building | A program built on a desktop may run on a server |
| Two layers | Named by the author | One, chosen by what the views use | An app would change its whole look when a line is added |
| WebView2 | Its library, found and called directly | Microsoft's loader, packed in | One more file under its own license in every program, for some lines of code |
| The size | Kept by the layer | Said in the code | A view never knows its size, and the person's choice counts |

## Open Questions & Future Decisions

### Deferred
1. Several windows of one app, which the layers design defers too.
2. An icon beside the clock, and starting when the computer does.
3. Installers and updates. Signing belongs to the design for Windows and macOS (`docs/intent/systems`).

## References

- R1: https://v2.tauri.app/reference/webview-versions/
