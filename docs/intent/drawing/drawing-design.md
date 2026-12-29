---
prefix: DRAW
---
# Drawing

Status: approved by the owner.

## Context and Design Philosophy

A drawing is data: a list of shapes that a plain function works out from the room
it is given. Being data, it can be tested without a screen, sent to any
[layer](../layers/layers-design.md), and read by assistive technology through the
labels its parts carry. Flutter paints its own pixels, and on the web leaves
accessibility off until asked [R1].

The same element carries a program that redraws at every frame, such as a game.
A frame is an action like any other, so the action model holds. Scenes too big
for shapes, and three dimensions, are left to a package.

## A drawing

```
fn bars(months: List<Month>, room: Size) -> List<Shape> { ... }

view Chart(months: List<Month>) {
  Drawing(label: "Rain by month", draw: fn(room) { bars(months, room) })
}
```

- **`draw` is a function from a `Size` to shapes.** The screen calls it when the
  layer reports the drawing's room, and again when the room or the view's values
  change. Until the answer arrives the layer stretches what it has.
- **It is an ordinary function**, so `test bars(wet, room).count == 3` needs no
  screen.
- **Numbers are `Decimal`, in points**, from the top left corner. They are exact,
  so a test can compare two drawings with `==`.

| Shape | Is |
|---|---|
| `Box`, `Oval`, `Line`, `Path` | Outlines, by their corners, ends or legs |
| `Letters` | Words at a place, with the side they are anchored by |
| `Image` | A packed or fetched picture in a box |
| `Painted(look:, shapes:)` | Shapes with a [look](../looks/looks-design.md): `Fill`, `Edge`, `Fade`, `Shift`, `Turn`, `Scale`, `Moves` |
| `Part(label:, shapes:)` | Shapes with a name. Assistive technology reads it, and `read()` lists it |
| `Spot(label:, press:, shapes:)` | A part that can be pressed, by pointer or keyboard |

A function cannot measure words, because only a layer knows the font. So
`Letters` says where its anchor is, and the layer places the words by it.

A `Part` or `Spot` is the same one next time by its label. With `Moves` in its
look, a bar grows to its new height when the numbers change.

## Frame by frame

```
view Court(best: Int, done: fn(Int) -> Action) {
  state round: Round = fresh
  action advance(tick: Tick) -> Option<Action> {
    const after_tick = stepped(round, tick)
    const ended = after_tick.over and not round.over
    round = after_tick
    if ended { Some(done(after_tick.caught)) } else { None }
  }
  Drawing(
    label: "Court",
    draw: fn(room) { scene(round, room) },
    frame: Some(advance),
  )
}
```

While a drawing with `frame` is shown, the layer sends it a `Tick` before each
picture: the time that `passed`, the keys `held`, the keys `pressed` since the
last tick, and where the pointer is.

- **A frame is an action.** It is named, it can be recorded and replayed, and a
  test can send one. Nothing else in the language is new.
- **The round lives in the view.** Sixty changes a second are a
  [view's memory](../screens/screens-design.md), so nothing is saved for them.
  The app hears only what matters tomorrow: here, the score when a round ends.
- **Input comes with the tick.** A key and a frame cannot arrive in a different
  order on another run.
- **Time comes with the tick.** An action has no clock. Chance is a seed in the
  state, moved on by a function.
- **Never a queue.** The layer sends the next tick only when the last was handled,
  with a longer `passed`. Meanwhile it shows the last picture, and declared
  [motion](../motion/motion-design.md) carries on.
- **The rules are a function.** `stepped(round, tick)` is tested as plain data.
  The step `Frames(count:, held:)` sends ticks of a sixtieth of a second in a
  `doing` test.

Each frame costs one action, one view worked out and one list of shapes sent.
That suits hundreds of shapes. It does not suit tens of thousands.

## Three dimensions

Lidra has none. A package can draw with the graphics card in a
[view that it brings](../brought/brought-design.md). What was worked out for scenes as data is kept in
[surface](../surface/surface-design.md), for a project of its own.

## Phases

Phase 3 builds `Drawing`, the shapes, parts, frames and the `Frames` step, with
nothing drawn. Phase 4 draws them in the first layer.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| A drawing | Data from a plain function | Calls on a canvas: move, line, fill | Such a function would need access, could not be compared in a test, and says nothing to a screen reader |
| Its size | Asked for the room it has | A fixed box, scaled to fit | Letters and line widths scale with the box. A chart with more room wants more bars, not bigger words |
| Numbers | `Decimal` | `Float` | Exact, so drawings compare with `==`. |
| Frames | An action of a view | A loop in `main` with its own values | A second way to remember, outside replay and tests |
| | | An action of the app | `save` at every frame |
| Input in a game | Carried by the tick | Its own actions | Their order against frames would differ between runs |
| Three dimensions | Left to a package | `Surface`, an element drawn by the graphics card | It is the start of a game engine, which most programs never need |

## Open Questions & Future Decisions

### Deferred
1. Steps of a fixed length, worked out by the screen from uneven ticks.
2. Which of two overlapping spots is pressed. The later one, today.
3. A drawing too large to send whole at each frame: sending only what changed.

## References

- R1: https://docs.flutter.dev/ui/accessibility/web-accessibility
