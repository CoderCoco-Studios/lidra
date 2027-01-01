---
title: Layout
summary: How elements share the room of a screen, with rows, columns, grids, stacks, corners, pinned edges, scrolling and sizes, and a table for readers who know CSS.
---

Layout in Lidra is a small set of words. Rows and columns put things one after another, a grid lines them up both ways, and a stack puts them on top of each other. A few traits in an element's [look](looks.md) say the rest: how much room it takes, which corner it sits in, which edge it holds to.

Two rules shape everything on this page.

- **No view reads a size or a position.** A view says where a thing belongs, and the place the app runs in works out the spot. Resizing a window asks your program nothing.
- **There are no depth numbers.** What lies on top is decided by which element it is and by the order written.

## Rows and columns

`Row` puts its children side by side and `Column` puts them one under another. Both take a `gap` between children, an `align`, and `wrap`.

```lidra
const box = [Fill(Panel), Pad(Small)]

view Front(rows: Rows) {
  Page(title: "Rows") {
    Column(gap: Medium) {
      Row(gap: Small) {
        Words("Start", look: box)
        Words("Next", look: box)
      }
      Row(gap: Small) {
        Words("Fixed", look: box)
        Words("Takes the rest", look: [Like(box), Share(1)])
        Words("Fixed", look: box)
      }
      Row(gap: Small) {
        Words("One part", look: [Like(box), Share(1)])
        Words("Two parts", look: [Like(box), Share(2)])
      }
      Row(gap: Small, align: Middle) {
        Column(look: box) {
          Words("Three")
          Words("more")
          Words("lines")
        }
        Words("Middle")
        Button(label: "Send", press: send())
      }
      Row(gap: Small, wrap: true, look: [Width(240)]) {
        for word in [
          "apple",
          "banana",
          "cherry",
          "damson",
          "elder",
          "fig",
        ] keyed word { Words(word, look: box) }
      }
      Words("Sent {rows.sent}")
    }
  }
}
```

```console
$ lidra draw rows.lid --rows 19 --columns 64
  Rows

   Start   Next

   Fixed   Takes the rest                               Fixed

   One part            Two parts

   Three
   more   Middle [ Send ]
   lines

   apple   banana   cherry
   damson   elder   fig

  Sent 0
```

Reading the five rows in order:

1. **Children take the room they need** and start at the `Start` side.
2. **`Share(1)` takes the room that is left.** The two fixed children keep their own width, and the middle one stretches.
3. **Shares are parts.** `Share(1)` and `Share(2)` split the row one to two.
4. **`align` is the other direction.** In a row it says where children stand up and down: `Start`, `Middle`, `End` or `Stretch`. In a column it says where they stand across.
5. **`wrap: true`** lets children that do not fit flow onto a next line. The row here is 240 points wide.

There is no margin in Lidra. Room between elements is the `gap` of what holds them, and room inside an element is its `Pad`. An element cannot push its neighbors away from the outside, so moving it to another row never brings a surprise along.

To push one child to the far end of a row, give the child before it `Share(1)`, as the pinned bar under [Pinned](#at-the-windows-edge-pinned) does.

### Start and end

`Start` and `End` are the only words for the two sides. They stand for left and right where writing runs left to right, and swap where it runs right to left, so a layout needs no second version for Arabic or Hebrew.

## Sizes

Sizes are in points: the system's unit that is the same on coarse and fine screens. A `Measure` is a named step or an exact number of points.

| Step | Gap and `Pad`, in points | `Letter`, times the person's own text size |
| --- | --- | --- |
| `Tiny` | 4 | 0.75 |
| `Small` | 8 | 0.875 |
| `Medium` | 16 | 1 |
| `Large` | 24 | 1.5 |
| `Huge` | 40 | 2.25 |
| `Exactly(12)` | 12 | 12 points at the usual setting |

`gap`, `Pad` and `Letter` take a `Measure`. `Width`, `Height`, `Corner`, `Edge` and `Shift` take points as a plain number.

| Trait | Meaning |
| --- | --- |
| `Width(240)` | Exactly that wide. The element does not shrink in a row |
| `Height(48)` | That tall. On an element that holds words it is a least height, so larger letters are never cut off |
| `Share(1)` | A part of the room left in its row or column |
| `Pad(Medium)` | Room inside the element, on all four sides |
| `Hidden` | Not there: not laid out, not read aloud, not found by a test |

Letters always grow with the person's text setting, which is why letter sizes are steps and heights are least heights.

In a terminal a cell counts as 8 points wide and 16 tall. `Small` is then one column, and `Medium` is two columns or one row. Room rounds to the nearest cell, and half a cell rounds to none.

## Grids

A `Grid` lines its children up in columns. Children fill it in order, a row at a time, so a loop that gives three views for each item gives a table of three columns.

```lidra
view Front(prices: Prices) {
  Page(title: "Prices") {
    Grid(columns: [Fit, Share(1), Exactly(64)], gap: Small) {
      for item in prices.items keyed item.name {
        Words(item.name, tone: Strong)
        Words(item.about, tone: Quiet)
        Words(item.price)
      }
    }
  }
}
```

```console
$ lidra draw prices.lid --rows 5 --columns 50
  Prices

  Tea    Green, loose                   4.50
  Coffee Beans, dark roast              7.20
  Cocoa  Unsweetened                    3.90
```

| Column | Width |
| --- | --- |
| `Fit` | As wide as its widest cell |
| `Exactly(64)` | 64 points |
| `Share(1)` | A part of the room that is left after the others |

A child that is `Hidden` takes no cell.

## Layouts without rows and columns

| To | Use |
| --- | --- |
| Put things on top of each other | `Stack`. The last one written is on top |
| Put something in a corner | `Placed(across: End, down: Start)` in its look, directly inside a `Stack` |
| Put something at an exact spot | `Shift(across: 40, down: 30)` in its look, inside a `Stack` |
| Line things up both ways | `Grid(columns: [Fit, Share(1)])` |
| Let things flow onto the next line | `Row(wrap: true)` |
| Float above the whole page | `Sheet`, `Menu`, `Popup`, `Hint` |
| Keep something in sight while its part of the page scrolls | `Stick(Top)` in its look |
| Hold something at the edge of the window | `Pinned(Bottom)` in its look |
| Draw anything at all | [`Drawing`](drawing.md) |

### Stacks, corners and spots

A `Stack` puts its children in the same room, the later ones over the earlier. This map puts a button for each place at its own spot, a count in the top corner and a strip along the foot:

```lidra
view Pin(spot: Site) {
  Column(look: [Shift(across: spot.across, down: spot.down)]) {
    Button(label: spot.name, press: choose(spot.name))
  }
}

view Front(town: Town) {
  Page(title: "Town") {
    Stack(look: [Width(320), Height(128), Fill(Panel)]) {
      for spot in town.spots keyed spot.name { Pin(spot) }
      Words(
        "2 places",
        look: [Placed(across: End, down: Start), Fill(Accent), Pad(Tiny)],
      )
      Words(
        town.chosen,
        look: [Placed(across: Stretch, down: End), Fill(Well), Pad(Tiny)],
      )
    }
  }
}
```

```console
$ lidra draw town.lid --rows 10 --columns 50
  Town

                                  2 places
    [ Mill ]


                      [ Harbor ]


  Nothing chosen
```

**`Placed(across:, down:)`** says where one child stands in its stack, in place of the stack's own `align`. Each direction is `Start`, `Middle`, `End` or `Stretch`, and `Stretch` fills that direction: `Placed(across: Stretch, down: End)` is a strip along the foot.

A child with a `Fill` and no size of its own covers its stack. With `Placed` it is only as large as what it holds.

**`Shift(across:, down:)`** draws an element that many points away from where it would stand. The room it would have taken stays as it was. Inside a `Stack`, where every child starts at the same corner, `Shift` is an exact spot. `Turn(degrees)` and `Scale(times)` likewise change how an element is drawn and leave its room alone.

`Placed` works only on what stands directly in a `Stack`. Anywhere else no place would act on it, so a test that shows such a screen fails:

```lidra
view Front(wrong: Wrong) {
  Column {
    Words(wrong.title, look: [Placed(across: End, down: Start)])
  }
}
test Front(Wrong()).read() == ["Milk"]
test doing [] shows ["Milk"]
```

```console
$ lidra test wrong.lid
wrong.lid:10:1: this test stopped before it finished
  test doing [] shows ["Milk"]
  ^
  a look with Placed works only on what stands directly in a Stack, and this stands somewhere else: Milk
  app Wrong: Show what the checker refuses.
```

### At the window's edge: Pinned

`Pinned(side)` holds an element at an edge of the window however far the page scrolls. `Stick(side)` keeps an element in its place in the page and holds it at the edge of its `Scroll` only while its parent is in sight, the way a section heading stays at the top of its section.

```lidra
view Front(basket: Basket) {
  Page(title: "Basket") {
    Scroll(label: Some("Items"), look: [Height(96)]) {
      Words("Today", look: [Stick(Top), Fill(Panel)])
      for item in basket.items keyed item { Words(item) }
    }
    Row(
      gap: Small,
      align: Middle,
      look: [Pinned(Bottom), Fill(Panel), Pad(Small)],
    ) {
      Words("{basket.items.count} items", look: [Share(1)])
      Button(
        label: if basket.paid { "Paid" } else { "Pay" },
        press: pay(),
        tone: Strong,
      )
    }
  }
}
```

```console
$ lidra draw basket.lid --rows 12 --columns 40
  Basket

  Today                              ┃
  Apples                             ┃
  Bread                              ┃
  Cheese                             ┃
  Dates                              │
  Eggs                               │



 8 items                        [ Pay ]
```

| Question about `Pinned` | Answer |
| --- | --- |
| Which edges? | `Top`, `Bottom`, `Start` or `End` |
| How long is it? | As long as the edge. With a `Width`, that wide and in the middle of the edge |
| Does it hide the end of the page? | No. The page leaves room as deep as what is pinned there |
| Two on one edge? | They lie on each other, the later on top. Put both in one element |
| Inside a `Sheet` or a `Popup`? | It holds to the edge of that |
| What lies over it? | `Sheet`, `Menu`, `Popup` and `Hint` |

:::why
The page leaves the room under a pinned bar by itself because the bar's height changes with the person's letter size, and no view can read a height. A layout where the author pads the page by a guessed number breaks for the people who most need large letters.
:::

### Above everything

`Sheet`, `Menu`, `Popup` and `Hint` are drawn over the page. A [`Popup`](elements.md#popup) stays beside the element in its block, and a [`Sheet`](elements.md#sheet) covers the page until it is closed. Because depth belongs to the kind of element, two files of a program can never fight over which number is higher.

## Scrolling

A `Page` scrolls when its contents are taller than the window. A `Scroll` is a part of the page that scrolls by itself, `Down` unless `along` says `Across` or `Both`. Give it a `Height`, or a `Share` of a column of fixed height, so that it has an edge to scroll in. A [`Feed`](elements.md#feed) is a scroll that follows its newest line.

A scroll owns its position. Your program does not hear of scrolling and cannot set it, and a look can follow a scroll with `Tied`, which [Motion](motion.md) covers.

## Two arrangements

A view cannot ask how wide the window is. Its look can: the variants `Narrow` and `Roomy` hold traits that apply by the room an element gets. For two arrangements, write both and hide each where the other fits:

```lidra
const ours = standard_theme().copy(roomy: 600)

view Names(title: Text, names: List<Text>) {
  Column(gap: Tiny, look: [Fill(Panel), Pad(Small), Share(1)]) {
    Words(title, tone: Strong)
    for name in names keyed name { Words(name) }
  }
}

view Front(board: Board) {
  Page(title: "Board") {
    Row(gap: Medium, look: [Narrow([Hidden])]) {
      Names(title: "To do", names: board.todo)
      Names(title: "Done", names: board.done)
    }
    Column(gap: Medium, look: [Roomy([Hidden])]) {
      Names(title: "To do", names: board.todo)
      Names(title: "Done", names: board.done)
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front, theme: ours) }
```

With 80 columns, and with 40:

```console
$ lidra draw board.lid --rows 5 --columns 80
  Board

   To do                                  Done
   Write                                  Plan
   Review
```

```console
$ lidra draw board.lid --rows 10 --columns 40
  Board

   To do
   Write
   Review

   Done
   Plan
```

`Narrow` holds when the element's frame is under 600 points wide, and `Roomy` from 840 points. Between the two, neither holds. A `Theme` can move both breaks, and this app sets them to the same width so that exactly one arrangement shows.

The frame is the nearest `Page`, `Sheet`, `Scroll`, grid cell or element with a `Width` around the element: something whose width does not depend on what is inside it. A card therefore looks right in a narrow column of a wide window.

A mock screen is 800 points wide unless told otherwise, and a test can give it another width:

```lidra
test {
  const screen = system.Screen.mock(steps: [], width: 400)
  screen.run(Front, theme: ours)
  screen.read() == ["Board", "To do", "Write", "Review", "Done", "Plan"]
}
```

:::why
The alternative is to hand a view the window's width as an input. The place would then have to ask the program for a new screen at every step of a resize. Both arrangements are worked out, which costs a little, and resizing costs nothing.
:::

## If you know CSS

In the browser Lidra's words become real HTML and CSS. In a terminal the same words become rows of characters, and on a phone the system's own layout. This table is a map for readers who think in CSS, not a promise about the CSS that is written.

| In CSS | In Lidra |
| --- | --- |
| `display: flex; flex-direction: row` | `Row` |
| `flex-direction: column` | `Column` |
| `gap: 8px` | `gap: Small`, or `gap: Exactly(8)` |
| `align-items` | `align:` on the `Row` or `Column` |
| `flex-wrap: wrap` | `wrap: true` |
| `flex: 1` | `Share(1)` in the child's look |
| `justify-content: space-between` | `Share(1)` on the child that takes the spare room |
| `display: grid; grid-template-columns: max-content 1fr 80px` | `Grid(columns: [Fit, Share(1), Exactly(80)])` |
| `padding` | `Pad` |
| `margin` | None. Use the `gap` of what holds the elements |
| `width`, `min-height` | `Width`, `Height` |
| `display: none` | `Hidden` |
| `overflow: auto` | `Scroll` |
| `@media` and `@container` width queries | `Narrow([...])` and `Roomy([...])` |
| `position: relative` with offsets | `Shift(across: 0, down: 14)`. Its old room stays empty |
| `position: absolute` | `Shift` inside a `Stack` |
| `position: absolute` in a corner | `Placed(across: End, down: Start)` inside a `Stack` |
| `position: sticky` | `Stick(Top)` |
| `position: fixed` | `Pinned(Bottom)` |
| `z-index` | The order in a `Stack`. `Sheet`, `Menu`, `Popup` and `Hint` are always on top |
| `transform: rotate() scale()` | `Turn(degrees)`, `Scale(times)` |
| `left` and `right` | `Start` and `End` |
| A `<select>` | `Choice`, or `Menu` for actions |
| Styling the open list of a drop-down | `Menu(label: "Fruit", list: list_look)` |
| A popover beside something | `Popup` |
| A modal `<dialog>` | `Sheet` |

:::why
CSS's `position` means something else by the parent an element is in, and every place an app runs in would have to act like a browser to honor it. Lidra has a few words, each for one need, that a terminal and a phone can also carry out.
:::

## See also

- Next: [Looks](looks.md)
- [Elements](elements.md)
- [Motion](motion.md)
- [Terminal views](terminal-views.md)
- [Testing a screen](testing.md)
