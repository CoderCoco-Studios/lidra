---
title: The browser
summary: The page place, where a native program shows its screen in the person's browser, with how it is kept private and how it ends.
---

The `page` place shows an app in the browser the person already has. The program stays a native program on the same machine: it holds the state, runs the actions and works out the views. The page draws what it is told and reports what the person does. No browser is packed into your program, and nothing in your code names HTML, CSS or JavaScript.

`page` is the place with everything: every element, look and movement of the standard library works there, and the other places are measured against it. Use it for an app that holds a view drawn by JavaScript, on a machine without a desktop, and whenever a tab in the browser is what you want.

A second way to reach a browser is `lidra build --page`, which turns the whole program into WebAssembly so that no native program is needed at all. That output is on [WebAssembly](webassembly.md). This page is about the native program and its page.

## Running an app as a page

List `page` first in the `on` line, or pick it for one run:

```lidra
app Counter on page, terminal "Count things, one press at a time."
  state count: Int = 0
```

```console
$ lidra run counter.lid
Showing Counter at http://127.0.0.1:39451/#pgJXxRrgqfs0M6C1flVT7m7BZeNQLAJz
```

The browser opens at that address by itself. `lidra run counter.lid --on page` picks the page for an app that lists it later in its list, and `LIDRA_ON=page` does so for a built program. An app with no `on` line opens as a page where no window can open, as [Where a program runs](overview.md#the-rule-that-picks-a-place) says.

A program made with `lidra build` does the same when it is started: it prints the address, opens the browser, and serves the page until it ends.

| | What is needed |
| --- | --- |
| To build | The `lidra` tool |
| To run | A browser on the same machine |
| On Linux | The address is opened with `xdg-open` |
| On Windows | The address is opened with the system's default browser, or with the program that the environment variable `BROWSER` names |
| With no browser, or no desktop | The address is printed, to open by hand |

## The two halves

```text
  Press on the page  --"pressed 12"-->  Action in the native program
                                               |
                                          New state
                                               |
                                        Views worked out
                                               |
  Page draws it  <--"7 now says 15"--  Compared with before
```

One WebSocket carries short JSON messages in both directions. Each element has a number for as long as it is shown.

- All changes from one step arrive together and are drawn together, so the person never sees half a step.
- The page never waits for the program inside a frame. It goes on taking typing, scrolling, following a pointer and running motion while the program is busy.
- Fast typing never jumps back: the page takes a field's text from the program only when its last letter has been answered.
- A game gets its next tick only after its last one was answered. A slow program shows fewer frames, and none pile up.
- A view whose inputs and state did not change is not worked out again.
- A packed font, picture or film is not a message. The page asks the program for it once, over HTTP, and keeps it.

:::why
The program works out what changed, not the page. If the page did, the views would have to run in two places. The messages are JSON because a browser reads it quickly and a person can read it when something is wrong.
:::

## What each element becomes

Each element becomes the browser's own element for that job, so keys, screen readers, large letters and dark mode work as people expect.

| Lidra | On the page |
| --- | --- |
| `Button`, `Field`, `Toggle`, `Slider` | `button`, `input` with `label`, a switch, a range |
| `Tabs`, `Choice`, `DayField` | A `tablist`, `select`, a date `input` |
| `Page`, `Words`, `Readout` | `main` with a heading, a paragraph, a label with its value |
| `Row`, `Column`, `Grid`, `Stack` | Flex and grid boxes |
| `Sheet`, `Menu`, `Popup`, `Hint` | `dialog` and popovers |
| `Picker` | A button that opens the system's file chooser |
| `Drawing` | A canvas, with a hidden list of its parts for screen readers |
| `Video`, `Sound` | The browser's player |
| A look's traits | Style rules. Pressed, hovered, focused, narrow and dark are the browser's own conditions |
| `Moves`, `Entering`, `Leaving` | The browser's animations, which run while the program is busy |

An app with no look of its own gets one plain theme, with room around things, clear focus and 44-point targets.

## The title, addresses and going back

- **The tab's title** is the `title` of the `Page` shown.
- **The address** has two parts after the `#`: a key, and then the app's own part, as in `#k3v9.../notes/3`. The page keeps the app's part in step with the `address` of the `Page` shown, so a person can share or bookmark a place in the app. When a person opens or types another address, the function given to `screen.run(opened: ...)` turns it into an action.
- **The browser's back button** sends the `back` of the page shown.

A browser lets film and sound start only after the person has pressed something on the page. In a [window](window.md), they may start by themselves.

## Kept to this person

Other programs and other web pages on the same machine must not reach the screen.

| Guard | What it does |
| --- | --- |
| Local only | The program listens on `127.0.0.1`, on a free port, and takes connections from this machine alone |
| A key | The address holds a key, new for each run, that the page must give first. It stands after the `#`, which a browser sends to no server |
| Host and origin | A request that names another host, or comes from another site's page, is refused. That stops a site from posing as this address |
| One page | A second page says that the program is already open |
| Content policy | The page loads pictures, sound and film only from the program and from the addresses that the `net` given to `screen.run` allows, and runs no script but Lidra's own |
| Text is text | Words from the program are only ever shown as text. They cannot become part of the page's code |

:::warning
The browser is started with the whole address, key included. On a machine where several people are logged in at the same time, the others can see it in the list of running programs and could open the screen first. On such a machine, prefer a [window](window.md), which opens no port.
:::

## When it ends

| What happens | Then |
| --- | --- |
| The page is reloaded | Nothing is lost. The program goes on, and the page shows everything where it was |
| The page is closed, or loses the program | The program waits 10 seconds for a page to come back, then stops its jobs and ends |
| A second page is opened | It says "This program is already open." and asks to close the other |
| Ctrl-C in the terminal | The page says that the program has ended and stops taking presses |
| The program meets a bug that ends it | The page shows the bug's words and goal |

A reload keeps everything because the state lives in the native program. In a page built with `--page` the program lives inside the page, so a reload starts it anew.

:::why
Ending at once when the page goes would lose everything on a reload. Running on unseen would leave programs that nobody ever stops. Ten seconds covers a reload and nothing more.
:::

## A page with no native program

Two commands put the whole program into the browser, as WebAssembly:

| Command | Does |
| --- | --- |
| `lidra build counter.lid --page` | Writes the folder `counter_page`, which any web host can give out |
| `lidra run counter.lid --on web` | Builds the same page and serves it on this machine |

They need a newer browser than the native page does, and a program there can use less. Both are on [WebAssembly](webassembly.md).

## Testing

A test of your program uses a mock screen and needs no browser, as [Testing a screen](../screens/testing.md) explains. The page itself is tested by Lidra's own tests, which run the example programs in a real browser, press the same things, and compare what is shown with what the mock screen reads.

## See also

- [Screens overview](../screens/overview.md): state, views and actions.
- [Where a program runs](overview.md): the places and the rule that picks one.
- [Its own window](window.md): the same page in a window, with no port.
- [WebAssembly](webassembly.md): the page as a folder for a web host.
- [Views drawn by JavaScript](../screens/javascript-views.md): the one thing only a page can show.
- [JavaScript libraries in pages and .wasm files](javascript-in-wasm.md): calling the browser from Lidra.
