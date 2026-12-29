# Drawing specs

Design: [drawing-design.md](drawing-design.md). "Reject" means report a problem
and not run the program. DRAW-001 to DRAW-029 are in phase 3. DRAW-030 to
DRAW-039 are in phase 4. DRAW-040 on follow phase 10.

## A drawing

- [x] **DRAW-001**: The standard library shall declare `Drawing(label:, draw:, frame:)` with a `label` that must be given, `draw` a function from a `Size` to a `List<Shape>` that lists no errors, and `frame` an optional function from a `Tick` to an `Action`.
- [x] **DRAW-002**: The standard library shall declare `Shape` as a type with the cases `Box`, `Oval`, `Line`, `Path`, `Letters`, `Image`, `Painted(look:, shapes:)`, `Part(label:, shapes:)` and `Spot(label:, press:, shapes:)`, and `Size` as a record of `wide` and `tall`, all with `Decimal` numbers in points from the top left.
- [x] **DRAW-003**: When the layer reports a drawing's room, and when the room or the function given as `draw` changes, the screen shall call `draw` with the room and give the layer the shapes.
- [x] **DRAW-004**: A mock screen, and `read()` on a `View`, shall give each drawing a room of 300 by 150 points unless the test gives another.
- [x] **DRAW-005**: `read()` shall give a drawing's label and then the label of each `Part` and `Spot` in it, in order.
- [x] **DRAW-006**: `Press(label)` shall press the one `Spot` with that label as it presses a button.
- [x] **DRAW-007**: If two parts or spots of one drawing have the same label, then the program shall treat it as a bug whose message shows the label.
- [x] **DRAW-008**: If `draw` meets a bug, then the step shall be undone as VIEW-052 says.

## Frames

- [x] **DRAW-010**: The standard library shall declare `Tick` as a record of `passed`, `held`, `pressed` and `pointer`, and `Key` as a type with a case for each key.
- [x] **DRAW-011**: While a drawing with a `frame` is shown, the screen shall run the action `frame` gives for each tick the layer sends, as a step like any other.
- [x] **DRAW-012**: The step `Frames(count:, held:)` shall send the one drawing that has a `frame` that many ticks, each of one sixtieth of a second with those keys held, the first with the keys that the step before did not hold as `pressed`, and shall stop when the drawing is no longer shown.
- [x] **DRAW-013**: If a `Frames` step finds no drawing with a `frame`, or more than one, then the test shall fail and say so.

## Drawn

- [x] **DRAW-030**: A layer shall draw a drawing's shapes in order, later ones on top, with the look each `Painted` gives.
- [x] **DRAW-031**: Until new shapes arrive after a change of room, a layer shall stretch the shapes it has.
- [x] **DRAW-032**: A layer shall place `Letters` by the anchor they name, in the font their look gives.
- [x] **DRAW-033**: A layer shall give each `Part` and `Spot` to assistive technology with its label, and let a `Spot` be reached and pressed from the keyboard.
- [x] **DRAW-034**: When a `Part` or `Spot` with `Moves` in its look has the same label as one in the drawing before, a layer shall carry it to its new shape.
- [x] **DRAW-035**: While a drawing with a `frame` is shown, a layer shall send a tick before each picture it draws, and shall send none while an earlier tick is not yet handled.
- [x] **DRAW-036**: A tick shall carry the time since the tick before, the keys held, the keys pressed since the tick before, and where the pointer is.

## A surface

Left to a project of its own, built with Lidra.

- [D] **DRAW-040**: The standard library shall declare `Surface(label:, scene:, frame:)`, whose scene holds buffers, textures, pipelines and passes as data in the shape of WebGPU.
- [D] **DRAW-041**: The checker shall accept a shader as a WGSL file packed by `import ... from file`, and the build shall fail when a layer the program declares cannot compile it.
- [D] **DRAW-042**: A layer with a surface shall compile every shader before the first picture is shown.
- [D] **DRAW-043**: A `Surface` shall count as substance under LAYER-021.
