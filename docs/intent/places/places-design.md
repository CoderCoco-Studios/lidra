---
prefix: PLACE
---
# Places

Status: approved by the owner.

## Context and Design Philosophy

[Looks](../looks/looks-design.md) lay things out in rows, columns, grids and stacks.
This design adds the places that those cannot say: a corner of a stack, an edge
of the window, and right beside something else. It keeps two rules of the looks
design. No view reads a size or a position, and there are no depth numbers. The
view says where a thing belongs, and the [layer](../layers/layers-design.md) works out the spot.

## In a corner: `Placed`

```
Stack {
  Picture(label: "Mia", from: Packed(mia))
  Words("3", look: [Placed(across: End, down: Start), Fill(Alert), Pad(Tiny)])
}
```

`Placed(across:, down:)` is a trait. Each side is an `Align`, and stands for this one
child in place of the stack's `align`. `Stretch` fills that direction, so
`Placed(across: Stretch, down: End)` is a strip along the foot. `Shift` moves it from there.

- Only what stands directly in a `Stack` has a place. A test that shows a `Placed`
  anywhere else fails and says so, since a layer would do nothing with it.
- A child with a `Fill` and no size of its own covers its stack. With `Placed` it is only as large as what it holds.

## At the window's edge: `Pinned`

```
Row(look: [Pinned(Bottom), Fill(Panel), Pad(Small)]) {
  Button(label: "Pay", press: pay(), tone: Strong)
}
```

`Pinned(side)` holds an element at that edge of the window however far the page scrolls.

| Question | Answer |
|---|---|
| How long is it? | As long as the edge. With a `Width`, that wide and in the middle of the edge |
| Does it hide the page's end? | No. The page leaves room as deep as what is pinned there |
| Two on one edge? | They lie on each other, the later on top. Put both in one element |
| In a `Sheet` or a `Popup`? | It holds to the edge of that, as `Stick` does |
| What lies over it? | `Sheet`, `Menu`, `Popup` and `Hint` |

`Stick` is the other one: it keeps its place in the page, and holds to the edge
only while its parent is in sight.

## Beside something: `Popup`

```
Popup(shows: Calendar(day), open: picking, side: Bottom, align: Start, close: hide()) {
  Button(label: "Pick a day", press: show())
}
```

What is in the block is always there. While `open` is true, `shows` lies beside it
and over the page. Whether it is open is the program's own state, as with a `Sheet`,
so a test can see it and an action can close it.

| Input | Means |
|---|---|
| `shows` | Any view |
| `open` | Whether it is shown now. While it is not, nothing of it exists: no words to read and nothing to press |
| `close` | The action for a press outside it and for Escape |
| `side` | `Bottom` unless given. If there is no room there and more on the opposite side, it goes there |
| `align` | `Start` unless given: which ends line up. `Stretch` makes it at least as wide as what it is beside |
| `look` | Its box. Without a `Fill` it has the theme's panel |

- **It follows.** When the page scrolls or changes, it stays beside its block, and is out of sight while the block is.
- **A press on the block is not a press outside.** The button there does what it says, so one that opens and closes works.
- **One press closes one.** With a popup in a popup, a press outside the inner one and inside the outer one closes the inner.
- **The keyboard stays where it is.** The next Tab goes into the popup. When it closes with the keyboard inside, the keyboard goes back to the block.

`Menu` stays the short way to a list of choices: it opens by itself and closes after
one. `Hint` stays the way to explain.

## A menu's open list

`Menu(label:, look:, list:)` takes a second look. `look` is for the button, as before, and
`list` for the box that opens. Without a `Fill` the box has the theme's panel, and words in it are checked against it.

## In a terminal

`Placed`, `Pinned`, `Popup` and `list` all work there. What is pinned takes rows or
columns from the window, and the page scrolls in the rest. A popup is a box over the
rest, closed by Escape or a press outside. Where a program is read in plain lines, an
open popup comes after its block and begins with a line `Close`.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| The words | Few, each for one need | CSS's `position` with offsets | CSS's word means something else by the parent it is in, and every layer would have to act like a browser |
| A corner | The child says it | A stack inside a stack for each corner | Two more elements for each badge |
| Room under a pinned bar | Kept by the layer | The author pads the page | The bar's height changes with the person's letters, and no view can read it |
| Who opens a popup | The program | The layer, as with `Menu` | A date picker closes when a day is chosen, which only the program knows |
| Its content | An input, with the block for what it is beside | Two blocks | A call has one block everywhere in Lidra |
| The keyboard at opening | Stays | Moves in | Suggestions under a field must not take the keyboard away |

## Open Questions & Future Decisions

### Deferred
1. An arrow that points from a popup to its block.
2. A popup beside a shape in a `Drawing`.
