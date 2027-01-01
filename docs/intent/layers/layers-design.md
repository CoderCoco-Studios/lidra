---
prefix: LAYER
---
# Layers

Status: approved by the owner.

## Context and Design Philosophy

A layer draws a [screen](../screens/screens-design.md) and reports what the
person did. No view names one, so the same program runs on each. The first layer
is a page in a browser; nothing in Lidra code says HTML or CSS.

A program and its layer exchange only data. They can therefore sit on two
threads, in two processes joined by a pipe, or on a page and a server. One rule
makes that work: **a layer never waits for the program inside a frame.** React
Native rebuilt its link to the drawing side, which could not answer the program at
once [R1].

## What crosses

To the layer:

| Sent | Carries |
|---|---|
| Add, move, remove, new value | An element's kind, label, values and place in the tree |
| A [look](../looks/looks-design.md) | Its traits, variants included. The layer decides pressed, hovered, narrow and dark by itself |
| [Motion](../motion/motion-design.md) | How to travel, the looks for entering and leaving, what a drag may do |
| A [drawing](../drawing/drawing-design.md) | Its shapes |
| A [player](../media/media-design.md) | The source and what the program wants: playing, where, how loud |
| Packed files | Fonts, pictures and films, each once, by name |

From the layer:

| Reported | Carries |
|---|---|
| Pressed, changed, done, back, closed | The element, and the text for a field |
| Room | The size a drawing was given |
| Dropped | How far, how fast, and onto which landing |
| Frame | A tick: time passed, keys, pointer |
| Played | A player's event |
| Seen | Which stretch of a long list is in sight |
| Given | Files the person dropped, pasted or picked |
| Opened | An address that leads into the program |

Everything in both tables is data. Each report becomes an action, or a new call
of a drawing's function. The program answers when it can, and until then the
layer carries on with what it has: it takes typing, scrolls, follows a finger,
runs motion and plays film. The [page design](../page/page-design.md) gives the
exact form, as JSON messages.

## What a layer may lack

Each element and trait of the standard library is declared with what it needs
from a layer. A layer declares what it has. Both lists are fixed while building,
so the checker compares them from the views alone.

| Kind | Examples | A layer without it |
|---|---|---|
| Finish | `Shade`, `Blur`, `Blend`, `Moves`, `Hovered`, an own font | Draws the nearest plain thing: no shadow, a jump, the system's font. The program works the same |
| Substance | `Video`, `Sound`, `Drawing` with `frame`, an imported view, `Picker`, `Landing` with `given` | Cannot show it |

```
$ lidra check orbit.lid
Layers: page yes. drawn yes. native no: Video (orbit.lid:41).
Finish dropped on native: Blur (orbit.lid:12).
```

- `check` prints this for every program whose `main` asks for a `system.Screen`.
- An app lists the layers it must run on, as in `on terminal, page` ([terminal
  design](../terminal/terminal-design.md)). Substance a declared layer lacks is then an error that
  names the line.
- No code asks a layer what it can do. Code that differs by system is left out of
  Lidra, as the [structure design](../structure/structure-design.md) says.
- At run time, substance the layer lacks is shown as its label and a notice. A
  person or a screen reader never meets a blank.

## Long lists, dropped things, the clipboard

**A long list.** `Scroll(count:, seen:)` owns its place, as every scroll does,
and reports which stretch of rows is in sight. The view keeps that stretch in its
memory and builds only those rows; the layer leaves room for the rest. The view's
`for` is unchanged, over a slice. A row's memory outlives its time in sight.

**Dropped, pasted, picked.** `Landing(label:, given:)` takes files the person
drops or pastes on it, and `Picker(label:, given:)` is a button that opens the
system's file chooser. Each hands an action a list of `Given`, with a name, a kind
such as `image/png`, and `Bytes`. In a test the step `Give(label:, files:)` does. No
`system.Files` access is needed: the person handed over that file and no other.

**The clipboard.** `Button(copies: Some(text))` puts text on the clipboard at the
press, which is when systems allow it. Pasting into a field is the field's own
work. Reading the clipboard at any other time is not offered.

## Keys, addresses and devices

- `Shortcut(label:, keys:, press:)` is an element that shows nothing and acts while
  its view is shown. `CommandKey` stands for the key a system uses for such things:
  Command on a Mac, Control elsewhere. The label lets a layer list every shortcut,
  and the step `Press` presses it.
- `screen.run(opened: ...)` takes a function from an address to an action, so a link
  can open one page of an app. `Page(address:)` gives the address to share. The step
  `Open(address)` opens the app by one in a test.
- Notices outside the window, the person's place, Bluetooth and the like are each
  an access that `main` asks for and a job uses. None changes how a view is written.

[What a web app can do](../web-apps.md) lists all of it with its answer.

## Drawn by another library

```
import view Chart(points: List<Point>, label: Text) from file "chart.js"
```

This names something that JavaScript draws in a place Lidra gives it. It counts as
substance. How it works is proposed in [views that a package brings](../brought/brought-design.md).

## The layers

| Layer | Runs | Phase |
|---|---|---|
| Mock | Nothing drawn. Steps stand in for the person, and `read()` for a screen reader | 3 |
| Page | A page in a browser on the same machine, fed by the native program | 4 |
| Page, alone | The program as WebAssembly inside the page, with no server ([wasm](../wasm/wasm-design.md)) | 7 |
| Native | The system's own controls, phones included | 11 |
| Drawn | No web page: Lidra's elements drawn through a graphics library | 11 |

A layer gives each element's kind, label and value to the system's assistive
technology, and has a notice announced.

## Language, library, and what stays out

| Part | Where | Phase |
|---|---|---|
| `view`, a view's `state` and `action`, `keyed`, `import ... from file`, `import view` | Language | 3, `import view` 10 |
| Elements, traits, shapes, events, steps, `Theme` | Standard library, written in Lidra as data | 3 to check, 4 to draw |
| `screen.run`, the mock screen, the checks for contrast and layers | Tool and standard library | 3 |
| The page layer | Tool | 4 |
| Other layers, long lists | Tool and standard library | 10 |
| A drawing engine, a shader compiler, a film decoder, a timeline editor, sound made by code | Out | Others build these well, and a layer borrows them |

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| The link | Data both ways, never awaited in a frame | Calls that the other side must answer at once | They cannot cross a pipe, and a busy program would freeze the screen |
| What a layer has | Declared, and checked from the views | Asked while running | A program would behave differently by system, and nobody would know before a person met it |
| Something missing | Finish is dropped and listed; substance is an error where a layer was declared | Fail while running; draw nothing | The author hears of it at `check`, and a person never sees a blank |
| A dropped file | Handed over with the act | `system.Files` access for the screen | The person chose one file, not a folder |
| Reading the clipboard | Not offered | An access | It holds passwords, and systems ask the person each time |
| A long list | The view builds the stretch in sight | A function from a position to a view | A function cannot give a `View`, and rows keep their memory this way |

## Open Questions & Future Decisions

### Deferred
1. More than one window.
2. Files too big to hand over as `Bytes`: a handle that a job reads.
3. Printing.

## References

- R1: https://reactnative.dev/blog/2024/10/23/the-new-architecture-is-here
