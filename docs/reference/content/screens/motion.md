---
title: Motion
summary: How a look moves, with Moves, Entering, Leaving, Same, Tied and Stages, their timing, what people who asked for less motion get, and what tests see.
---

Motion in Lidra is part of a [look](looks.md). Your code says where an element ends up and how it travels there, and the place that draws the screen draws every frame between. The program is never called for a frame, and it never waits for a movement to end: the state is already at the end, and a test sees it at once.

This page covers every trait that moves: `Moves`, `Entering`, `Leaving`, `Calm`, `Same`, `Tied` and `Stages`, with the types `How`, `Curve`, `Stage` and `Again`. Dragging, which also moves an element, is on [Drag, files and keys](input.md).

:::why
A program that sets a value at every frame stutters whenever it is busy, and a movement described by keyframes has no speed to carry on from when its end changes half way. Giving the end and the way to travel leaves the frames to the code that draws, which is the only code that can keep time.
:::

## The traits of motion

| Trait | Takes | Meaning |
| --- | --- | --- |
| `Moves(how)` | A `How` | When this element's look, place or size changes, it travels there. Without it, the change is a jump |
| `Entering(look)` | A look | The look the element starts from when it first appears |
| `Leaving(look)` | A look | The look the element travels to when its line is no longer shown |
| `Calm(look)` | A look | A variant that holds while the person's system asks for less motion |
| `Same(name)` | A `Text` | Two elements with one name in two steps: the new one starts where the old one was |
| `Tied(to:, from:, end:, look:)` | A label, two distances in points, a look | The look follows how far a `Scroll`, a `Page` or a `Drag` has gone |
| `Stages(stages:, again:)` | A `List<Stage>` and an `Again` | The element visits several looks in turn |

Like every trait, these apply only to the element whose look names them. Nothing moves because something around it does.

## Travelling: Moves, Entering and Leaving

The file `shelf.lid` shows a list of books. A row slides in when it appears, slides out when it is removed, and slides to its new position when the list is reversed:

```lidra
const row_look = [
  Fill(Panel),
  Pad(Small),
  Corner(8),
  Moves(Spring(bounce: 0.2)),
  Entering([Fade(0), Shift(across: -24, down: 0)]),
  Leaving([Fade(0), Shift(across: 24, down: 0)]),
  Calm([Moves(Timed(over: 150.milliseconds, curve: Linear))]),
]
```

```lidra
    None => Page(title: "Shelf") {
      Column(gap: Small) {
        for name in shelf.books keyed name {
          Row(gap: Small, align: Middle, look: row_look) {
            Tile(
              label: name,
              press: show(name),
              look: [Same("cover-{name}"), Width(80), Height(40)],
            ) {
              Words(name)
            }
            Button(label: "Remove {name}", press: drop(name), tone: Quiet)
          }
        }
        Button(label: "Reverse", press: turn())
      }
    }
```

```console
$ lidra draw shelf.lid --rows 12 --columns 50
  Shelf

   Dune       [ Remove Dune ]

   Emma       [ Remove Emma ]

   Ulysses    [ Remove Ulysses ]

  [ Reverse ]
```

`lidra draw` shows the end state, as every terminal does: a terminal has no motion.

**`Moves` covers every change.** A new look from the program, a variant such as `Pressed` or `Hovered` taking hold, and a new position because something beside the element grew, all travel the same way. In a browser `Moves` carries the fill, the ink, `Fade`, the color and width of an `Edge`, `Shade`, `Corner`, `Blur`, the size of letters, `Shift`, `Turn`, `Scale`, `Pad`, `Width` and `Height`.

**Reordering needs keys.** A row with a key is the same element in another position, so it slides there. This is one reason a `for` in a view is always [keyed](views.md#loops-are-keyed). Pressing `Reverse` in the example moves the three rows past each other.

**`Entering` is where it comes from.** The row starts faded out and 24 points to the left, and travels to its own look as its `Moves` says. An element with `Entering` and no `Moves` takes a quarter of a second.

**`Leaving` is where it goes.** When the program no longer shows the line, the screen keeps drawing the element until it reaches its `Leaving` look, and then removes it. For the program it is gone at once: it is not read, it takes no press, and a test does not find it.

**A change on the way takes over.** If the end changes while the element travels, it carries on from where it is and how fast it is going. Nothing queues and nothing jumps.

`Entering`, `Leaving` and `Dragged` may not stand inside themselves:

```lidra
const look = [Entering([Fade(0), Entering([Fade(1)])])]
```

```console
$ lidra check nested.lid
nested.lid:6:15: Entering stands inside itself here
  const look = [Entering([Fade(0), Entering([Fade(1)])])]
                ^
  goal Nested: Greet with words that fade in.
```

## Timing: How and Curve

`Moves` and each `Stage` take a `How`:

```lidra
type How = Spring(bounce: Decimal) | Timed(over: Duration, curve: Curve) | Still
type Curve = Linear | EaseIn | EaseOut | EaseBoth
```

| How | Meaning |
| --- | --- |
| `Spring(bounce:)` | A spring pulls the element to its end. With a `bounce` of 0 it settles without passing the end, in about half a second. A larger bounce swings past the end and back, and takes longer. Values above about 0.9 are treated as 0.9 |
| `Timed(over:, curve:)` | The change takes exactly `over`, a `Duration` such as `0.3.seconds` or `150.milliseconds` |
| `Still` | No travel: the change is a jump. Use it in a look built with `Like` to switch off the `Moves` of the look it builds on |

| Curve | Speed |
| --- | --- |
| `Linear` | The same throughout |
| `EaseIn` | Starts slowly |
| `EaseOut` | Ends slowly |
| `EaseBoth` | Starts and ends slowly |

A spring suits anything a person moves or interrupts, because it has a speed to carry over. `Timed` suits a fade, or a change that has to take a known time.

Lidra has no signal for the end of a movement. An element or trait never takes an action to run when a movement ends (`MOVE-004`). If the program has to do something later, that is [a job](slow-work.md) that waits on the clock, which a test can mock.

:::why
With an end signal, what a program does next would depend on how fast a place draws, and a terminal, which draws no motion, would behave differently from a browser. A test could not skip the wait either.
:::

## Less motion: Calm

Many systems have a setting that asks apps for less motion. Lidra honors it without any code from you:

| What the look says | What the person sees with less motion |
| --- | --- |
| `Moves`, and the look or paint changes | The paint changes over 150 milliseconds. `Shift`, `Turn`, `Scale` and sizes change at once |
| `Moves`, and the element changes position | A short fade in its new position |
| `Entering`, `Leaving` | A fade of under 200 milliseconds, whatever the look inside says |
| `Tied` | The look changes all at once at the half way point |
| `Stages` | The element goes to the last look at once. One that repeats `Forever` keeps its own look |

`Calm(look)` is a [variant](looks.md#states-and-conditions): its look applies while the system asks for less motion. Use it where the default is not what you want. In `row_look`, `Calm([Moves(Timed(over: 150.milliseconds, curve: Linear))])` keeps the rows travelling, but quickly and evenly. A look with `Calm` is trusted to have decided: its `Entering` and `Leaving` looks apply as written.

## One thing on two pages: Same

`Same(name)` joins two elements that stand for one thing in two different screens, such as a small cover in a list and the large cover on the page that the press opens. In `shelf.lid` both carry `Same("cover-{name}")`:

```lidra
            Tile(
              label: name,
              press: show(name),
              look: [Same("cover-{name}"), Width(80), Height(40)],
            ) {
              Words(name)
            }
```

```lidra
    Some(name) => Page(title: name, back: Some(close())) {
      Stack(look: [
        Same("cover-{name}"),
        Width(220),
        Height(120),
        Fill(Panel),
      ]) {
        Words(name)
      }
    }
```

When an element with a name appears in the same step in which another with that name leaves, the new one starts at the place and size of the old one and travels to its own, as its `Moves` says or in a quarter of a second. The rules:

- The one that left is hidden at once, so the person sees one cover and not two.
- Of the new one's `Entering` look, only what changes neither place nor size applies, such as a fade.
- If the one leaving was still travelling, the new one starts from where it was on its way.
- A place without `Same` shows the new element in its place.

The name is ordinary text, worked out like any other value. Make it unique for each thing, as the book's name does here.

## Following a scroll or a drag: Tied

`Tied(to:, from:, end:, look:)` carries an element toward `look` as something the person moves goes from one distance to another, and back again. The file `stories.lid` has a heading that shrinks while the page scrolls its first 160 points:

```lidra
const heading = [
  Letter(Huge),
  Stick(Top),
  Fill(Paper),
  Tied(to: "Stories", from: 0, end: 160, look: [Letter(Medium), Shade(Soft)]),
]
```

| Input | Meaning |
| --- | --- |
| `to` | The label of a `Scroll` or a `Drag`, or the title of a `Page` |
| `from`, `end` | Distances in points. At `from` the element has its own look, at `end` it has `look`, and between them it is part way |
| `look` | The look reached at `end` |

What the distance measures depends on what the look is tied to:

| Tied to | The distance is |
| --- | --- |
| A `Page` | How far the window has scrolled |
| A `Scroll` | How far it has scrolled. For `along: Both`, how far down |
| A `Drag` | How far it has been pulled, in any direction |

`Scroll` takes an optional `label` for this purpose: `Scroll(label: Some("Feed"))`. A screen reader says it too. Points, not a share of the whole length, are used so that a heading shrinks by the same amount of scrolling on a short page and on a long one.

`from` may be the larger of the two, in which case the look is reached on the way back. A look may hold several `Tied` traits, each with its own range or its own target.

A look tied to a label that nothing on the screen has is a mistake that a test finds. This view ties its words to `"List"`, and no `Scroll`, `Drag` or `Page` shown is called that:

```lidra
view Front(loose: Loose) {
  Page(title: "Loose") {
    Words(
      "Count: {loose.count}",
      look: [Tied(to: "List", from: 0, end: 100, look: [Fade(0.5)])],
    )
    Button(label: "More", press: more())
  }
}
```

```console
$ lidra check loose.lid
loose.lid:20:1: this test stopped before it finished
  test doing [Press("More")] shows ["Count: 1"]
  ^
  a look is Tied to List, and no Scroll, Drag or Page shown is called that
  goal Loose: Count presses under words that fade as a list scrolls.
```

:::note
A tied look that changes how much room an element takes does not move the `Scroll` or `Page` it is tied to. A browser would otherwise scroll to keep the text being read in place, the look would follow, and the two would chase each other.
:::

## Several looks in turn: Stages

`Stages(stages:, again:)` takes an element through a list of looks, each reached in its own way. This badge swells and settles, forever:

```lidra
const pulse = [
  Fill(Alert),
  Pad(Tiny),
  Corner(8),
  Stages(
    stages: [
      Stage(look: [Scale(1.2)], how: Timed(over: 0.3.seconds, curve: EaseOut)),
      Stage(look: [], how: Spring(bounce: 0.3)),
    ],
    again: Forever,
  ),
]
```

```lidra
type Stage {
  look: List<Trait>
  how: How
}
type Again = Once | Times(count: Int) | Forever
```

- The element starts from its own look and visits each stage's `look` in order, each by that stage's `how`. `Still` goes there at once.
- An empty look, `[]`, is the element's own look.
- `again` says how often the whole list is gone through: `Once`, `Times(3)` or `Forever`. It has no default, so a reader sees at once whether the movement stops. After the last time, the element rests in the last look.
- The stages begin when the element appears, and begin again when the program gives it different `Stages`. A change in the rest of the look does not restart them.

Lidra has no timeline language. A long, authored animation is made in a design tool and played by a package: see [the Lottie package](package-views.md#play-a-lottie-file).

## What a look inside Tied or a Stage may hold

`Tied` and `Stages` go from one look to another bit by bit, so the look inside may hold only traits that have a half way: `Fill`, `Inked`, `Edge`, `Corner`, `Shade`, `Blur`, `Fade`, `Letter`, `Weight`, `Pad`, `Width`, `Height`, `Shift`, `Turn` and `Scale`, and `Like` with a look made of those. The checker refuses a variant, `Hidden` or a trait of motion written there:

```lidra
const look = [Tied(
  to: "Halfway",
  from: 0,
  end: 100,
  look: [Hidden, Hovered([Fade(0)])],
)]
```

```console
$ lidra check halfway.lid
halfway.lid:10:10: Tied goes from one look to another bit by bit, and Hidden has no half way
    look: [Hidden, Hovered([Fade(0)])],
           ^
  goal Halfway: Greet with words that fade as the page scrolls.
halfway.lid:10:18: Tied goes from one look to another bit by bit, and Hovered has no half way
    look: [Hidden, Hovered([Fade(0)])],
                   ^
  goal Halfway: Greet with words that fade as the page scrolls.
```

## What code and tests see

- **No frames.** The program is not called while something travels.
- **The end state.** A mock screen holds every element at its end look and place at once. `shelf.lid` tests removal and reordering with no waiting:

```lidra
test doing [Press("Remove Emma")] shows ["Dune", "Ulysses"]
test {
  const screen = Screen.mock(steps: [Press("Remove Emma")])
  screen.run(Front)
  not screen.read().contains("Emma")
}
test doing [Press("Reverse")] shows ["Ulysses", "Emma", "Dune"]
```

- **Leaving is gone.** The second test reads the whole screen and finds no `Emma`, whatever the row's `Leaving` says (`MOVE-003`).
- **Ties are checked.** A test that shows an element tied to a missing label fails, as shown above.

## Where motion is drawn

Motion is finish: a place without it shows the end state, and the program works the same. `lidra check` lists what each place drops:

```console
$ lidra check shelf.lid
OK: 1 goal, 1 function, 4 actions, 1 view, 4 tests (4 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
Finish dropped on terminal: Moves (shelf.lid:26), Entering (shelf.lid:27), Fade (shelf.lid:27), Leaving (shelf.lid:28), Fade (shelf.lid:28), Calm (shelf.lid:29), Moves (shelf.lid:29), Same (shelf.lid:41), Same (shelf.lid:53).
Finish dropped on phone: Entering (shelf.lid:27), Leaving (shelf.lid:28), Same (shelf.lid:41), Same (shelf.lid:53).
Finish dropped on native window: Entering (shelf.lid:27), Leaving (shelf.lid:28), Same (shelf.lid:41), Same (shelf.lid:53).
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (shelf.lid:4).
```

| Place | Draws |
| --- | --- |
| `page`, `window` | All of it |
| `phone`, `native window` | `Moves` and `Calm`. `Entering`, `Leaving`, `Same`, `Tied` and `Stages` are dropped |
| `terminal` | None. Every change is a jump |

## Common mistakes

| Mistake | What happens |
| --- | --- |
| `Entering` or `Leaving` on an element whose `for` key changes at every step | The element is new each time, so it enters again. Key rows by something that stays, such as an id |
| Expecting `Leaving` to delay the program | The element is gone for the program at once. A step that must come later is a job |
| `Tied(to: "feed", ...)` when the scroll has no label | A test fails: "a look is Tied to feed, and no Scroll, Drag or Page shown is called that" |
| A variant or `Hidden` inside `Tied` or a `Stage` | The checker refuses it: it "has no half way" |
| `Stages` with no `again` | `again` is required. Write `Once`, `Times(n)` or `Forever` |

## See also

- [Looks](looks.md), for every other trait and for variants
- [Drag, files and keys](input.md), for `Drag`, `Dragged` and `Landing`
- [Views from a package](package-views.md), for animations made in a design tool
- [Testing a screen](testing.md)
- [Slow work: jobs](slow-work.md), for doing something after a wait
- Next: [Drawing, charts and games](drawing.md)
