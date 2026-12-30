# An app in its own window: specs

Design: [window-design.md](window-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Choosing it

- [x] **WINDOW-001**: The checker shall accept `window` among the layers after `on`, and shall hold that it has all that `page` has but views drawn by JavaScript.
- [x] **WINDOW-002**: Where `window` is the first layer of an app, or was picked with `--on window` or `LIDRA_ON=window`, the program shall show its screen in a window of its own, drawn by the system's web view.
- [x] **WINDOW-003**: If the system has no web view, then the program shall open its page in the browser and name on standard error the package that is missing.
- [x] **WINDOW-004**: The program shall look for the web view when it starts, and a program that never opens a window shall not need one.
- [x] **WINDOW-005**: On Windows the window shall be drawn by WebView2, which the program finds where Windows notes it or in the folder that `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` names.
- [ ] **WINDOW-006**: On macOS the window shall be drawn by WKWebView, and until that is built, the program shall open its page in the browser there and say so.
- [ ] **WINDOW-007**: Where Windows made a console only for this program, as it does when a person opens the program by its icon, the program shall leave that console once its window can open.

## Kept to this person

- [x] **WINDOW-010**: A program shown in a window shall open no port.
- [x] **WINDOW-011**: The web view shall load only what the program packs and what the `net` given to `screen.run` allows, and shall run no script but the layer's own.

## The window

- [x] **WINDOW-020**: The window's title shall be the `title` of the `Page` shown, or else the app's name.
- [x] **WINDOW-021**: When a window opens, it shall have the size it had when the same app was last closed, or else 1000 by 700 points, and in both cases no more than the largest screen. Where the system lets a program place its window, it shall also have the place it had, if that is still on a screen.
- [ ] **WINDOW-022**: On a Mac, the menu bar shall list every `Shortcut` shown by its label and keys, and choosing one shall run its action.
- [x] **WINDOW-023**: When the person closes the window, `screen.run` shall stop every job and end at once.
- [x] **WINDOW-024**: When the person presses the mouse's back button, Alt+Left, or Command+[ on a Mac, the layer shall send the `back` of the `Page` shown.
- [x] **WINDOW-025**: If the program meets a bug that ends it, then the window shall stay and show the bug's words until the person closes it.
- [x] **WINDOW-026**: The window shall play film and sound without waiting for the person's first press, and its menu on a right click shall appear only on fields and selected text.

## When an app names no place

- [x] **WINDOW-030**: Where an app lists no layer and neither `--on` nor `LIDRA_ON` names one, the program shall open on `window` if the system has a desktop and a web view, the app uses no substance that `window` lacks and no library runs on its page, and otherwise on `page`.
- [x] **WINDOW-031**: If an app that lists no layer opens on `page` because there is no desktop, or on macOS until WINDOW-006 is built, then the program shall print the page's address and nothing about a window.
- [x] **WINDOW-032**: When `lidra run` is given `--on` with a layer for an app that lists none, the tool shall check, build and run the app as if it listed that layer alone.
- [x] **WINDOW-033**: Where a built program's app lists no layer, `LIDRA_ON` shall take `page`, and `window` unless the app needs the page as WINDOW-030 says. For any other layer the program shall end as TERM-004 says.
- [x] **WINDOW-034**: `lidra build` of an app that lists no layer shall make one program, with no folder of Microsoft's files.
