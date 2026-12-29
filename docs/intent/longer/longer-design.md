---
prefix: LONG
---
# Longer motion

Status: built as proposed. The owner has not looked at it in detail.

## Context and Design Philosophy

[Motion](../motion/motion-design.md) carries an element from one look to another.
Two movements are not that: one that follows a place the person controls, and one that
passes through several looks. The layer does both alone, and the program is never called
for a frame.

## Following

```
Page(title: "Stories") {
  Words("Stories", look: [
    Letter(Huge),
    Stick(Top),
    Tied(to: "Stories", from: 0, end: 160, look: [Letter(Medium), Shade(Soft)]),
  ])
  ...
}
```

`Tied(to:, from:, end:, look:)` carries the element to `look` as the place it is
tied to goes from one distance to the other, in points, and back again.

- `to` is the label of a `Scroll`, a `Drag` or a `Page`. `Scroll` has an optional
  `label` for this, which a screen reader gives too. A label that nothing shown has leaves the
  element as it is, and a test that shows it fails and says so. Where two have it, the last one shown counts.
- For a `Page` the distance is how far the window has scrolled. For a `Scroll` along `Both` it is how
  far down. For a `Drag` it is how far it was pulled, in any direction.
- `from` may be the larger one: the look is then reached on the way back.
- With less motion asked for, the element changes at once at the half way point.
- A look that changes how much room things take does not move what it is tied to. A browser
  would scroll to keep in place what the person reads, the look would follow, and the two
  would chase each other, so the layer turns that off for a `Scroll` or a `Page` with a look tied to it.

## In stages

```
Stages(stages: [
  Stage(look: [Scale(1.2)], how: Timed(over: 0.3.seconds, curve: EaseOut)),
  Stage(look: [], how: Spring(bounce: 0.3)),
], again: Forever)
```

The element visits each look in turn, each by its own `how`, from its own look. An empty look is the
element's own. `again` is `Once`, `Times(3)` or `Forever`.
After the last time it rests in the last look. `Still` goes there at once. With less motion asked for the
element goes to the last look at once, and one that repeats forever keeps its own look.

It begins when the element appears, and again when the program gives it other `Stages`. A change of the rest of the look
does not start it anew.

## What a look inside may hold

`Tied` and a `Stage` change paint, letters, size and place. Variants, motion and `Hidden` inside them would have no
half way, so the checker refuses them where the look is written out, and the layer passes over them elsewhere.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| What a look is tied to | The label of what moves | The nearest one around it | A heading above a list is not inside it |
| How far | Points | A part of the whole length | A heading should shrink by the same scroll on a short page and a long one |
| Files from design tools | Left to a package | `Animation`, an element that plays Lottie files | Its player is large, and few programs need it |
| How often | Always said | `Once` when left out | A trait's inputs have no defaults in Lidra, and the reader sees at once whether it stops |

## Open Questions & Future Decisions

### Deferred
1. Beginning the stages when the element scrolls into sight.
