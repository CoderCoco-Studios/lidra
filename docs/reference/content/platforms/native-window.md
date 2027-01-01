---
title: The system's own controls
summary: The native window place, where an app is drawn with GTK 4 on Linux and WinUI 3 on Windows, with no web page inside.
---

The `native window` place shows a Lidra `Button` as the button of the system it runs on. There is no web page anywhere in the window: on Linux the controls are GTK 4, and on Windows they are Microsoft's WinUI 3. The app then looks and feels like the other apps of that computer, follows the system's light and dark setting, and takes far less memory than a web view.

Choose it when fitting in with the system matters more than looking the same everywhere. Choose [`window`](window.md) when you need everything a page has. No view changes for either: the same views run in both.

## Asking for it

An app gets the system's controls only when it asks. Nothing picks this place unasked.

```lidra
app Counter on native window, page "Count things, one press at a time."
  state count: Int = 0
```

```console
$ lidra run counter.lid
```

| To pick it | Write |
| --- | --- |
| In the app | `on native window` in the app line, first in the list to open there |
| For one run | `lidra run counter.lid --on native window`, with the two words unquoted |
| For a built program | `LIDRA_ON="native window"` |

## What draws it on each system

| System | Controls | Where they come from |
| --- | --- | --- |
| Linux | GTK 4 | The system's package, looked for when the program starts |
| Windows 11 | WinUI 3 | Microsoft's files, which stand beside the program |
| macOS | | Not built. The program says so and ends with exit code 1 |

Most of the place is shared between systems. One shared part keeps the elements, works out which variant of a look holds, and lays everything out by one set of rules. The part for each system is small: it makes a control, gives it values, puts it where it was told, and answers how much room words and controls need, since only the system knows its fonts.

:::why
One shared layout means a view comes out the same on every system, and traits such as `Narrow` and `Pinned` are written once. Each system's own layout would give a different result for the same view.
:::

### On Linux

The program looks for GTK 4 when it starts, and is not linked to it. Where it is missing, the program says which package to install and ends:

```console
$ lidra run counter.lid
This program shows its screen with GTK 4 here, which is not on this system. Install the package libgtk-4-1 (Debian, Ubuntu) or gtk4 (Fedora, Arch).
```

A native window does not fall back to the browser, unlike `window`. You asked for the system's look, and a page would not be that. With GTK installed but no display, the program says that there is none and ends.

### On Windows

WinUI 3 is not a part of Windows. Microsoft hands it out as files that a program brings along.

- **`lidra build todo.lid`** writes a folder, `todo_window`, of about 56 MB. It holds `todo.exe` and Microsoft's files, with their licenses. The folder is what you hand on, and the program must stay in it.
- **`lidra run`** puts the same files beside the program it runs.
- **The first build fetches about 60 MB** of Microsoft's packages from NuGet with `curl`, and says so. Each package is compared with the fingerprint that Lidra knows, and one that differs is not used. The files are kept, so later builds fetch nothing.
- **Nothing else is needed.** The program calls WinUI directly, so you need neither Visual Studio nor Clang to build an app with a native window.

A program moved out of its folder says what is wrong:

```text
This program shows its screen with Microsoft's own controls, and their files are not beside it. Keep the program in the folder that it came in.
```

:::why
The files stand beside the program so that the app starts on any Windows 11 PC. With Microsoft's installer, the app would not start until each person had run it. Packing the files into the program and unpacking them at the first start would make that start slow.
:::

## What each element becomes

| Lidra | GTK 4 on Linux | WinUI 3 on Windows |
| --- | --- | --- |
| `Button`, `Toggle` | A button, a switch | `Button`, `ToggleSwitch` |
| `Slider`, `Progress` | A scale, a progress bar | `Slider`, `ProgressBar` |
| `Field` | An entry | `TextBox`, or `PasswordBox` for a secret |
| `Words`, `Readout` | Labels | `TextBlock` |
| `Choice` | A drop-down | `ComboBox` |
| `DayField` | A calendar | `CalendarDatePicker` |
| `Tabs` | Buttons in a row above what they show | `SelectorBar` above what they show |
| `Scroll`, `Feed` | A scrolled window | `ScrollViewer` |
| `Picture` | A picture | `Image` |
| `Hint` | A tooltip | `ToolTip` |
| `Row`, `Column`, `Grid`, `Stack` | Plain boxes that the shared part places | A `Canvas` on which each view stands where it was put |

With no look, an element is as the system has it. `tone` picks the system's own kinds: `Strong` is its filled button, `Danger` its red one. A look is painted onto the control. Where the app sets no theme, a window on Windows has the background of the system's own apps, in light and dark.

## The window itself

| Part | In a native window |
| --- | --- |
| Title bar | The `title` of the `Page` shown |
| Size | The size it had when the app was last closed |
| Position | On Windows, where it last stood. On Linux the system places it |
| Back | As in a [window](window.md#what-a-window-adds-to-a-page) |
| Tabs | Above what they show, where the system's own programs have them |
| `Shortcut` | Heard wherever the window has the keyboard. A plain letter is not, while the person types in a field |
| Buttons | At least 56 points wide, as on a page, so that buttons with one letter are alike |
| Closing it | Ends the program |

## What does not work

A native window has less than a page. The checker knows the list, and tells you from the views alone.

| In the views | In a native window |
| --- | --- |
| `Video`, `Sound` | Refused by the checker |
| `Drag`, `Picker`, a `Landing` that takes files | Refused by the checker |
| A view drawn by JavaScript, such as the camera | Refused by the checker |
| `Blur`, `Hovered`, `Entering`, `Leaving`, `Same`, `Tied`, `Stages`, `Dragged` | Dropped. The app works the same without the finish |
| Everything else | Works |

For an app that lists `native window`, the first three rows are errors that name the line:

```console
$ lidra check photos.lid
photos.lid:10:7: Picker cannot be shown on native window, which this app says it runs on
        Picker(label: "Add photos", given: took)
        ^
  app Photos: Count the photos that someone hands over.
```

For an app that does not list it, `lidra check` reports the same facts without refusing, so you can see what listing it would cost:

```console
$ lidra check photos.lid
OK: 1 app, 1 function, 1 action, 1 view, 0 tests
Layers: page yes. terminal yes. window yes. phone no: Picker (photos.lid:10). native window no: Picker (photos.lid:10).
Finish dropped on terminal: Blur (photos.lid:8).
Finish dropped on phone: Blur (photos.lid:8).
Finish dropped on native window: Blur (photos.lid:8).
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (photos.lid:1).
```

An app that needs one of the refused elements lists `page` or `window` in place of `native window`.

## Compared with a window

| | `window` | `native window` |
| --- | --- | --- |
| Looks | The same on every system | As the other apps of that system |
| Missing | Views drawn by JavaScript | The table above |
| Web view missing | Opens in the browser | Not needed |
| Controls missing | Not needed | Says which package, and ends |
| Built on Windows | One `.exe` | A folder of about 56 MB |
| Memory in a trial, for the window alone | 460 to 510 MB over three processes | About 120 MB |

The author chooses, since it decides how the app looks. The two never swap by themselves, because an app would otherwise change its whole look when a line is added.

## Not built

:::planned
Not in Lidra 0.2.0: a native window on macOS, with AppKit. Today such a program prints "This program shows its screen with the controls of macOS, which Lidra cannot use yet." and ends. `Video`, `Sound`, dragging, and choosing files are designed for this place and not built.
:::

## See also

- [Its own window](window.md): the same app drawn by the system's web view.
- [Android](android.md): the same shared part, with the phone's controls.
- [Where a program runs](overview.md): the table of what each place can show.
- [Giving your program to someone](distributing.md): handing out the folder.
- [Looks](../screens/looks.md): the traits a look is made of.
