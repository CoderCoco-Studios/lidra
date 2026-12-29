---
prefix: MOVE
---
# Motion

Status: approved by the owner.

## Context and Design Philosophy

Code says where a thing ends up and how it travels there. The
[layer](../layers/layers-design.md) draws every frame between. A slow program
never makes a movement stutter, and a program never waits for a movement to end.
The state is already at the end, and a test sees it at once.

Motion is written as traits of a [look](../looks/looks-design.md), so it applies
only where it is named. SwiftUI withdrew the form that moved every change under a
view, in favor of one tied to a value [R1]. React Native Reanimated runs its
motion code on the drawing thread because the program's thread answers too late
[R2].

## Travelling

```
const row_look = [
  Moves(Spring(bounce: 0.2)),
  Entering([Fade(0), Shift(across: -24, down: 0)]),
  Leaving([Fade(0), Shift(across: 24, down: 0)]),
  Calm([Moves(Timed(over: 150.milliseconds, curve: Linear))]),
]
```

| Trait | Means |
|---|---|
| `Moves(how)` | When this element's look, place or size changes, it travels there. Without it, the change is a jump |
| `Entering(traits)` | The look it starts from when it first appears. It travels as its `Moves` says, or in a quarter of a second |
| `Leaving(traits)` | The look it travels to when its line is no longer shown |
| `Calm(traits)` | Applies when the person has asked for less motion |

`how` is `Spring(bounce:)`, `Timed(over:, curve:)` or `Still`.

- **Any change travels the same way**: a new look from the program, a variant such
  as `Pressed`, or a new place because something beside it grew.
- **Reordering.** A row with a key is the same element in a new place, so it
  slides there. This is why a `for` in a view is `keyed`. Motion for React and
  Compose both need keys for this [R3][R4].
- **Leaving.** The layer keeps an element that has left until it arrives at its
  `Leaving` look. For the program it is gone at once: it is not read, pressed or
  found by a test. Motion for React needs a wrapper that stays, and keys, to do
  this [R5].
- **A change on the way.** A new end takes over from where the element is and how
  fast it is going. Nothing queues and nothing jumps.
- **Size.** Where a layer cannot lay out again at each frame it scales the
  element, which can distort what is inside for a moment [R3].

## Following a finger

```
Drag(
  label: "Note {note.id.value}",
  along: Both,
  drop: fn(let_go) { moved(id: note.id, let_go) },
) {
  NoteCard(note)
}
```

A `Drag` follows the finger or pointer in the layer, frame by frame. When it is
let go it sends `drop` once, with a `Drop`: how far it went, how fast it was
going, and the label of the `Landing` under it, if any. The action decides where
the thing belongs now. The element travels there from where it was let go, and a
spring carries the speed over. If the action fails or changes nothing, it springs
back.

- The `Dragged` variant gives its look while held.
- Sorting a list and moving a card between columns are a `Drag` and `Landing`s.
- Swiping away is a `Drag` whose action removes the item. `Leaving` then carries
  on in the same direction.
- A `Drag` has a required label, and the arrow keys move it too, so a pointer is
  never the only way.

`Tied(to:, from:, end:, look:)` makes a look follow a place the layer owns: how far a
`Scroll` has gone, or how far a `Drag` has been pulled. A heading that shrinks as
a page scrolls is one. The layer does it alone ([longer motion](../longer/longer-design.md)).

## Longer movements

| Need | Answer |
|---|---|
| A few stages, perhaps repeating | `Stages([Stage(...), ...], again: Forever)`: looks visited in turn, each with its own `how` |
| One page giving way to another | `Entering` and `Leaving` on each `Page` |
| A picture that grows into the next page | `Same("cover-{book.id}")` on both. The one entering starts from where the one leaving was |
| Things arriving one after another | `Entering` with `Timed(over:, curve:, wait:)` worked out from the position |
| Character work, drawn in a design tool | A package that plays such files, for example Lottie [R6], in a [view that it brings](../brought/brought-design.md) |

**One thing on two pages.** With `Same`, the picture on the new page starts at the
place and size of the one that left, and travels as its `Moves` says, or in a
quarter of a second. The one that left is hidden at once, also where its page is
still on its way out, so the person sees one picture and not two. Of its
`Entering` look, only what does not travel applies, such as a fade. A layer
without `Same` shows the new picture in its place.

Lidra has no timeline language. A long, authored animation is made in a tool for
that.

## Less motion

When the person's system asks for less motion [R7], a layer swaps travel across
the screen and changes of size for a short fade. A look with `Calm` says what to
do instead. An author who does nothing still gets the safe result.

## What code sees

- **No frames.** The program is never called while something travels.
- **No end signal.** There is no "finished" to wait for. A wait is a job with
  the clock, which a test can mock.
- **Tests.** A mock screen has every element at its end look and place. An
  element that is leaving is not there.
- **Steps.** `LetGo(label:, across:, down:, onto:)` lets go of a `Drag` in a
  `doing` test.

## Phases

Phase 3 checks these traits and `Drag`, and gives tests the end state and the
`LetGo` step. Phase 4 draws `Moves`, `Entering`, `Leaving`, reordering, `Calm` and
`Drag` in the first layer. Phase 10 adds `Tied`, `Same`, `Stages`, and the same motion in the other layers.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Form | The end, and how to travel | Code that sets a value at each frame | It stutters when the program is busy, and cannot cross a pipe in time |
| | | Keyframes on a timeline as the main form | A change on the way has no speed to carry on from |
| Reach | The element whose look says `Moves` | Everything under a view, or inside a block of code | SwiftUI withdrew the first [R1]. The second moves things the author never looked at |
| An element that leaves | Kept by the layer | Kept by the program until told it is done | Logic would wait on drawing, and a test could not skip it |
| Dragging | The layer follows, the program decides at the end | An action for each move of the finger | One answer per frame from the program |
| End signal | None | A callback when a movement ends | What a program does next would depend on how fast a layer draws |
| Authored animation | Files, played by a package | A timeline language | Tools for it exist, and designers use them |

## Open Questions & Future Decisions

### Deferred
1. The numbers of a spring beyond `bounce`.
2. Pinching, turning and long presses.
3. Deciding in the layer what a fast flick means, before the program answers.
4. Sound and touch feedback tied to a movement.

## References

- R1: https://developer.apple.com/forums/thread/701177
- R2: https://docs.swmansion.com/react-native-reanimated/docs/guides/worklets
- R3: https://motion.dev/docs/react-layout-animations
- R4: https://developer.android.com/develop/ui/compose/lists
- R5: https://motion.dev/docs/react-animate-presence
- R6: https://docs.lottiefiles.com/en/format/lottie-json
- R7: https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/prefers-reduced-motion
