# Places specs

Design: [places-design.md](places-design.md). "Reject" means report a problem and
not run the program.

## In a corner

- [x] **PLACE-001**: The standard library shall declare the trait `Placed(across: Align, down: Align)`, and a layer shall put a child of a `Stack` that has it there in place of the stack's `align`, `Stretch` filling that direction.
- [x] **PLACE-002**: While a child of a `Stack` has `Placed`, its `Fill` shall cover only its own room.
- [x] **PLACE-003**: If a test shows an element with `Placed` that does not stand directly in a `Stack`, then the test shall fail and name the trait and the `Stack` it needs.

## At the window's edge

- [x] **PLACE-010**: The standard library shall declare the trait `Pinned(side: Side)`, and a layer shall hold an element that has it at that edge of the window while the page scrolls, as long as the edge or as wide as its `Width` and then in the middle.
- [x] **PLACE-011**: While something is pinned to an edge, the page shall leave room there as deep as it, also after its size changes.
- [x] **PLACE-012**: Where an element with `Pinned` stands in a `Sheet` or a `Popup`, a layer shall hold it at that edge of it.
- [x] **PLACE-013**: A layer shall draw `Sheet`, `Menu`, `Popup` and `Hint` over what is pinned.

## Beside something

- [x] **PLACE-020**: The standard library shall declare `Popup(shows: View, open: Bool, close: Action, side: Side = Bottom, align: Align = Start, look:)` with a block.
- [x] **PLACE-021**: While `open` is true, a mock screen shall hold what `shows` gives after the block, and while it is false nothing of it.
- [x] **PLACE-022**: When the person presses Escape or outside a popup and its block, a layer shall send the `close` of the topmost popup that this is outside of, and the step `Back` shall send it for the last one shown.
- [x] **PLACE-023**: A press on a popup's block shall not send its `close`.
- [x] **PLACE-024**: A layer shall draw a popup over the page on the side given, or on the opposite side where the first has no room and the opposite has more, and line up the ends that `align` names.
- [x] **PLACE-025**: When the page scrolls, changes or changes size, a layer shall keep a popup beside its block, and out of sight while the block is.
- [x] **PLACE-026**: When a popup opens, the keyboard shall stay where it is and the next Tab shall go into the popup. When it closes with the keyboard inside, a layer shall give the keyboard to its block.
- [x] **PLACE-027**: Where a popup has no `Fill`, a layer shall draw it on the theme's panel, and the checks of LOOK-022 shall count that as the fill behind its words.
- [x] **PLACE-028**: Where a program is read in plain lines, an open popup shall come after its block and begin with a line that closes it.

## A menu's open list

- [x] **PLACE-030**: `Menu` shall take `list: List<Trait>`, and a layer shall draw the box that opens with it, on the theme's panel where it has no `Fill`.
- [x] **PLACE-031**: The checks of LOOK-021 and LOOK-022 shall use `list` for what lies in a menu, and `look` for its button.

## In a grid

- [x] **PLACE-040**: `Hint`, `Popup`, `Sheet`, `Shortcut` and `Sound` shall take no cell of a `Grid`.
