---
prefix: NATIVE
---
# The system's own controls

Status: approved by the owner. Built: the shared part, with GTK on Linux, Android and Windows.

## Context and Design Philosophy

This [layer](../layers/layers-design.md) shows a Lidra `Button` as the button of the system it runs on, with no web page anywhere. It draws
apps on [phones](../phones/phones-design.md), and `native window` on [computers](../window/window-design.md). No view changes for it.

A control from the system brings what is hard to imitate: how it feels under a finger, the keyboard's suggestions, the screen reader, the person's letter size,
and next year's look. When Apple changed its look in 2025, apps with the system's controls got it from the system, while Flutter, which draws its own,
got packages that put the system's controls back in [R1].

In a [trial](../../trials/window/README.md), 170 lines drew the to-do example with GTK's controls on Linux. They read the same messages as the page, from the same
program, which was not changed.

## How it works

```mermaid
flowchart LR
  P["Lidra program: state, actions, views"] <-->|"the page's messages"| C["Shared part, in C: elements, looks, places"]
  C <-->|"make, set, put here, how big?"| A["Android: small part in Java"]
  C <--> I["iPhone: small part in Objective-C"]
  C <--> L["Computers: GTK on Linux, WinUI on Windows, later AppKit"]
```

- **The shared part is most of the layer.** It keeps the elements, works out which variant of a look holds, and lays everything out. It grows out of
  the terminal layer's, which already lays out every element of the standard library, in cells. Here it counts in points.
- **The part for one system is small.** It makes a control, gives it values, puts it at a place, and reports what the person did. It also answers how much room
  words and controls need, since only the system knows its fonts. React Native is divided the same way [R2].
- **The program never waits for it, nor it for the program.** They run on two threads and pass messages, as the layers design asks.

## What each thing becomes

| Lidra | iPhone | Android |
|---|---|---|
| `Button`, `Toggle`, `Slider`, `Progress` | `UIButton`, `UISwitch`, `UISlider`, `UIProgressView` | `MaterialButton`, `MaterialSwitch`, `Slider`, progress indicators |
| `Field`, with `lines` | `UITextField`, `UITextView` | `TextInputLayout` |
| `Words`, `Prose`, `Readout` | `UILabel`, `UITextView` | `TextView` |
| `Page` with `back` | A navigation bar with the back button | A top app bar with the arrow |
| `Tabs` | `UITabBar` | `BottomNavigationView` |
| `Choice`, `Menu` | A pull-down menu | A drop-down menu |
| `DayField` | `UIDatePicker` | `MaterialDatePicker` |
| `Sheet` | A sheet that is swiped down | A bottom sheet |
| `Scroll`, `Feed` | `UIScrollView` | `ScrollView` |
| `Picture`, `Drawing` | An image view, Core Graphics | `ImageView`, `Canvas` |
| `Video`, `Sound` | `AVPlayer` | `MediaPlayer` |
| `Picker` | The document picker | The system's file chooser |
| `Row`, `Column`, `Grid`, `Stack`, `Tile`, `Drag`, `Landing`, `Popup` | Plain views that the shared part places | The same |

Each control gets the element's label for the screen reader. A `Drawing` lists its parts there.

## Looks

- **With no look, an element is as the system has it**, in light and dark, with the person's letters. `tone` picks the system's own kinds: `Strong` its filled button,
  `Danger` its red one.
- **A look is painted on the control.** `Fill`, `Edge`, `Corner`, `Pad`, `Inked`, `Letter`, `Weight`, `Face`, `Fade`, `Shade`, `Turn`, `Scale` and every variant work.
- **A theme** given to `screen.run` colors the system's controls too: its `accent` is their accent. With no theme, the system's colors stand for `Paper`, `Ink` and the others.
- **Contrast.** The check of words against fills covers the colors the app sets. It takes the system's own as readable.
- **Motion.** `Moves`, `Entering`, `Leaving` and `Calm` run on the system's animations, also while the program is busy.

| Not there | Kind | What happens |
|---|---|---|
| `Blur` on Android before 12 | Finish | Left out |
| `Surface` | Substance | Comes with the design of 3D |
| `import view` from JavaScript | Substance | An error for an app `on phone` |

`lidra check` lists both, as for every layer.

## On computers

`app Todo for Todo on native window` asks for these controls on a computer. `--on native window` and `LIDRA_ON="native window"` pick the layer when it runs.

| System | Controls | Where they come from |
|---|---|---|
| Linux | GTK 4 | The system's package, looked for when the program starts |
| Windows | WinUI 3 | Microsoft's files, which stand beside the program |
| macOS | AppKit | Not built yet. The program says so and ends |

They share the C part, so each adds its small one. What differs from a phone:

- **The window** has the title, size, closing and back of the [window design](../window/window-design.md). It keeps no note for coming back, since nothing ends it
  unasked.
- **Tabs stand above** what they show, where the system's own programs have them.
- **A `Shortcut` is heard** wherever the window has the keyboard. A plain letter is not, while the person types in a field.

### Windows

WinUI 3 is no part of Windows. Microsoft hands it out as files that a program brings along, about 56 MB. Lidra fetches three of Microsoft's packages the first
time, checks each by its fingerprint, and keeps the files that a screen needs. Windows finds them by a list inside the program. Lidra writes that list in the form that its linker takes (`.res`), so no other tool is needed.

- `lidra build todo.lid` makes the folder `todo_window` with `todo.exe` and Microsoft's files. The folder is what one hands on.
- `lidra run` puts the same files beside the program it runs.
- The program is C. It calls WinUI through its tables of functions, whose places never change, so it needs neither C++ nor Visual Studio. A control is made from
  a line of XAML, and a look is a `Style` made the same way.
- A page of the shared part's places is a `Canvas`, on which each view stands where it was put.

## Order

1. The shared part, with GTK on Linux to try it, since that needs no phone and runs in every test.
2. Android, then iPhone.
3. Windows, then macOS.

Each step first covers what the example programs use. Until an element is there, the check counts it as substance that the layer lacks, and names the line.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Whose controls | The system's | Drawn by Lidra to look alike | The high-level design rules out a drawing engine, and every new system version would need copying |
| Who lays out | One shared part, in C | Each system's own layout | The same view would come out differently, and `Narrow`, `Pinned` and grids would be written for each |
| | | Yoga, as React Native does | Another library in every app, in C++, for what the terminal layer does already |
| iPhone | UIKit, from Objective-C | SwiftUI | It keeps its own state and compares views itself, which Lidra has done already, and it is closed to C |
| Android | Views, with Google's Material library, from Java | Jetpack Compose | The same reason, and it needs Kotlin's compiler |
| WinUI's files | Beside the program, in a folder | Microsoft's installer, run by each person | The app would not start until they had run it |
| | | Packed into the program and unpacked when it starts | A slow first start, and a copy for each app in a place that nobody looks at |
| Messages | The page's | A form of their own | Two forms to keep in step. If JSON proves slow within one program, only the packing changes |
| Elements that look special to one system | None | An iPhone element, an Android element | A view must not know where it is |

## Open Questions & Future Decisions

### Deferred
1. Whether a very long list builds only the rows in sight, designed with `Scroll(count:, seen:)`.
2. Tied motion and `Same`, as on the page.
3. Watches, televisions and cars.

## References

- R1: https://pub.dev/packages/cupertino_native_better
- R2: https://reactnative.dev/architecture/xplat-implementation
