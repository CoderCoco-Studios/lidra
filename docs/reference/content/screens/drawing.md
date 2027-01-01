---
title: Drawing, charts and games
summary: The Drawing element, every shape, parts and spots that can be read and pressed, charts as tested functions, and games that run frame by frame.
---

A `Drawing` shows shapes that a function works out: a chart, a diagram, a map of seats, a game. The drawing is data. A plain function takes the room it has, in points, and gives back a `List<Shape>`. Because it is data, a test can compare it with `==`, any place can draw it, and a screen reader can say what its parts are.

Use a `Drawing` when rows, columns and stacks of [elements](elements.md) cannot say what you mean. Use `frame` on it when the picture changes at every frame, as in a game.

:::why
The usual alternative is a canvas with calls such as "move", "line" and "fill". A function that makes such calls needs access to the canvas, cannot be compared in a test, and says nothing to someone who cannot see it. A list of shapes has none of those problems.
:::

## A chart

```lidra
view Drawing(label: Text, draw: fn(Size) -> List<Shape>, frame: Option<fn(Tick) -> Action> = None, look: List<Trait> = [])
```

| Input | Meaning |
| --- | --- |
| `label` | What the drawing shows. Required: a screen reader says it, and `read()` gives it |
| `draw` | A function from the drawing's `Size` to its shapes. It lists no errors |
| `frame` | A function from a `Tick` to an action, called for every frame. See [Frame by frame](#frame-by-frame) |
| `look` | The look of the drawing as a whole. A drawing has no height of its own, so give it a `Height` |

The file `rain.lid` draws four months of rain as bars. One function makes a bar, and another the whole chart:

```lidra
fn height(rain: Int, room: Size) -> Decimal
  keeps fits_room
{
  (room.tall - 20) * rain / 80
}
test fits_room: height(rain: 80, room: sheet) == 80
test height(rain: 20, room: sheet) == 20

fn bar(month: Month, at: Int, chosen: Option<Text>, room: Size) -> Shape
  keeps each_named
{
  const slot = room.wide / 4
  const tall = height(rain: month.rain, room)
  const box = Box(
    left: slot * at + 2,
    top: room.tall - 20 - tall,
    wide: slot - 4,
    tall,
  )
  const look = if chosen == Some(month.name) { picked_look } else { bar_look }
  const name = Letters(
    words: month.name,
    place: Point(across: slot * at + slot / 2, down: room.tall - 4),
    anchor: Middle,
  )
  Spot(
    label: "{month.name}: {month.rain} mm",
    press: pick(month.name),
    shapes: [
      Painted(look, shapes: [box]),
      Painted(look: [Letter(Small), Inked(Soft)], shapes: [name]),
    ],
  )
}

fn chart(chosen: Option<Text>, room: Size) -> List<Shape> {
  const floor = room.tall - 20
  var shapes: List<Shape> = [Painted(
    look: [Edge(paint: Soft, wide: 1)],
    shapes: [Line(
      from: Point(across: 0, down: floor),
      end: Point(across: room.wide, down: floor),
    )],
  )]
  for at, month in months { shapes = shapes.add(bar(month, at, chosen, room)) }
  shapes
}
```

The view hands the function to a `Drawing`:

```lidra
view Front(rain: Rain) {
  Page(title: "Rain") {
    Column(gap: Medium) {
      Drawing(
        label: "Rain by month",
        draw: fn(room) { chart(chosen: rain.picked, room) },
        look: [Height(160)],
      )
      match rain.picked {
        None => Words("Pick a bar.")
        Some(name) => Words("{name} is picked.")
      }
    }
  }
}
```

```console
$ lidra draw rain.lid --rows 15 --columns 60
  Rain

               ▌
               ▌
               ▌                                         ▌
               ▌                                         ▌
               ▌                                         ▌
               ▌             ▌                           ▌
               ▌             ▌▄▄▄▄▄▄▄▄▄▄▄▄▄▖             ▌
               ▌             ▌             ▌             ▌
  ▄▄▄▄▄▄▄▄▄▄▄▄▄▙▄▄▄▄▄▄▄▄▄▄▄▄▄▙▄▄▄▄▄▄▄▄▄▄▄▄▄▙▄▄▄▄▄▄▄▄▄▄▄▄▄▙
      March         April          May           June

  Pick a bar.
```

`lidra draw` prints what a terminal shows: the same shapes in block characters, without the colors. A browser draws them on a canvas at full resolution.

### How draw is called

- The screen calls `draw` when the place reports the drawing's room, and again when the room or the values the view was given change. Until new shapes arrive after a change of room, the place stretches the shapes it has.
- All numbers are `Decimal`, in points, measured from the top left corner: `across` and `left` grow to the right, `down` and `top` grow downward. Decimals are exact, so two drawings can be compared with `==`.
- `draw` is an ordinary function, so it is tested with no screen:

```lidra
test chart(chosen: None, room: sheet).count == 5
test chart(chosen: None, room: sheet) == chart(
  chosen: None,
  room: Size(wide: 200, tall: 100),
)
```

- A mock screen, and `read()` on a view, give every drawing a room of 300 by 150 points. `system.Screen.mock(room: Size(wide: 600, tall: 200))` and `Front(state).read(room: ...)` give another.
- A drawing is asked for the room it has, and is not scaled from a fixed box. A chart with more room can draw more bars, and its words stay the size of words.

## Shapes

```lidra
type Shape =
  Box(left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Oval(left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Line(from: Point, end: Point)
  | Path(from: Point, legs: List<Leg>, closed: Bool)
  | Letters(words: Text, place: Point, anchor: Align)
  | Image(from: Source, left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Painted(look: List<Trait>, shapes: List<Shape>)
  | Part(label: Text, shapes: List<Shape>)
  | Spot(label: Text, press: Action, shapes: List<Shape>)

type Point {
  across: Decimal
  down: Decimal
}
type Size {
  wide: Decimal
  tall: Decimal
}
type Leg = Straight(end: Point) | Curve(by: Point, then: Point, end: Point)
```

| Shape | Is |
| --- | --- |
| `Box` | A rectangle, by its top left corner and its size. `Corner` in its look rounds it |
| `Oval` | The oval that fits in that rectangle. A circle when `wide` equals `tall` |
| `Line` | A straight line between two points |
| `Path` | An outline that starts at `from` and follows its legs. `Straight(end:)` goes straight to a point. `Curve(by:, then:, end:)` bends toward `by`, then toward `then`, and arrives at `end` (a cubic Bézier curve). `closed: true` joins the end to the start |
| `Letters` | Words at a point. `anchor` says which side of the words the point is: `Start`, `Middle` or `End`. `down` is the line the letters stand on |
| `Image` | A picture, packed or fetched, in a rectangle. `from` is a `Source`, as for a [`Picture`](elements.md#picture) |
| `Painted` | The shapes inside, with a look |
| `Part` | The shapes inside, with a name that is read |
| `Spot` | A part that can be pressed |

Shapes are drawn in order, later ones on top. `Painted`, `Part` and `Spot` hold other shapes and may be nested.

A function cannot measure words, because only the place that draws knows the font. That is why `Letters` gives an anchor and not a box: the place puts the words by it.

This function, from `shapes.lid`, uses every shape:

```lidra
fn every(room: Size) -> List<Shape> {
  const wave = Path(
    from: Point(across: 10, down: 90),
    legs: [
      Curve(
        by: Point(across: 40, down: 60),
        then: Point(across: 70, down: 120),
        end: Point(across: 100, down: 90),
      ),
      Straight(end: Point(across: 130, down: 90)),
    ],
    closed: false,
  )
  [
    Box(left: 10, top: 10, wide: 40, tall: 30),
    Painted(
      look: [Fill(Accent)],
      shapes: [Oval(left: 60, top: 10, wide: 40, tall: 30)],
    ),
    Painted(
      look: [Edge(paint: Alert, wide: 3)],
      shapes: [
        Line(
          from: Point(across: 110, down: 10),
          end: Point(across: 150, down: 40),
        ),
        wave,
      ],
    ),
    Painted(
      look: [Letter(Large), Weight(Bold)],
      shapes: [Letters(
        words: "Total",
        place: Point(across: room.wide, down: 30),
        anchor: End,
      )],
    ),
    Image(from: Packed(leaf), left: 160, top: 60, wide: 60, tall: 24),
    Part(
      label: "Legend",
      shapes: [Box(left: 10, top: 110, wide: 12, tall: 12)],
    ),
    Spot(
      label: "Dot",
      press: press(),
      shapes: [Oval(left: 40, top: 106, wide: 20, tall: 20)],
    ),
  ]
}
```

### Painting shapes

`Painted(look:, shapes:)` gives a [look](looks.md) to the shapes inside it. These traits mean something on a shape:

| Trait | On a shape |
| --- | --- |
| `Fill(paint)` | Fills it. A `Blend` runs across the shape's own box |
| `Edge(paint:, wide:)` | Draws its outline |
| `Corner(points)` | Rounds a `Box` |
| `Fade(shown)` | Makes it see-through |
| `Shade(shading)` | A shadow under it |
| `Inked`, `Letter`, `Weight`, `Face` | The color, size, weight and font of `Letters` |
| `Shift`, `Turn`, `Scale` | Moves, turns or scales the shapes inside, around their common middle |
| `Moves(how)` | Lets a `Part` or `Spot` travel to its new shape. See below |
| `Dark`, `Narrow` and the other variants | Hold as they do on the `Drawing` itself |

A `Painted` inside another starts from the look around it, and a later trait replaces the same trait from outside.

A shape with no look is drawn in the ink of the drawing: a `Box`, an `Oval` and a closed `Path` are filled, and a `Line` and an open `Path` are drawn one point wide. `Edge` without `Fill` draws only the outline.

### Parts and spots

A drawing must say something to someone who cannot see it. `Part(label:, shapes:)` names a piece of it, and `Spot(label:, press:, shapes:)` names a piece that can be pressed.

- **Read.** `read()` gives the drawing's label and then the label of each part and spot, in order. The chart reads as:

```lidra
test each_named: Front(Rain()).read() == [
  "Rain",
  "Rain by month",
  "March: 80 mm",
  "April: 35 mm",
  "May: 20 mm",
  "June: 60 mm",
  "Pick a bar.",
]
```

- **Pressed.** A pointer presses a spot on any of its shapes, the keyboard reaches each spot in turn, and in a test `Press(label)` presses it as it presses a button:

```lidra
test doing [Press("April: 35 mm")] shows ["April is picked."]
```

- **Overlap.** Where two spots overlap, the later one is pressed.
- **The same one next time.** A part or spot is the same one in the next drawing by its label. With `Moves` in the look of a shape inside it, that shape travels to its new numbers: a bar grows to its new height when the data changes. `bar_look` in the chart has `Moves(Spring(bounce: 0))` for this. [Motion](motion.md) explains `Moves`.
- **Labels differ.** Two parts or spots of one drawing with the same label are a bug:

```lidra
fn both(room: Size) -> List<Shape> {
  [
    Part(
      label: "Bar",
      shapes: [Box(left: 0, top: 0, wide: room.wide / 2, tall: 10)],
    ),
    Part(
      label: "Bar",
      shapes: [Box(left: 0, top: 20, wide: room.wide, tall: 10)],
    ),
  ]
}
```

```console
$ lidra check twice.lid
twice.lid:28:1: this test stopped before it finished
  test doing [Press("More 0")] shows ["More 1"]
  ^
  core.lid:2378:33: two parts of the drawing Bars are called Bar
  app Twice: Show a drawing with two parts.
```

## Frame by frame

A drawing with `frame` is sent a `Tick` before each picture. `frame` turns the tick into an action, and that action runs as a step like any other. This is how a game is written.

```lidra
type Tick {
  passed: Duration
  held: Set<Key>
  pressed: List<Key>
  pointer: Option<Point>
}
```

| Field | Holds |
| --- | --- |
| `passed` | The time since the tick before |
| `held` | The keys that are down now |
| `pressed` | The keys that went down since the tick before, in order |
| `pointer` | Where the pointer is over the drawing, in the drawing's points, or `None` when it is elsewhere |

The file `slide.lid` moves a block along a track while an arrow key is held, and counts each time it reaches the right end:

```lidra
fn moved(from: Decimal, tick: Tick) -> Decimal
  keeps on_track
{
  const push = if tick.held.contains(ArrowRight) {
    1
  } else if tick.held.contains(ArrowLeft) {
    -1
  } else {
    0
  }
  (from + push * speed * tick.passed.in_seconds()).within(low: 0, high: track)
}
test on_track: moved(
  from: 90,
  tick: Tick(passed: 1.seconds, held: right_held, pressed: [], pointer: None),
) == 100
test on_track: moved(
  from: 10,
  tick: Tick(passed: 1.seconds, held: left_held, pressed: [], pointer: None),
) == 0

fn scene(at: Decimal, room: Size) -> List<Shape> {
  const wide = room.wide / 10
  [
    Painted(
      look: [Fill(Well)],
      shapes: [Box(left: 0, top: room.tall / 2 - 2, wide: room.wide, tall: 4)],
    ),
    Part(
      label: "Block",
      shapes: [Painted(
        look: [Fill(Accent), Corner(4)],
        shapes: [Box(
          left: (room.wide - wide) * at / track,
          top: 0,
          wide,
          tall: room.tall,
        )],
      )],
    ),
  ]
}

view Track(done: fn() -> Action)
  keeps block_in_view, trips_kept
{
  state at: Decimal = 0
  action advance(tick: Tick) -> Option<Action> {
    const next = moved(from: at, tick)
    const ended = next == track and at < track
    at = if ended { 0 } else { next }
    if ended { Some(done()) } else { None }
  }
  Drawing(
    label: "Track",
    draw: fn(room) { scene(at, room) },
    frame: Some(advance),
    look: [Height(40)],
  )
  Readout(label: "At", words: "{at.round(0)}")
}
```

```console
$ lidra draw slide.lid --rows 7 --columns 50
  Slide

      ▌
      ▌
  At: 0
  Trips: 0
```

The parts of this program follow from how frames work:

- **The rules are a function.** `moved` takes where the block is and a tick, and gives where it is next. It is tested as plain data, with ticks the test makes itself.
- **What changes at every frame lives in the view.** `at` is the [view's own state](view-state.md). Sixty changes a second in the app's state would call `save` sixty times a second. The app hears only what matters afterward: `advance` gives back `done()` when a trip ends, and that action changes `trips`.
- **Input comes with the tick.** The keys held and pressed arrive in the tick, so a key and a frame cannot arrive in a different order on another run.
- **Time comes with the tick.** An action has no clock. Multiply speeds by `tick.passed`, so the game runs at the same pace on a slow screen.
- **Chance is state.** An action cannot roll dice. Keep a seed in the state and move it on with a function, and the same ticks always give the same game.
- **Never a queue.** The place sends the next tick only when the last was handled, with a longer `passed`. Meanwhile it shows the last picture. Time in which nobody can see a page does not pass.

Each frame costs one action, one view worked out and one list of shapes sent. That suits hundreds of shapes, not tens of thousands.

### The keys

`Key` has a case for each key a tick or a [`Shortcut`](input.md#keys) can name:

```lidra
type Key =
  ArrowLeft | ArrowRight | ArrowUp | ArrowDown
  | Space | EnterKey | Escape | Tab | Backspace | Delete
  | Home | EndKey | PageUp | PageDown
  | ShiftKey | ControlKey | AltKey | CommandKey
  | Character(letter: Text)
  | Numbered(number: Int)
```

### Testing frames

The step `Frames(count:, held:)` sends the one drawing that has a `frame` that many ticks, each of one sixtieth of a second, with those keys held:

```lidra
test doing [Frames(count: 60, held: right_held)] shows ["At: 60", "Trips: 0"]
test trips_kept: doing [Frames(count: 100, held: right_held)] shows [
  "At: 0",
  "Trips: 1",
]
test doing [
  Frames(count: 30, held: right_held),
  Frames(count: 60, held: left_held),
] shows ["At: 0", "Trips: 0"]
```

- The first tick of a step carries as `pressed` the keys that the `Frames` step before it did not hold.
- `pointer` is `None`.
- The step stops early when the drawing is no longer shown.
- With no drawing that takes frames on the screen, or with more than one, the test fails:

```console
$ lidra check plain.lid
plain.lid:19:1: this test stopped before it finished
  test doing [Frames(count: 1, held: Set([]))] shows ["More 0"]
  ^
  nothing here takes frames. The screen has: More 0
  app Plain: Show a drawing that takes no frames.
```

## Where drawings are drawn

`lidra check` reports a `Drawing` as shown by every place. A page and a window draw it on a canvas. A terminal draws it in block characters, two dots across and two down for each character, so a chart is legible and fine detail is not. Looks that a terminal drops elsewhere, such as `Shade` and `Letter`, are dropped in a drawing too.

:::planned
Lidra 0.2.0 has no three-dimensional drawing. A scene drawn by the graphics card is designed as a project of its own, built with Lidra, and not as part of the standard library. Today a package can draw with the graphics card in a [view drawn by JavaScript](javascript-views.md).
:::

## Common mistakes

| Mistake | What happens |
| --- | --- |
| A `Drawing` with no `Height` in a column | It has no height of its own. Add `look: [Height(160)]` |
| Dividing by a count that could be zero in `draw` | The checker refuses: `draw` lists no errors, and "can fail with DivideByZero". Return `[]` for an empty list first, or divide by a known number |
| The same label on two parts | A bug: "two parts of the drawing Bars are called Bar" |
| Keeping a game's position in the app's state | `save` runs at every frame. Keep it in the view |
| `Frames` in a test with no `frame` on the screen | "nothing here takes frames" |

## See also

- [Elements](elements.md#drawing), for `Drawing` among the other elements
- [Looks](looks.md), for the traits a `Painted` takes
- [Motion](motion.md), for `Moves`
- [A view's own state](view-state.md), where a game keeps its round
- [Testing a screen](testing.md), for `Frames` and `Press`
- Next: [Video and sound](media.md)
