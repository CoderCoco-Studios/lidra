# Trials: one app, a web view and a system's own controls

Used by the [window](../../intent/window/window-design.md), [phones](../../intent/phones/phones-design.md) and
[native](../../intent/native/native-design.md) designs. One Linux machine with a pretend display, GTK 4.14, WebKitGTK 6.0, 2026-12-26. Written to learn, not to keep.

| File | Shows |
|---|---|
| `webview.c` | A window around the page of a running Lidra program, with the system's web view |
| `controls.py` | The same program drawn with GTK's own controls, from the messages its page gets. 9 kinds of element |

| Tried, with `examples/todo_screen.lid` built and not changed | Result |
|---|---|
| In the web view | Works. The page was loaded 218 to 297 ms after the start of both programs, 3 runs. `webview` is 17 KB |
| With GTK's controls: type, press Add twice, switch a task to done | Works, and the program saved the same `todo.json` |
| Memory of the window, without the Lidra program | Web view: 457 to 507 MB, the sum of three processes, so what they share counts more than once. GTK's controls: 115 to 123 MB, Python included |

Not tried: any phone, macOS and Windows. The controls were laid out by GTK's own boxes here, not by a shared part in C.
