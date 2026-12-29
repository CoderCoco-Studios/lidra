# Surface specs

Design: [surface-design.md](surface-design.md). Not part of
Lidra: kept for a project of its own.

## Declared and checked

- [D] **SURF-001**: The standard library shall declare `Surface(label:, scene:, frame:)`, with `scene` a function from a `Size` to a `Scene`, and `Scene`, `Pass`, `Draw`, `Data` and `Matrix` as the design gives them.
- [D] **SURF-002**: If a packed `.wgsl` file is not a valid shader, then the checker shall report it at its line and column in that file.
- [D] **SURF-003**: If a `Draw` leaves out a name that its shader reads, gives one that it does not have, gives data of another kind, or gives numbers that do not fill whole rows, then the program shall treat it as a bug whose message shows the shader and the name.
- [D] **SURF-004**: If a `Draw` names a picture with `Made` that no earlier pass makes, then the program shall treat it as a bug whose message shows the name.
- [D] **SURF-005**: A mock screen, and `read()`, shall work out the scene for the room that a drawing would get, and shall make the checks of SURF-003 and SURF-004.
- [D] **SURF-006**: `read()` shall give a surface's label and then those of each `Part` and `Spot` in `over`, and `Press` shall press such a `Spot`.
- [D] **SURF-007**: A `Surface` with a `frame` shall take ticks, and the step `Frames`, as a `Drawing` with one does.
- [D] **SURF-008**: A `Surface` shall count as substance under LAYER-021.

## Drawn

- [D] **SURF-020**: A layer with surfaces shall compile every shader of the program before the first picture is shown.
- [D] **SURF-021**: A layer shall put the numbers of `data` where the shader's types place them, given with nothing between.
- [D] **SURF-022**: A layer shall draw passes in order, hide what is farther behind what is nearer, and smooth edges.
- [D] **SURF-023**: The screen shall not send a list again that the layer has and that has not changed.
- [D] **SURF-024**: If the layer has no graphics card it can use, or loses it, then it shall show the surface's label and a notice in its place, with the shapes of `over`.
