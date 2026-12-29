# The system's own controls: specs

Design: [native-design.md](native-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred. They carry out LAYER-041.

## Drawing

- [ ] **NATIVE-001**: The layer shall show each element with the control of the system that the design names for it, and shall use no web page.
- [x] **NATIVE-002**: A program's views shall need no change to be shown by this layer.
- [x] **NATIVE-003**: The layer shall take the messages that the page takes and send the reports that the page sends.
- [x] **NATIVE-004**: While the program is busy, the layer shall go on taking typing, scrolling and dragging and running motion.
- [x] **NATIVE-005**: The layer shall place elements by one set of rules on every system, asking the system only how much room words and controls need.
- [ ] **NATIVE-006**: What a mock screen of the same width reads, the layer shall show, in the same order.

## Looks

- [ ] **NATIVE-010**: Where an element has no look, the layer shall leave the control as the system draws it, in light and dark and with the person's letter size.
- [ ] **NATIVE-011**: Where an element has a look, the layer shall paint each trait on it that the layer has, and every variant while it holds.
- [ ] **NATIVE-012**: Where `screen.run` was given a theme, the layer shall color the system's controls by it, and otherwise the system's colors shall stand for the roles of a paint.
- [ ] **NATIVE-013**: The check of contrast shall cover each pair of ink and fill that the app sets, and count the system's own colors as readable.
- [ ] **NATIVE-014**: The layer shall run `Moves`, `Entering` and `Leaving` on the system's animations, and `Calm` when the person asked for less motion.

## For everyone

- [ ] **NATIVE-020**: The layer shall give each element's kind, label and value, and each `Part` of a `Drawing`, to the system's screen reader, and have a notice announced.

## What it lacks

- [x] **NATIVE-030**: `lidra check` shall list what this layer lacks for the program, with the lines, as LAYER-021 says.
- [x] **NATIVE-031**: If an app lists `phone` or `native window` and uses substance the layer lacks, then the checker shall reject it and name the line.

## On computers

- [x] **NATIVE-040**: The checker shall accept `native window` among the layers after `on`, and the tool shall take `--on native window`.
- [x] **NATIVE-041**: Where an app runs on `native window` on Linux, the layer shall draw it with GTK 4, with the title, size, closing and back of the window design.
- [x] **NATIVE-042**: Where it runs on Windows, the layer shall do so with WinUI 3, and also bring the window back to where it stood.
- [ ] **NATIVE-043**: Where it runs on macOS, the layer shall do so with AppKit. Until that is built, the program shall say so and end with a number that is not 0.
- [x] **NATIVE-044**: On a computer, `Tabs` shall stand above what they show.
- [x] **NATIVE-045**: While the window has the keyboard, the keys of a `Shortcut` shall press it, but not a plain letter while the person types in a field.
- [x] **NATIVE-046**: On Windows, `lidra build` of an app that lists `native window` shall make the folder `NAME_window` with the program and Microsoft's files, and `lidra run` shall put them beside the program.
- [x] **NATIVE-047**: The tool shall fetch Microsoft's files once, and shall use none whose fingerprint is not the one it knows.
- [x] **NATIVE-048**: The words of a tab without a picture shall stand in the middle of it, also beside a tab with one.
- [x] **NATIVE-049**: A button shall be at least 56 points wide, as on the page, so that buttons with one letter are alike.
- [ ] **NATIVE-050**: Where the app sets no theme, a window on Windows shall have the background of the system's own apps, in light and dark.
- [ ] **NATIVE-051**: When the person presses Enter in a field on Windows or leaves it, the program shall first have every letter typed before that.
- [ ] **NATIVE-052**: While the person chooses from the list of a `Choice` on Windows, however quickly, the app shall go on.
