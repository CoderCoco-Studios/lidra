# Motion specs

Design: [motion-design.md](motion-design.md). "Reject" means report a problem and
not run the program. MOVE-001 to MOVE-019 are in phase 3. MOVE-020 to MOVE-039
are in phase 4. MOVE-040 on are in phase 10.

## Checked and tested

- [x] **MOVE-001**: The standard library shall declare the traits `Moves(how)`, `Entering(traits)`, `Leaving(traits)`, `Calm(traits)` and `Dragged(traits)`, and `how` as `Spring(bounce:)`, `Timed(over:, curve:)` or `Still`.
- [x] **MOVE-002**: A mock screen shall hold every element at its end look and place at once.
- [x] **MOVE-003**: When a line of a view is no longer shown, a mock screen shall leave its element out of `read()` and of what a step can find, whatever its `Leaving` says.
- [x] **MOVE-004**: No element or trait shall take an action to run when a movement ends.
- [x] **MOVE-005**: The standard library shall declare `Drag(label:, along:, drop:)` as a view that takes children, `Landing(label:)`, and `Drop` as a record of how far, how fast and onto which landing.
- [x] **MOVE-006**: The step `LetGo(label:, across:, down:, onto:)` shall send the `drop` of the one `Drag` with that label a `Drop` with those values and no speed.
- [x] **MOVE-007**: If `Moves`, `Entering`, `Leaving` or `Dragged` stands inside itself, then the checker shall reject the look.

## Drawn

- [x] **MOVE-020**: When the look, place or size of an element whose look holds `Moves` changes, a layer shall carry it there as `how` says, and shall need no answer from the program until it arrives.
- [x] **MOVE-021**: When the look, place or size of an element with no `Moves` changes, a layer shall show the change at once.
- [x] **MOVE-022**: When an element with `Entering` first appears, a layer shall start it from that look.
- [x] **MOVE-023**: When an element with `Leaving` is removed, a layer shall keep drawing it until it reaches that look, and shall take no press on it.
- [x] **MOVE-024**: When a keyed element with `Moves` comes back in another place of its list, a layer shall move the same element there.
- [x] **MOVE-025**: When an element's end changes while it travels, a layer shall carry on from where it is and how fast it is going.
- [x] **MOVE-026**: While the system asks for less motion, a layer shall apply `Calm` where a look has it, and elsewhere shall replace travel across the screen and changes of size by a fade of at most 200 milliseconds.
- [x] **MOVE-027**: While a `Drag` is held, a layer shall move it with the pointer along the directions it allows, with its `Dragged` look, and shall send the program nothing.
- [x] **MOVE-028**: When a `Drag` is let go, a layer shall send its `drop` once, and when the program has answered shall carry the element from where it was let go to its place, a `Spring` taking over its speed.
- [x] **MOVE-029**: While a `Drag` has the keyboard, a layer shall move it by the arrow keys and send its `drop` when Enter is pressed.

## One thing on two pages

- [x] **MOVE-041**: When an element with `Same(name)` appears in the step in which another with that name leaves, a layer shall start it from the place and size of the one leaving, and carry it to its own as `Moves` says, or in a quarter of a second.
- [x] **MOVE-044**: When an element takes over from another by `Same`, a layer shall hide the one leaving at once, and shall apply of the new one's `Entering` look only what changes neither place nor size.
- [x] **MOVE-045**: If the one leaving was still travelling, then the one that takes over shall start from where it was on its way.
- [x] **MOVE-046**: `Same` shall count as finish under LAYER-020.

Motion that follows a place, or passes through stages, is in
[longer motion](../longer/longer-specs.md).
