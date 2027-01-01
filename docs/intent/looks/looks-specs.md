# Looks specs

Design: [looks-design.md](looks-design.md). "Reject" means report a problem and
not run the program. LOOK-001 to LOOK-039 are in phase 3, where a screen is a
mock one, apart from LOOK-034, which is in phase 4 with LOOK-040 to LOOK-059. LOOK-060 on are in phase 11.

## Looks as data

- [x] **LOOK-001**: The standard library shall declare `Trait` as a type with cases, written in Lidra, and every element shall take `look: List<Trait>` with an empty list when none is given.
- [x] **LOOK-002**: The checker shall treat a look as data: usable as a `const`, a state, a value of an action and the result of a function.
- [x] **LOOK-003**: When an element's look is worked out, the traits shall apply in the order written, a later trait replacing an earlier trait of the same case, and `Like(look)` standing for that look's traits at its place.
- [x] **LOOK-004**: While the condition of a variant (`Pressed`, `Hovered`, `Focused`, `Disabled`, `Selected`, `Dark`, `Narrow`, `Roomy`, `InTerminal`, `InWindow`) holds for an element, the traits it holds shall apply at the variant's place, and a variant inside a variant shall apply only while both hold.
- [x] **LOOK-005**: If one list written in the code holds the same case twice at one level, other than `Like` or a variant, then the checker shall reject it and suggest `Like` on a named look.
- [x] **LOOK-006**: An element shall take nothing from the look of an element above it, other than the ink LOOK-020 gives.
- [x] **LOOK-007**: The checker shall accept `Tint(light:, dark:)` only with both colors, each a whole number from 0 to 0xFFFFFF, and shall reject one written in the code outside that range.
- [x] **LOOK-008**: Where a trait takes a size, the checker shall accept a named step or `Exactly(points)`.

## Room

- [x] **LOOK-010**: The standard library shall declare `Row` and `Column` with `gap`, an alignment and `wrap`, `Grid` with `columns`, `Stack`, `Scroll`, `Sheet`, `Menu`, `Hint`, `Tile` and `Slider` as views, and `Start` and `End` as the only words for the two sides.
- [x] **LOOK-011**: While an element's look holds `Hidden`, a mock screen shall leave it and everything inside it out of what `read()` gives and what a step can find.
- [x] **LOOK-012**: A mock screen shall be 800 points wide unless `system.Screen.mock` is given `width`, and shall count `Narrow` as holding under 600 points and `Roomy` from 840, or at the breaks of the `Theme` given.
- [x] **LOOK-013**: The width that `Narrow` and `Roomy` test shall be that of the nearest `Page`, `Sheet`, `Scroll`, grid cell or element with a `Width` above the element.
- [x] **LOOK-014**: No element, trait or function of the standard library shall give a view the size or place of anything on the screen.
- [x] **LOOK-015**: The step `Slide(label:, value:)` shall run the action that `change` of the one `Slider` with that label gives for the value, and shall fail the test where the value lies outside the slider's `least` and `most`.
- [x] **LOOK-016**: `read()` shall give the label of a `Picture`, and of a `Menu`, `Drag` and `Landing` before what is inside, the label of a `Tile` in place of what is inside, with `: on` or `: off` where it is given `selected`, `label: value` for a `Slider`, the title of a `Sheet`, and the words of a `Hint` after what it explains, and the step `Back` shall send the `close` of a `Sheet` that is shown.
- [x] **LOOK-017**: A cell of a `Grid` shall be as wide as its column: the points of `Exactly`, or its part of the room that is left for `Share`, and the grid's own width for `Fit`. An element hidden at the grid's width shall take no cell.

## Words stay readable

- [x] **LOOK-020**: Where words have no `Inked` trait, the screen shall give them whichever of the theme's inks has the greater contrast with the nearest fill behind them.
- [x] **LOOK-021**: If a look written in the code sets both `Inked` and `Fill` and, in any mix of its variants in light or in dark, their contrast is under 4.5 to 1, or under 3 to 1 where its `Letter` is `Large`, `Huge` or at least 24 points, then the build shall fail and name the variant and the two colors. Where a program gives a screen its own `Theme`, a look whose colors are roles shall be left to LOOK-022.
- [x] **LOOK-022**: When a test shows a screen, the mock screen shall work out for the words of each of its elements the contrast with the fill behind them, in light and in dark, at the start and after each step, and the test shall fail under the limits of LOOK-021. In a `Stack`, a fill with no `Width` or `Height` lies behind the children after it.
- [x] **LOOK-023**: Where the fill behind words is a `Blend`, the checks shall use the end with the lesser contrast.
- [x] **LOOK-024**: Where a picture or a `Blur` lies behind words with no `Fill` between, `lidra check` shall list the words as not proved readable.
- [x] **LOOK-025**: The standard library shall give a `Paint` the function `stands_out`, true when it has a contrast of at least 4.5 to 1 with the paint given, in light and in dark.
- [x] **LOOK-026**: If a `Theme` written in the code gives an ink and a role it is used on colors too close to read, then the build shall fail with the rule's words.
- [x] **LOOK-027**: `Tile`, `Slider`, `Picture` and every other element that is pressed, typed in or pictured shall have a `label` that must be given, as VIEW-041 says of the first elements.

## Fonts and pictures

- [x] **LOOK-030**: The checker shall accept `import name from file "path"` among a file's imports and take `name` as data that stands for the file's contents.
- [x] **LOOK-031**: If the file an import names is not there, lies outside the program's folder, or is of a kind the tool does not know, then the build shall fail and name the path.
- [x] **LOOK-032**: `lidra build` shall pack each imported file into the program once.
- [x] **LOOK-033**: The checker shall accept `Packed(file)` and `At(address)` wherever an element takes a source.
- [x] **LOOK-034**: If a view names a source with `At` and `screen.run` was given no `net`, then the element shall report that it failed and nothing shall be fetched.

## Drawn

- [x] **LOOK-040**: A layer shall draw each trait an element's look holds, as LAYER-020 allows, and pick the variants by itself as the pointer, focus, width and the system's light or dark setting change.
- [x] **LOOK-041**: A layer shall lay out rows, columns, grids, stacks and scrolls with their gaps, alignments and shares, and shall draw `Sheet`, `Menu` and `Hint` above everything else on the page.
- [x] **LOOK-042**: Where the person's writing runs from right to left, a layer shall put `Start` on the right.
- [x] **LOOK-043**: A layer shall size letters by the person's setting, and shall treat a `Height` on an element that holds words as its least height.
- [x] **LOOK-044**: When an element that can be pressed has the keyboard and its look has no `Focused` variant, a layer shall draw the theme's ring round it.
- [x] **LOOK-045**: A layer shall take the light or dark value of each role and `Tint` by the system's setting, and shall use the `Theme` given to `screen.run`.
- [x] **LOOK-046**: A layer shall hold a child with `Stick` at the named edge of its `Scroll` while the child's parent is in sight.

- [x] **LOOK-047**: `Prose` shall lay out its parts as one paragraph, and `read()` shall give them as one text, followed by the words of each `Link`, which `Press` can press.

## Later

- [ ] **LOOK-060**: Each later layer shall draw the same looks, dropping only what LAYER-020 lists as finish.
