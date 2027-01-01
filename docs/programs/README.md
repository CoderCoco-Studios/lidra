# Sample programs

Each program tries a part of the language on real work. Those in
[examples](../../examples) run as they are, and `tests/examples.rs` and
`tests/page.rs` test them. The others wait here:

- `film` and `plans` pack files that are not in this folder (captions, a font and a
  picture). They run once those are beside them.
- `helper` needs a server that answers questions, which its tests stand in for.
- `tea` runs as it is, but its two `.tests.lid` files show the [testing design](../intent/testing/testing-design.md),
  which is not built.
- `shop` uses a JavaScript library, which is phase 6 of the
  [plan](../high-level-design.md).

| Program | Tries |
|---|---|
| [word_count.lid](../../examples/word_count.lid) | A command-line tool over files: command-line words, maps, loops, many files at once, errors from `main` |
| [todo.lid](../../examples/todo.lid) | An app that saves: `start` and `save`, one action without the loop, cases, list positions, mock access |
| [shop/](shop/) | Several files: imports and exports, modules in a larger one, a record with a rule, a record of functions, a JavaScript library |
| [tea/](tea/) | A payment that is taken once, whatever the bank does: a long test in steps, a mock service that remembers, every kind of trouble |
| [links.lid](../../examples/links.lid) | Work at once: a queue with many tasks putting and one taking, a time limit, a block of two tasks |
| [sums.lid](../../examples/sums.lid) | A type that contains itself: reading a sum into a tree and working it out, list patterns, `is`, functions that call each other |
| [numbered.lid](../../examples/numbered.lid) | `with`, a file read line by line, a loop that can fail part way |
| [calculator_screen.lid](../../examples/calculator_screen.lid) | A screen: views, blocks of children, `keyed`, buttons that hold actions, the notice for a failed action, `doing` tests |
| [todo_screen.lid](../../examples/todo_screen.lid) | A view's own memory: a draft that belongs to its box, one press that clears the draft and adds the task, a field that sends only its finished text, typing that saves nothing, `start` and `save` on a screen |
| [headlines.lid](../../examples/headlines.lid) | Slow work: `jobs` and `work`, with loading, failed and loaded as states, two pages and going back, a mock screen with a mock network |
| [journal.lid](../../examples/journal.lid) | An app in the terminal and on a page: a `Feed`, a field that grows and offers words, a button left out of a terminal |
| [plans.lid](plans.lid) | A look of the program's own: traits, `Like`, pressed, hovered, focused, selected and narrow variants, a color pair with its contrast proved, a packed font and picture, a line hidden on a narrow screen |
| [rainfall.lid](../../examples/rainfall.lid) | A drawing worked out from data: a function from the room to shapes, bars that can be pressed and are read aloud, tests with nothing drawn |
| [pinboard.lid](../../examples/pinboard.lid) | Motion: rows that slide in and out, a spring, less motion, a card dragged and dropped, an element that is gone for the program while it still slides |
| [film.lid](film.lid) | A video player with captions and its own controls: the player owns the clock, the view copies it, the app hears only where the film stopped, `keyed` on a view, a network handed to the screen |
| [catch.lid](../../examples/catch.lid) | A game loop: a frame as an action of a view, keys and time carried by the tick, the round as a plain function with tests, the app told only when a round ends |
| [helper/](helper/helper.lid) | A chat in the terminal or a window: rows that grow, an answer that arrives bit by bit through `tell`, a stop key, a button hidden in a terminal |
