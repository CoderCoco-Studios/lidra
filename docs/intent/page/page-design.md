---
prefix: PAGE
---
# Page

Status: approved by the owner.

## Context and Design Philosophy

The page is the first [layer](../layers/layers-design.md) that draws. A native
Lidra program shows its screen as a page in the browser the person already has.
The program stays native: it keeps the state, runs the actions and works out the
views. The page only draws what it is told and reports what the person does.

The page's own code is JavaScript, written once as part of the tool. A Lidra
program never contains or sees any of it.

## What the person sees

```
$ lidra run calculator_screen.lid
Showing CalculatorScreen at http://127.0.0.1:52114/#k3v9…
```

The browser opens by itself. A program made with `lidra build` does the same when
it is started. Closing the page ends the program; reloading it does not, and
everything is where it was. If the program ends, the page says so and stops
taking presses.

## The two halves

```mermaid
flowchart LR
  P["Press on the page"] -->|"pressed 12"| A["Action in the native program"]
  A --> S["New state"]
  S --> V["Views worked out"]
  V --> D["Compared with before"]
  D -->|"7 now says 15"| G["Page draws it"]
```

In a trial, a press went to a native program and its answer was on the page in
0.2 ms, and in 2 ms at worst [R1]. A screen draws a new frame every 16 ms, so the distance
cannot be seen.

## What crosses

One WebSocket carries lists of short JSON messages. Each element has a number
for as long as it is shown.

| To the page | Says |
|---|---|
| `Start` | The theme. Everything shown follows |
| `Add`, `Change`, `Gone` | A new element, new values for one, or one that has left |
| `Move` | Which elements stand inside another, in order |
| `Look` | A set of traits, sent once and then named by its number |
| `Say` | A notice, or that it has gone |
| `Count` | How many reports the program has handled |
| `End` | Why the program ends |

| From the page | Says |
|---|---|
| `Hello` | A page is ready, and the address it was opened with |
| `Pressed`, `Changed`, `Done`, `Entered`, `Slid`, `Back` | What was done, to which element |
| `Space`, `Dropped`, `Ticked`, `Heard`, `Handed`, `Opened` | As the layers design lists |

- All changes from one step arrive together and are drawn together, so the person never sees half
  a step.
- A report about an element that has gone is dropped.
- Each report carries a count, and `Count` answers it, also when nothing changed. The
  page takes a field's text from the program only when its last letter has been
  answered. Fast typing never jumps back.
- A game gets its next tick only after its last one was answered. A slow program shows
  fewer frames, and none pile up.
- A packed font, picture or film is no message. The page asks the program for it
  by its number, over HTTP, and keeps it.

A view whose inputs and memory did not change is not worked out again.

## How it is drawn

Each element becomes the browser's own element for that job, so keys, screen
readers, large letters and dark mode work as people expect:

| Lidra | On the page |
|---|---|
| `Button`, `Field`, `Toggle`, `Slider` | `button`, `input` with `label`, a switch, a range |
| `Tabs`, `Choice`, `DayField` | A `tablist`, `select`, a date `input` |
| `Page`, `Words`, `Readout` | `main` with a heading, a paragraph, a label with its value |
| `Row`, `Column`, `Grid`, `Stack` | Flex and grid boxes |
| `Sheet`, `Menu`, `Popup`, `Hint` | `dialog` and popovers. A `Menu` opens from a button with its label |
| `Picker` | A button that opens the system's file chooser |
| `Drawing` | A canvas, and beside it a hidden list of its parts for screen readers |
| `Video`, `Sound` | The browser's player |
| A look's traits | Style rules, with pressed, hovered, focused, narrow and dark as the browser's own conditions |
| `Moves`, `Entering`, `Leaving` | The browser's animations, which run while the program is busy |

A program with no look of its own is still pleasant: one plain theme, with room
around things, clear focus and 44-point targets.

## Addresses and going back

What follows the key in the address is the app's own: `#k3v9…/notes/3`. The page keeps
it in step with `address` of the `Page` shown, and reports `Opened` when a person
opens or types another. The browser's back button sends the `back` of the page shown.

## Kept to this person

Other programs and web pages on the same machine must not reach the screen.

- The server takes connections from this machine only, on a free port.
- The address holds a key, new for each run, that the page must give first. It
  sits after the `#`, which a browser sends to no server.
- A request naming another host or coming from another site's page is refused. That
  stops a site from posing as this address [R2].
- One page at a time. A second one says that the program is already open.
- The page may load pictures, sound and film only from the program and from the
  addresses that the `net` given to `screen.run` allows, and runs no script but its own.
- Text from a program is only ever shown as text. It cannot become part of the page's code.

**A limit:** the browser is started with the whole address, so on a machine where several people are logged in at once, the others can see the key in the list of running
programs. They could open the screen before its owner's browser does. A program that runs as the same person can reach the screen anyway.

## When it ends

| Happens | Then |
|---|---|
| The page is closed or loses the program | The program waits 10 seconds for it to come back, stops its jobs and ends |
| Ctrl-C, or the program meets a bug | The page says that the program has ended; a bug's words and goal are shown |
| No browser can be opened | The address is printed, to open by hand |

## Proof

Tests of Lidra programs keep using the mock screen, which needs no browser. The
page itself is tested by the tool's own tests, which run the sample programs in a real browser,
press the same things, and compare what is shown with what the mock screen
reads.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where it opens | The person's own browser | A window that packs a browser, as Electron does | A whole browser inside every program |
| | | The system's web view | Different on each system. It is weighed in phase 11 |
| Who works out changes | The program | The page | The page would need the views, so they would run in two places |
| Elements | The browser's own | Drawn on a canvas | Screen readers, keys and text entry would all need building again |
| Page code | Written by hand, no packages | React or another library | Only a small part is needed, and it is packed into every program |
| Messages | JSON | A form of our own | A browser reads it quickly, and a person can read it when something is wrong |
| Losing the page | Wait, then end | End at once; run on unseen | A reload would lose everything; an unseen program is never stopped |

## Open Questions & Future Decisions

### Deferred
1. A window of its own, with no address bar: phase 11.
2. Showing the program to another device.

## References

- R1: [docs/trials/page.c](../../trials/page.c) and
  [page.js](../../trials/page.js): 500 presses, one Linux machine, Chromium.
- R2: https://github.com/nccgroup/singularity/wiki/Preventing-DNS-Rebinding-Attacks
