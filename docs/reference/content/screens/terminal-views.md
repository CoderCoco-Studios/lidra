---
title: Terminal views
summary: How the same views draw as rows of characters in a terminal, what each element becomes, the keys, what a terminal leaves out, and the lines form.
---

A terminal is one of the places a Lidra app runs in. It draws the same [views](views.md) as a page in a browser, in rows of characters, with no browser and no window. You write nothing twice: the app line names `terminal`, and the elements and looks you already have are drawn in the terminal's own way.

Use it for tools that live beside a command line: a chat with an agent, a log viewer, a form that asks a few questions. This page covers what changes when the place is a terminal. A program that only prints and reads lines needs no views at all: see [Terminal programs](../platforms/terminal.md).

## An app in a terminal

The app line lists the places an app runs in, and it opens in the first. The file `notes.lid` is a small journal that opens in a terminal and can also open as a page:

```lidra
app Notes on terminal, page "Write down what happens, without leaving the terminal."
  state notes: List<Text> = []
  state loud: Bool = false
```

```lidra
view Front(journal: Notes) {
  Page(title: "Notes") {
    Feed(label: "Notes", look: [Share(1)]) {
      for at, note in journal.notes keyed at {
        Words(if journal.loud { note.uppercase() } else { note })
      }
      if journal.notes.is_empty() { Words("Nothing yet.", tone: Quiet) }
    }
    Progress(label: "Page filled", part: Some(journal.notes.count / 10))
    Toggle(label: "Loud", on: journal.loud, press: shout())
    Writing(send: write)
    Shortcut(label: "Loud", keys: [ControlKey, Character("l")], press: shout())
  }
}

view Writing(send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: End) {
    Hint(words: "Enter keeps the note. /clear empties the list.") {
      Field(
        label: "Note",
        text: draft,
        change: Some(typed),
        enter: Some(submit()),
        lines: 4,
        offers: if draft.starts_with("/") { ["/clear"] } else { [] },
        look: [Share(1)],
      )
    }
    Button(
      label: "Keep",
      press: submit(),
      tone: Strong,
      look: [InTerminal([Hidden])],
    )
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
```

`main` asks for a `system.Screen` as always, and no code asks which place it got. `lidra run notes.lid` draws this in a terminal 60 columns wide and 16 rows tall:

```text
  Notes

  Nothing yet.




  Page filled ─────────────────────────────────────── 0%

  [ ] Loud



  Note
  ▸
 Enter keeps the note. /clear empties the list.
```

After typing `Rain`, Enter, `Sun at noon`, Enter and then `/`, the field offers a command:

```text
  Notes

  Rain
  Sun at noon



  Page filled ━━━━━━━━─────────────────────────────── 20%

  [ ] Loud


    /clear
  Note
  ▸ /
 Enter keeps the note. /clear empties the list.
```

Ctrl+C closes the app. What the terminal held before comes back, and the rows of the `Feed` are printed under it, so the notes are ordinary text afterward:

```text
Rain
Sun at noon
```

To open the same program in another place it lists, name the place: `lidra run notes.lid --on page`. For a built program, set the environment variable `LIDRA_ON=page`. [Where a program runs](../platforms/overview.md) gives the full rule. A place the app does not list is refused:

```console
$ lidra run notes.lid --on window
This program does not run on window. It runs on terminal, page or lines.
  try: in the app line of the program, write on terminal, page, window
```

A terminal view needs a terminal. Where standard input or output is something else, the program says so and ends with status 2, before `main` runs:

```console
$ lidra run notes.lid --on terminal < /dev/null
This program draws in a terminal, and there is none here.
```

## How much of the window

A view with a `Page` takes the whole window. A view without one takes only the rows it needs, under the command that started it.

| What is shown | Room it takes | When the program ends |
| --- | --- | --- |
| A `Page` | The whole window | What the terminal held before comes back. The rows of each `Feed` shown are printed under it, once and in order |
| No `Page` | Only the rows the view needs, or the whole window if they do not fit | What it last showed stays |

The file `cup.lid` has no `Page`:

```lidra
view Front(cup: Cup) {
  Column(gap: Small) {
    Choice(
      label: "Size",
      options: ["Small", "Medium", "Large"],
      chosen: cup.size,
      change: sized,
    )
    Slider(label: "Volume", value: cup.loud, most: 100, change: set)
    Words(
      "A {cup.size} cup at volume {cup.loud}.",
      look: [InTerminal([Weight(Bold)]), InWindow([Letter(Large)])],
    )
  }
}
```

Started in a terminal, with Tab and Enter pressed to open the choice, it draws under the command line and leaves the rest of the window alone:

```text
[ Size: Medium ▴ ]
╭────────────╮━━━━━━━━━━━━●──────────────────────────── 40
│ [▸Small◂]  │t volume 40.
│ [ Medium ] │
│ [ Large ]  │
╰────────────╯
```

When the size of the window changes, everything is laid out again without the program being asked.

:::why
A chat could instead print each finished row at once and redraw only a small part under them. In a trial, narrowing the window then left torn boxes behind or lost finished rows. Taking the whole window while the app runs, and printing the rows when it ends, leaves neither problem.
:::

## What each element becomes

| Lidra | In a terminal |
| --- | --- |
| `Words`, `Readout`, `Prose` | Text |
| `Button` | `[ Ask ]`, filled where `Strong` |
| `Toggle` | `[ ] Loud`, `[x] Loud` |
| `Field` | Its label, then `▸` and the line to type on, with the terminal's real cursor |
| `Slider` | `Volume ━━━━●── 60` |
| `Progress` | A bar with a percentage, or a spinner where `part` is `None` |
| `Tabs` | A row of buttons at the top |
| `Choice`, `Menu` | `[ Size: Medium ▾ ]`, opening a box with the options |
| `DayField` | A field that takes a day written as `2026-12-26` |
| `Sheet`, `Popup` | A box over the rest |
| `Hint` | Its words in the bottom line while what it explains has the keyboard |
| `Shortcut` | Its keys and label in the bottom line, as many as fit |
| `Feed`, `Scroll` | Rows that scroll, with a bar at the edge |
| `Picture` | A PNG or JPEG packed into the program in colored half blocks. Any other picture shows its label |
| `Drawing`, with `frame` too | Block characters, four dots to a cell. `Letters` are real letters |
| `Picker`, `Landing` with `given` | A list of files to choose from |
| `Drag` | Picked up and let go with Enter, moved with the arrows |
| `Video`, `Sound`, a [view drawn by JavaScript](javascript-views.md) | Not there. See [What a terminal leaves out](#what-a-terminal-leaves-out) |

Four elements suit a terminal especially, and work in every place: [`Feed`](elements.md#feed), a list that follows its newest row until the person scrolls up, [`Progress`](elements.md#progress), `Field(lines: 4)`, a field that grows to that many lines, and `Field(offers: [...])`, a field that suggests.

### Sizes and colors

- **A cell counts as 8 points wide and 16 points tall.** `Small` is one column, and `Medium` is two columns or one row. Room rounds to the nearest cell, and half a cell rounds to none.
- **`Narrow` and `Roomy` hold by columns.** With the standard theme, `Narrow` holds under 75 columns and `Roomy` from 105.
- **`Paper` is the terminal's own background.** The app asks the terminal for its colors, to choose light or dark and an ink that can be read. With no answer, words with no `Fill` behind them keep the terminal's own ink.
- **`NO_COLOR` is obeyed.** While that environment variable is set and not empty, nothing is drawn in color. What is selected, strong, failed or has the keyboard is always marked by more than color, such as the `▸` and `◂` around a button that has the keyboard.

## Another arrangement

Where a terminal needs something different, a look says so. `InTerminal(look)` and `InWindow(look)` are [variants](looks.md#terminal-and-window), like `Narrow`: the first holds in a terminal, the second in every other place, and exactly one of them always holds.

`notes.lid` hides its `Keep` button in a terminal, where Enter does the same:

```lidra
    Button(
      label: "Keep",
      press: submit(),
      tone: Strong,
      look: [InTerminal([Hidden])],
    )
```

`cup.lid` gives its last line bold letters in a terminal and large ones elsewhere, with `InTerminal([Weight(Bold)])` and `InWindow([Letter(Large)])`.

The view does not learn which place it is in. There is no value to test, so the logic of an app cannot differ from place to place. Only its looks can.

## Keys

Everything that can be pressed, typed in or moved can be reached with keys alone.

| Key | Does |
| --- | --- |
| Tab, Shift+Tab | Goes to the next or the previous thing to press or type in. The first field has the keyboard at the start |
| Enter, Space | Presses. In a field, Enter sends the field's `enter` |
| Shift+Enter, Alt+Enter, Ctrl+J | A new line in a field with `lines`. Some terminals cannot tell Shift+Enter from Enter |
| Arrows, Page Up, Page Down | Move in a menu, a grid, a `Feed` or a `Scroll` |
| Escape | Sends the `close` of a sheet or a popup, or the `back` of a page, unless a `Shortcut` shown has that key |
| Ctrl+F | Finds words in a `Feed` or a `Scroll` |
| Ctrl+C | Closes the app, always |
| Ctrl+Z | Puts the terminal back and pauses the program. Coming back draws everything again |

- In a field with `lines` and no `enter`, Enter is a new line.
- Enter picks up a [`Drag`](input.md#dragging), the arrows move it, and Enter lets it go.
- A [`Shortcut`](input.md#keys) of one letter acts only while no field has the keyboard.
- Pasted text goes into the field that has the keyboard, whole. A line break in it sends no `enter`.
- While a `Page` is shown, the mouse presses, scrolls and drags, and dragging over words copies them.

The bottom line shows the hint of what has the keyboard, or else the shortcuts on the screen. Here Tab has moved the keyboard away from the field, whose mark changes from `▸` to `›`, and the bottom line lists the shortcut:

```text
  [ ] Loud



  Note
  ›
 Ctrl+L Loud
```

`lidra check` lists the shortcuts of an app on `terminal` that some terminals cannot send, and refuses one with Control and `c`. [Keys in a terminal](input.md#keys-in-a-terminal) shows both.

## What a terminal leaves out

`lidra check` compares what a program uses with what each place has.

| Kind | In a terminal | Result |
| --- | --- | --- |
| Finish | `Shade`, `Blur`, `Fade`, `Face`, `Turn`, `Scale`, `Hovered`, `Dragged` and all [motion](motion.md) | Dropped. `check` lists each under `Finish dropped on terminal` |
| Finish | `Letter` | Words keep one size. `check` lists it |
| Substance | `Video`, `Sound`, a view drawn by JavaScript | Cannot be shown. `check` refuses an app that lists `terminal` and uses one |

`Fill`, `Inked`, `Weight`, `Edge`, `Corner`, `Pad`, sizes, and the variants `Dark`, `Narrow`, `Roomy`, `Focused` and `Selected` are drawn, as are `Stick`, `Placed` and `Pinned`.

```console
$ lidra check cup.lid
OK: 1 app, 1 function, 2 actions, 1 view, 3 tests (3 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
Finish dropped on terminal: Letter (cup.lid:19).
native: yes. page: no, it draws in the terminal alone (cup.lid:1). wasm: no, it has a Screen. phone: no, it does not list phone (cup.lid:1).
```

## Kept safe

- **Text is only text.** Words from a file, the network or an AI model may hold control codes that command a terminal: to change the clipboard, hide words or send data away. The terminal view shows every such character as a visible mark and never sends one. Only Lidra writes codes.
- **The terminal is put back.** The cursor, the colors, the mouse and the window are as before when the program ends, meets a bug, or is told to stop. Only a forced kill is beyond this.
- **Printing waits.** While a screen is drawn in a terminal, what the program prints with [`terminal.print`](../library/terminal.md#terminalprint) or `complain` is held, and written in order when the screen ends. Reading lines from the `system.Terminal` while a screen is shown there is a bug.

## The lines form

A screen reader cannot follow a window that is redrawn, and neither can a program that reads another program's output. `lines` is a second form of the terminal place for them. It draws nothing. It prints the lines that [`read()`](views.md#reading-a-view-in-a-test) gives, numbers what can be used, and after each step prints only the lines that changed.

Any app that lists `terminal` runs this way with `--on lines`, or with `LIDRA_ON=lines` for a built program. Here the answers are read from standard input: `2` and `Rain`, `2` and `Sun`, then `1`:

```console
$ printf '2\nRain\n2\nSun\n1\n' | lidra run notes.lid --on lines
Notes
Notes
Nothing yet.
Page filled: 0%
[1] Loud: off
[2] Note:
Enter keeps the note. /clear empties the list.
[3] Loud
Type the words, or nothing to empty it.
Gone: Nothing yet.
Rain
Page filled: 10%
Type the words, or nothing to empty it.
Sun
Page filled: 20%
RAIN
SUN
[1] Loud: on
```

The rules of the form:

| You type | The app |
| --- | --- |
| The number of a button, a toggle, a tab, a tile or a link | Presses it |
| The number of a field | Asks for the words, then sets them and sends the field's `enter`. An empty answer empties the field |
| The number of a slider | Asks for a number in its range |
| The number of a `Choice` | Asks for one of its options |
| The number of a `DayField` | Asks for a day such as `2026-12-26` |
| The number of a `Picker` or a `Landing` that takes files | Asks where the file is, and reads it |
| The number of a `Drag` | Asks for the name of the `Landing` to let it go on |
| An empty line | Prints every line again |
| Anything else | "Type one of the numbers, or nothing to read everything again." |

- A number stays with its element for as long as the element is shown, so an agent can keep using it.
- A line that is no longer on the screen is announced as `Gone:` with its words.
- A page's `back`, a sheet's or popup's `close` and a `Shortcut` with no button of the same label get lines of their own: `Back`, `Close`, or the shortcut's label.
- The message of an action that failed is printed as a line.
- When the input ends, the app ends.
- `InTerminal` holds in the lines form too, and control characters are shown as marks.

For an AI agent this is a way to use an app without seeing it. To look at one instead, see `lidra draw` below.

## Tests and looking

A [`doing` test](testing.md) never draws, and needs no change for a terminal. Three things are specific to it:

- **Which variant holds.** In a `doing` test, `InTerminal` holds when `terminal` is the first place in the app line. `system.Screen.mock(steps: ..., terminal: true)` makes it hold in a test you write out.
- **The picture.** `drawn(columns:, rows:)`, on a view or on a mock screen, gives the rows of characters a terminal of that size would show:

```lidra
test {
  const screen = system.Screen.mock(
    steps: [Slide(label: "Volume", value: 60)],
    terminal: true,
  )
  screen.run(Front)
  screen.drawn(columns: 40, rows: 3) == [
    "[ Size: Medium ▾ ]",
    "Volume ━━━━━━━━━━━━━━━━━●────────── 60",
    "A Medium cup at volume 60.",
  ]
}
test Front(Cup()).drawn(columns: 40, rows: 3) == [
  "[ Size: Medium ▾ ]",
  "Volume ━━━━━━━━━━━●──────────────── 40",
  "A Medium cup at volume 40.",
]
```

- **`lidra draw`** prints that picture for the starting state of the program, so that an agent can look at its own work:

```console
$ lidra draw cup.lid --rows 3 --columns 50
[ Size: Medium ▾ ]
Volume ━━━━━━━━━━━━━━━●────────────────────── 40
A Medium cup at volume 40.
```

[lidra draw](../tool/draw.md) lists its options. The page [Testing a screen](testing.md#seeing-the-picture) says what the picture includes.

:::note
In Lidra 0.2.0 the tool's own tests of terminal views run on Linux only.
:::

## Common mistakes

| Mistake | What happens |
| --- | --- |
| Running an app that lists `terminal` first from a script or a pipe | "This program draws in a terminal, and there is none here." Use `--on lines`, or another place |
| Using `Video` in an app that lists `terminal` | The checker refuses: "Video cannot be shown on terminal, which this app says it runs on" |
| Relying on `Letter(Huge)` for a heading | A terminal has one size of letters. Add `InTerminal([Weight(Bold)])` |
| Calling `terminal.ask` while the screen is shown | A bug. Ask with a `Field` |
| An app, type or view named like a step, such as `Pick` | The name hides the step in that file, and `Pick(label: ...)` in a test no longer means the step. Choose another name |

## See also

- [Screens overview](overview.md#one-description-several-places), for the places an app runs in
- [Looks](looks.md#terminal-and-window), for `InTerminal` and `InWindow`
- [Terminal programs](../platforms/terminal.md), for programs that print and read lines
- [Where a program runs](../platforms/overview.md), for `--on` and `LIDRA_ON`
- [lidra draw](../tool/draw.md)
- Next: [Views drawn by JavaScript](javascript-views.md)
