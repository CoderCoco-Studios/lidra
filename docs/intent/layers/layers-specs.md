# Layers specs

Design: [layers-design.md](layers-design.md). "Reject" means report a problem and
not run the program. LAYER-020, LAYER-021 and LAYER-025 are in phase 3.
LAYER-001 to LAYER-019 are in phase 4, with the first layer. LAYER-022 to
LAYER-024 are in phase 11, with the second. LAYER-040 is in phase 7.

## The link

- [x] **LAYER-001**: The screen shall give a layer only data: changes to elements, each as an add, a move, a removal or a new value, with looks, shapes, sources, scenes and packed files.
- [x] **LAYER-002**: The screen shall take from a layer only data: pressed, changed, done, back, closed, the room of a drawing, dropped, a frame's tick, a player's event, the stretch of a list in sight, and files given.
- [x] **LAYER-003**: The screen shall turn each report into an action, or a call of a drawing's function, handled as one step.

## The page

- [x] **LAYER-010**: Where a program whose `main` asks for a `system.Screen` runs on `page`, `lidra run` shall show it as a page in a browser on the same machine, fed by the native program.
- [x] **LAYER-011**: While the program is busy, a layer shall go on taking typing, scrolling and dragging, running motion and playing film, and shall need no answer from the program to do so.
- [x] **LAYER-012**: A layer shall give each element's kind, label and value to the system's assistive technology, and shall have a notice announced.
- [x] **LAYER-013**: No element, trait, shape or value of the standard library shall name something only one layer has.
- [x] **LAYER-014**: When a file is dropped or pasted on a `Landing`, or picked after a press of a `Picker`, or handed over by the step `Give(label:, files:)`, the screen shall run the action given for a list of `Given`, each with a name, a kind and `Bytes`.
- [x] **LAYER-015**: When a `Button` with `copies` is pressed, a layer shall put that text on the clipboard before the button's action runs.
- [x] **LAYER-016**: No element or function of the standard library shall give a program what is on the clipboard.
- [x] **LAYER-017**: While a `Shortcut` is shown, pressing its keys, or the step `Press` with its label, shall run its action, `CommandKey` standing for Control where the system has no Command key, and two shown at once with the same keys shall be a bug that names both labels.
- [x] **LAYER-018**: When the program is opened by an address, or by the step `Open(address)`, and `opened` was given to `screen.run`, the screen shall run the action it gives for that address.
- [x] **LAYER-019**: While a `Page` has an `address`, the page shall show it in its own address, and when the person asks the system to go back a layer shall run the action of VIEW-044.

## What a layer may lack

- [x] **LAYER-020**: The tool shall hold, for each element and trait of the standard library, whether it needs nothing, is finish, or is substance, and each layer shall list the finish and substance it has.
- [x] **LAYER-021**: `lidra check` of a program whose `main` asks for a `system.Screen` shall print, for each layer, whether it can show the program, naming each substance it lacks with the line that uses it, and the finish it would drop.
- [x] **LAYER-022**: If a program declares a layer it must run on and uses substance that layer lacks, then the checker shall reject it and name the line.
- [ ] **LAYER-023**: Where a layer lacks finish a look holds, it shall draw the element without that trait and change nothing else.
- [ ] **LAYER-024**: Where a layer lacks substance, it shall show the element's label and a notice in its place.
- [x] **LAYER-025**: No function of the standard library shall tell a program which layer draws it or what that layer has.

## Later layers

- [x] **LAYER-040**: Where a program is built as WebAssembly, the page shall run it and draw its screen with no native program.
- [ ] **LAYER-041**: The tool shall offer a layer that draws with a system's own controls and no web page, and a program's views shall need no change to use it.
- [ ] **LAYER-042**: On a phone, a layer shall send the action of a page's `back` for the system's back key or swipe.
- [D] **LAYER-043**: Views that JavaScript draws are specified by BRING-001 to BRING-031.
- [ ] **LAYER-044**: The tool shall offer a layer that draws Lidra's elements through a graphics library with no web page.
- [ ] **LAYER-045**: `Scroll(count:, seen:)` shall report the stretch of rows in sight, and a layer shall leave room for the rows the view does not build.
