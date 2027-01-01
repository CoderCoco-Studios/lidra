# Terminal specs

Design: [terminal-design.md](terminal-design.md). "Reject" means report a problem and not run the program.
A "window" is the part of the terminal the program may draw in.

## Choosing where it runs

- [x] **TERM-001**: The checker shall accept `on` and one or more different layer names on an `app` line, after its name and `in` and before its goal, and take an app without it as one that lists no layer.
- [x] **TERM-002**: If an app uses substance that a layer listed after `on` lacks, then the checker shall reject it and name the line and the layer.
- [x] **TERM-003**: When a program with a `system.Screen` starts, it shall open on the layer that `--on` or `LIDRA_ON` names, or else on the first after `on`, or else as WINDOW-030 says.
- [x] **TERM-004**: Where an app lists layers, if `--on` or `LIDRA_ON` names one that it does not list, then the program shall end with code 2, name those it lists and say how its author adds the other, if that one is on a computer, except that `lines` shall be allowed wherever `terminal` is listed.
- [x] **TERM-005**: If the terminal layer is chosen and standard input or output is not a terminal, then the program shall say so and end with code 2 before `main` runs.

## Room

- [x] **TERM-010**: While a `Page` is shown, the layer shall draw in the whole window, leaving what the terminal held before untouched.
- [x] **TERM-011**: When the program ends while a `Page` is shown, the layer shall bring back what the terminal held before and print under it every row of each `Feed` shown, once and in order.
- [x] **TERM-012**: While no `Page` is shown, the layer shall draw only the rows the view needs, under what was printed before, and in the whole window if those rows do not fit.
- [x] **TERM-013**: When a program ends while no `Page` is shown, the layer shall leave what it last drew.
- [x] **TERM-014**: When the size of the window changes, the layer shall lay everything out again without asking the program.

## New elements

- [x] **TERM-020**: The standard library shall declare `Feed` with a required label and children, `Progress` with a required label and `part: Option<Decimal>`, and `lines` and `offers` as inputs of `Field`, and every layer that draws shall show them.
- [x] **TERM-021**: While the person has not scrolled a `Feed` up, a layer shall keep its newest row in sight. While they have, it shall leave their place and show how many rows have come since.
- [x] **TERM-022**: `read()` shall give the label of a `Feed` before its rows, and `label: 40%`, or the label alone where `part` is `None`, for a `Progress`.
- [x] **TERM-023**: When a person chooses one of a field's `offers`, the field shall take that text and send its change.

## Drawn

- [x] **TERM-030**: The layer shall draw each element and trait as the design's table says, a packed PNG or JPEG in colored half blocks and any other picture by its label, and `lidra check` shall list the finish it drops.
- [x] **TERM-031**: The layer shall count a cell as 8 points wide and 16 tall for every size and for `Narrow` and `Roomy`, and round room to the nearest cell, half a cell to none.
- [x] **TERM-032**: Where the terminal tells its background color, the layer shall choose light or dark by it and count it as the fill `Paper` in LOOK-020. Where it does not, words with no `Fill` behind them shall have the terminal's own ink.
- [x] **TERM-033**: While the environment holds a `NO_COLOR` that is not empty, the layer shall draw no color.
- [x] **TERM-034**: The layer shall mark what is selected, strong, failed or has the keyboard by more than color.
- [x] **TERM-035**: The layer shall never split a cluster of characters that is read as one, and shall place the cursor anew after each whose width terminals disagree on.
- [x] **TERM-036**: The checker shall accept `InTerminal(look)` and `InWindow(look)` as variants, the first holding on the terminal layer and in `lines`, the second on every other.
- [x] **TERM-037**: The layer shall send only the cells that differ from the last drawing, at most 60 times a second, as one update where the terminal allows.

## Keys and mouse

- [x] **TERM-040**: The layer shall do for each key what the design's table says, such that everything that can be pressed, typed in or moved can be reached with keys alone.
- [x] **TERM-041**: While a field has the keyboard, a `Shortcut` whose keys are one character shall not act.
- [x] **TERM-042**: If an app `on terminal` has a `Shortcut` with Control and `c`, then the checker shall reject it.
- [x] **TERM-043**: `lidra check` shall list each `Shortcut` of an app `on terminal` whose keys some terminals cannot tell from another key.
- [x] **TERM-044**: When text is pasted, the layer shall put all of it in the field that has the keyboard and run no `enter`.
- [x] **TERM-045**: While a `Page` is shown, the layer shall take presses, scrolling and dragging of the mouse, and when words are dragged over shall copy them to the clipboard.
- [x] **TERM-046**: The layer shall show the keys and label of each `Shortcut` shown in the bottom line, as many as fit.

## Kept safe

- [x] **TERM-050**: The layer shall show each control character in a program's text as a visible mark, apart from line breaks and tabs, and shall never send one to the terminal.
- [x] **TERM-051**: When the program ends, meets a bug, or is told to stop by a signal it can answer, the layer shall put back the terminal's cursor, colors, mouse, keys and window before anything else is written.
- [x] **TERM-052**: While a screen is drawn in a terminal, `print` and `complain` shall be held, and written in order when it ends.
- [x] **TERM-053**: If a program reads from its `system.Terminal` while a screen is shown there, in `lines` too, then it shall be a bug.
- [x] **TERM-054**: When Ctrl+Z is pressed, the layer shall put the terminal back as TERM-051 says and pause the program, and when it goes on shall draw everything again.

## Lines

- [x] **TERM-060**: Where `lines` is chosen, the program shall print what `read()` gives with no drawing, and after each step only the lines that differ, with `Gone:` before each that is no longer there. An empty line typed shall print all of them again.
- [x] **TERM-061**: Where `lines` is chosen, each thing that can be pressed, typed in, moved or given a file shall have a number that stays while it is shown, and typing that number shall press it or ask for what it needs. A page's `back`, a sheet's `close` and a `Shortcut` with no button of the same label shall have a line of their own.

## Tests

- [x] **TERM-070**: `drawn(columns:, rows:)` on a `View` and on a mock screen shall give the rows of characters the layer would show in a window of that size.
- [x] **TERM-071**: `lidra draw` shall print `drawn` for the starting state of a program's app, in 80 columns and 24 rows unless told otherwise.
- [x] **TERM-072**: A mock screen shall count `InTerminal` as holding where it is given `terminal: true`, and in a `doing` test where `terminal` is the first layer after `on`.
