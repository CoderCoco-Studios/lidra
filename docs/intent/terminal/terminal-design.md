---
prefix: TERM
---
# Terminal

Status: approved by the owner and built, apart from what is deferred below. Tried on Linux.

## Context and Design Philosophy

The terminal is a [layer](../layers/layers-design.md): it draws the same [views](../screens/screens-design.md)
as the [page](../page/page-design.md), in rows of characters, with no browser. Three things lead:

1. **One view, both places.** Where a terminal needs another arrangement, a look says so.
2. **The keyboard reaches everything.**
3. **The terminal is left as it was found.**

## Choosing where it runs

```
app Helper on terminal, page "Ask a helper questions without leaving the terminal."
```

`on` lists the layers the app promises to work on. It opens on the first, and `lidra run helper.lid --on page`
picks another. For a built program the person sets `LIDRA_ON=page`. With no `on`, the program
picks a window or the page, as the [window design](../window/window-design.md#when-an-app-names-no-place) says.

`main` still asks for a `system.Screen`, and no code asks which layer it got. What a listed layer cannot show is an error
that names the line. Where there is no terminal to draw in, the program says so and ends with code 2.

## How much of the window

| What is shown | Room | When it ends |
|---|---|---|
| A `Page` | The whole window | What was in the terminal before comes back. The rows of each `Feed` shown are printed under it |
| No `Page` | Only the rows it needs, under the command. The whole window if it does not fit | What it last showed stays |

So a chat holds still while it runs, and is ordinary text afterwards. The
other way is to print finished rows at once and draw a small part under them. In a [trial](../../trials/terminal/README.md),
narrowing the window then left torn boxes behind, or lost finished rows, while the whole window left neither.
Claude Code has both, and starts many new users in the whole window [R1]. A view with no `Page` can
still leave an old copy above it after a resize.

## New elements, on every layer

| Element | Is |
|---|---|
| `Feed(label:) { ... }` | Rows that grow at the end, such as a chat or a log. It follows the newest until the person scrolls up, then says how many have come |
| `Progress(label:, part:)` | How far something is, from 0 to 1, or only that it goes on, with `None` |
| `Field(lines: 6)` | A field that grows to that many lines |
| `Field(offers: [...])` | A list to choose from while typing, such as commands |

## What each thing becomes

| Lidra | In a terminal |
|---|---|
| `Button`, `Toggle` | `[ Ask ]`, filled where `Strong`; `[x] Milk` |
| `Field`, `Slider` | The label, then `▸` and a filled box with the real cursor in it; `Volume ━━━━●── 60` |
| `Tabs`, `Choice`, `DayField` | A row of buttons, a menu, and a field that takes `2026-12-26` |
| `Sheet`, `Menu`, `Popup` | A box over the rest |
| `Hint` | Words in the bottom line while what it explains has the keyboard |
| `Shortcut` | Its keys and label in the bottom line |
| `Picture` | Colored half blocks for a packed PNG or JPEG, which Lidra reads while building. Its label is always there, alone for any other |
| `Drawing`, games too | Block characters, four to a cell. `Letters` are real letters |
| `Picker`, `Landing` with `given` | A list of files, drawn by the layer |
| `Fill`, `Inked`, `Weight`, `Edge`, `Corner` | Background, color, bold, a line, a round corner |
| `Dark`, `Narrow`, `Roomy`, `Focused`, `Selected`, `Stick`, `Placed`, `Pinned` | As on a page |
| `Shade`, `Blur`, `Fade`, `Face`, `Turn`, `Scale`, `Hovered`, `Moves` and the rest of motion | Finish: dropped, and `check` lists it |
| `Letter` | Finish: larger words are bold |
| `Video`, `Sound`, `import view` | Substance: not there |

**Sizes.** A cell counts as 8 points wide and 16 tall. `Small` is then one column and `Medium` two columns or one row, and
`Narrow` holds under 75 columns. Room rounds to the nearest cell, and half a cell to none.

**Colors.** `Paper` is the terminal's own background. The layer asks the terminal for its colors, to choose light or
dark and an ink that can be read. With no answer, words keep the terminal's own ink wherever there is no
`Fill`. `NO_COLOR` is obeyed, and what is selected, strong or failed is marked by more than color.

## Another arrangement

```
Button(label: "Ask", press: submit(), tone: Strong, look: [InTerminal([Hidden])])
```

`InTerminal(look)` and `InWindow(look)` are variants like `Narrow`, and one of them always holds. The layer picks, and the view
does not learn which.

## Keys

| Key | Does |
|---|---|
| Tab, Shift+Tab | The next or previous thing to press or type in. The first field has the keyboard at the start |
| Enter, Space | Press. In a field, Enter is the `enter` it was given |
| Shift+Enter, Alt+Enter or Ctrl+J | A new line in a field with `lines`. Some terminals cannot tell Shift+Enter from Enter [R2] |
| Arrows, Page Up, Page Down | Move in a menu, a grid, a `Feed` or a `Scroll` |
| Escape | The `close` of a sheet or the `back` of a page, unless a `Shortcut` shown has it |
| Ctrl+F | Finds words in the `Feed` or `Scroll` |
| Ctrl+C | Closes the app. A `Shortcut` with these keys is an error for an app `on terminal` |
| Ctrl+Z | Steps aside, and coming back draws everything again |

- In a field with `lines` and no `enter`, Enter is a new line.
- Enter picks up a `Drag`, arrows move it, and Enter lets it go.
- A `Shortcut` of one letter acts only when no field has the keyboard.
- `check` lists each shortcut that some terminals cannot send, such as Ctrl+I, which is Tab to them.
- Pasted text goes into the field whole. A line break in it sends nothing.
- While a `Page` is shown the mouse presses, scrolls, and selects and copies.

## Kept safe

- **Text is only text.** Words from a file, the network or an AI may hold codes that command a terminal: to change
  the clipboard, hide words or send data away [R3]. The layer shows such characters as visible marks. Only the layer writes codes.
- **Always put back.** The cursor, colors, mouse and window are as before when the program ends, meets a bug, or is told
  to stop. Only a forced kill is beyond this.
- **Printing.** While a screen is shown, what the program prints or complains of is held and written when it ends. Reading
  lines from the `system.Terminal` then is a bug.

## For a screen reader, and for an agent

A screen reader cannot follow a window that is redrawn. `LIDRA_ON=lines` runs any app that has `on terminal` with no
drawing. It prints the lines `read()` gives, and then only those that change. Things to press are numbered, and
the person types a number, then the words if it is a field. Claude Code has such a mode [R4]. An
AI agent can use an app this way too:

```
$ printf '1\nRain\n' | LIDRA_ON=lines ./journal
Journal
Notes
Nothing yet.
[1] Note:
Type the words, or nothing to empty it.
Gone: Nothing yet.
Rain
```

## Tests

`doing` tests need no change, and never draw. To see the picture:

- `Front(helper).drawn(columns: 80, rows: 24)`, also on a mock screen, gives the rows of text as a terminal would show them.
- `lidra draw helper.lid --columns 80` prints that for the starting state, so an agent can look at its own work.
- `system.Screen.mock(steps:, terminal: true)` makes `InTerminal` hold. A `doing` test uses the first layer after `on`.

The tool's own tests press keys and use the mouse in tmux, resize it, and read its screen.

## How it runs

The layer is part of the program and draws on its own thread, from the same data that the page gets. It gathers
changes and draws at most 60 times a second, only the cells that differ, as one update where the terminal allows [R5].

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Views for the terminal | The same ones | Elements of its own | An app would be written twice |
| A chat's rows | Whole window, printed at the end | Printed as they finish | Resizing tears it, and a printed row cannot change |
| Where it runs | Listed by the app, chosen by the person | Worked out from how it was started | An app drawn for a terminal would open elsewhere at times. Only an app that lists nothing leaves it open |
| Asking which layer | Two variants of a look | A value the code can test | Logic would differ by layer |
| Pictures | Read while building | A reader inside each program | A program needs only the colors, and a broken file is found by the tool |
| Ctrl+C | Always closes | A key like others | A person must always be able to get out |

## Open Questions & Future Decisions

### Deferred
1. `Markdown`, words with headings and lists as an AI writes them, as `Prose` and rows.
2. Lending the terminal to another program, such as an editor.
3. Real pixels for a `Picture`, in terminals that can show them.
4. Right-to-left writing.
5. Keys held in a game, where a terminal does not report letting go.
6. Windows, tried with publishing.

## References

- R1: https://code.claude.com/docs/en/fullscreen
- R2: https://blog.fsck.com/agent-blog/2026/02/26/terminal-keyboard-protocol/
- R3: https://embracethered.com/blog/posts/2024/terminal-dillmas-prompt-injection-ansi-sequences
- R4: https://code.claude.com/docs/en/accessibility
- R5: https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md
