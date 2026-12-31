---
title: Looks
summary: Every trait, paint and variant of a look, how looks are named and reused, states such as hovered and pressed, dark mode, themes and contrast checks.
---

A look says how an element is painted and how much room it takes. It is data: a list of traits, of type `List<Trait>`, given to an element as `look:`. A look applies only where it is named. There are no selectors, no cascade and no style passed down by accident, so reading one line of a view tells you how that element looks.

This page lists every trait and every value a trait takes. The traits that say where an element stands are explained in [Layout](layout.md), and the traits that move in [Motion](motion.md).

## A look

```lidra
const card = [Fill(Panel), Corner(12), Pad(Medium), Shade(Soft)]

const plan_look = [
  Like(card),
  Edge(paint: Soft, wide: 1),
  Hovered([Shade(Lifted)]),
  Pressed([Scale(0.98)]),
  Focused([Edge(paint: Accent, wide: 2)]),
  Selected([Edge(paint: Accent, wide: 2), Dark([Fill(Well)])]),
  Narrow([Pad(Small)]),
]

const brand = Tint(light: 0x7A1FA2, dark: 0xE1BEE7)

fn tag(paint: Paint) -> List<Trait> {
  [Fill(paint), Corner(8), Pad(Tiny), Letter(Small), Weight(Bold)]
}

view Front(plans: Plans) {
  Page(title: "Plans") {
    Row(gap: Medium, wrap: true) {
      for name in ["Solo", "Team", "Company"] keyed name {
        Tile(
          label: name,
          press: choose(name),
          selected: Some(plans.chosen == name),
          look: plan_look,
        ) {
          Words(name, look: [Letter(Large), Weight(Bold)])
          if name == "Team" { Words("Popular", look: tag(brand)) }
        }
      }
    }
    Words("You chose {plans.chosen}.", look: [Inked(Soft)])
  }
}
```

```console
$ lidra draw plans.lid --rows 8 --columns 60
  Plans

  ●──────╮  ╭─────────╮  ╭─────────╮
  ┃ Solo │  │ Team    │  │ Company │
  ┃──────╯  │ Popular │  ╰─────────╯
            ╰─────────╯

  You chose Solo.
```

A look can be written where it is used, as `look: [Letter(Large), Weight(Bold)]` is. A look used more than once gets a name.

## Naming, combining and reusing

A look is an ordinary value, so the ordinary tools of the language name and reuse it.

| Need | Write |
| --- | --- |
| A look used in several places | A `const`: `const card = [Fill(Panel), Corner(12)]` |
| A look built on another | `Like(card)` as a trait of the new look |
| A look that depends on a value | A function that gives a `List<Trait>`: `fn tag(paint: Paint)` |
| A look shared between files | `export const` in a module, imported where it is used |

**In order, later wins.** Traits apply in the order written. `Like(card)` stands for every trait of `card` at that place, and a trait after it replaces the same trait from it. `plan_look` starts from `card` and adds an edge.

**The same trait twice in one written list is an error.** Only the later one would count, so the first is a mistake:

```lidra
const loud = [Fill(Accent), Pad(Small), Fill(Alert)]
```

```console
$ lidra check wrong.lid
wrong.lid:6:14: this look has Fill twice, and only the later one would count
  const loud = [Fill(Accent), Pad(Small), Fill(Alert)]
               ^
  try: name the look to build on, and begin this one with Like(its_name)
  goal Wrong: Show what the checker refuses.
```

`Like` and the variants may appear more than once.

**Nothing is passed down.** An element takes nothing from the look of the element around it, with one exception: words with no `Inked` take whichever of the theme's inks stands out most from the fill behind them. A `Fill(Accent)` on a column therefore gives the words in it a readable ink without a word from you, and nothing else about them changes.

:::why
In a style sheet a rule far away can change an element, and nothing can check it. A look that is a list named at the element can be read in place, kept in a `const`, returned by a function and checked for contrast by the compiler.
:::

### An element's own look

With no `look`, an element has the theme's look for its kind:

| Element | Without a look |
| --- | --- |
| `Page` | Filled with `Paper` |
| `Button` | `Plain` is filled with `Panel`, `Strong` with `Accent`, `Danger` with `Alert`, `Quiet` has no fill |
| `Tile`, `Sheet`, `Popup`, the open list of a `Menu` | Filled with `Panel` |
| `Field`, `Choice`, `DayField` | Filled with `Well` |
| `Hint` | Filled with `Ink` |
| `Words` | `Strong` is bold, `Quiet` is inked `Soft`, `Danger` is inked `Alert` |

A look you give stands in place of that one. `tone:` picks another of the theme's looks without writing one.

## Traits

Every case of `Trait`, by what it does.

### Paint

| Trait | Takes | Meaning |
| --- | --- | --- |
| `Fill(paint)` | A `Paint` | The background |
| `Edge(paint:, wide:)` | A `Paint` and points | A border of that width |
| `Corner(points)` | Points | Rounded corners of that radius |
| `Shade(shading)` | `Flat`, `Soft` or `Lifted` | A shadow under the element: none, a slight one, or a deep one |
| `Blur(points)` | Points | Blurs what lies behind the element |
| `Fade(shown)` | 0 to 1 | How much of the element shows. 0 is invisible, 1 is solid |

### Words

| Trait | Takes | Meaning |
| --- | --- | --- |
| `Inked(paint)` | A `Paint` | The color of the words |
| `Letter(size)` | A `Measure` | The size of the letters: `Tiny`, `Small`, `Medium`, `Large`, `Huge` or `Exactly(points)` |
| `Weight(weighing)` | `Light`, `Regular` or `Bold` | How heavy the letters are |
| `Face(font)` | A packed font file | The font. See [Fonts](#fonts) |

### Room

| Trait | Takes | Meaning |
| --- | --- | --- |
| `Pad(size)` | A `Measure` | Room inside the element, on all sides |
| `Width(points)` | Points | Exactly that wide |
| `Height(points)` | Points | That tall. A least height where the element holds words |
| `Share(parts)` | A number | A part of the room left in its row or column |
| `Hidden` | Nothing | Not there: not laid out, not read aloud, not found by a test |
| `Stick(side)` | `Top`, `Bottom`, `Start` or `End` | Holds at that edge of its `Scroll` while its parent is in sight |
| `Placed(across:, down:)` | Two of `Start`, `Middle`, `End`, `Stretch` | Where it stands in its `Stack` |
| `Pinned(side)` | `Top`, `Bottom`, `Start` or `End` | Holds at that edge of the window |

[Layout](layout.md) explains each of these with examples, and gives the points of each `Measure` step.

### Drawn elsewhere, room unchanged

| Trait | Takes | Meaning |
| --- | --- | --- |
| `Shift(across:, down:)` | Points each way | Drawn that far from where it stands |
| `Turn(degrees)` | Degrees, clockwise | Drawn turned |
| `Scale(times)` | A factor | Drawn larger or smaller. 1 is its own size |

These three change how an element is drawn and leave the room it takes as it was, so nothing around it moves.

### Another look

| Trait | Takes | Meaning |
| --- | --- | --- |
| `Like(look)` | A look | Every trait of that look, at this place |

### Variants

A variant holds traits that apply only while its condition holds.

| Trait | Holds while |
| --- | --- |
| `Pressed(look)` | The element is being pressed |
| `Hovered(look)` | The pointer is over it, on a device that has a pointer |
| `Focused(look)` | It has the keyboard |
| `Selected(look)` | A `Tile` has `selected: Some(true)`, or a `Toggle` is on |
| `Disabled(look)` | The element cannot be used |
| `Dragged(look)` | A `Drag` is held |
| `Dark(look)` | The system is set to dark |
| `Narrow(look)` | The element's frame is under 600 points wide |
| `Roomy(look)` | The element's frame is at least 840 points wide |
| `InTerminal(look)` | The app runs in a terminal |
| `InWindow(look)` | The app runs anywhere else |
| `Calm(look)` | The person asked their system for less motion |

[States and conditions](#states-and-conditions) below says how they combine.

:::note
No element of the standard library can be disabled in Lidra 0.2.0, so `Disabled` is accepted and never holds.
:::

### Motion

| Trait | Takes | Meaning |
| --- | --- | --- |
| `Moves(how)` | `Spring(bounce:)`, `Timed(over:, curve:)` or `Still` | How the element travels from one look to another |
| `Entering(look)` | A look | The look it arrives from |
| `Leaving(look)` | A look | The look it leaves toward |
| `Same(name)` | A name | Two elements with one name on two screens: one grows into the other |
| `Tied(to:, from:, end:, look:)` | A label, two distances and a look | The look follows a scroll or a drag |
| `Stages(stages:, again:)` | A list of `Stage` and `Once`, `Times(n)` or `Forever` | Goes through several looks in turn |

[Motion](motion.md) covers these, with `How`, `Curve`, `Stage` and `Again`.

## Paints

A `Paint` is a color, given by its role or as a pair.

| Paint | Meaning |
| --- | --- |
| `Paper` | The background of a page |
| `Panel` | A surface on the page: a card, a bar, a sheet |
| `Well` | A sunken surface: a field, a track |
| `Accent` | The app's own color, for what matters most |
| `Alert` | Danger and errors |
| `Ink` | Words |
| `Soft` | Quieter words, and thin edges |
| `Tint(light:, dark:)` | A color of your own, as a pair: one for light and one for dark. Each is a whole number from 0 to `0xFFFFFF`, written as `0xRRGGBB` |
| `Blend(from:, end:, turn:)` | One paint running into another, at an angle of `turn` degrees |

The seven roles are valued by the [theme](#themes), each for light and for dark. Use roles wherever you can: a look made of roles follows the theme and the dark setting with nothing more written.

`Tint` always takes both colors, so dark cannot be forgotten. A color outside the range is refused:

```console
$ lidra check wrong.lid
wrong.lid:6:32: a color is from 0 to 0xFFFFFF, and 0x1FFFFFF is not
  const pink = [Fill(Tint(light: 0x1FFFFFF, dark: 0))]
                                 ^
  goal Wrong: Show what the checker refuses.
```

`stands_out` tells whether one paint can be read on another, with a contrast of at least 4.5 to 1 in light and in dark, by the standard theme:

```lidra
test brand.stands_out(Paper)
test not Accent.stands_out(Alert)
```

## States and conditions

A variant is a part of a look, so states need no code. The place the app runs in picks the variants by itself as the pointer, the keyboard, the width and the system's setting change. Hovering or pressing never asks your program anything.

```lidra
const plan_look = [
  Like(card),
  Edge(paint: Soft, wide: 1),
  Hovered([Shade(Lifted)]),
  Pressed([Scale(0.98)]),
  Focused([Edge(paint: Accent, wide: 2)]),
  Selected([Edge(paint: Accent, wide: 2), Dark([Fill(Well)])]),
  Narrow([Pad(Small)]),
]
```

- Variants apply at their place in the list, so a variant written after a trait replaces it while the variant holds. `Selected([Edge(paint: Accent, wide: 2)])` replaces the soft edge above it for the chosen plan.
- **A variant inside a variant needs both.** `Selected([..., Dark([Fill(Well)])])` fills with `Well` only for a selected tile in dark mode.
- A variant can hold any trait, `Hidden` included. That is how [two arrangements](layout.md#two-arrangements) are written.

### Focus

What can be pressed shows the theme's ring around it when it has the keyboard. A look with a `Focused` variant shows that in its place, as `plan_look` does with a thicker edge.

### Terminal and window

`InTerminal` and `InWindow` give one place a look of its own. `InTerminal([Hidden])` leaves an element out of the terminal, and `InWindow([Hidden])` shows it there only:

```lidra
view Front(badge: Badge) {
  Page(title: "Badge") {
    Column(gap: Medium) {
      Words(badge.name, look: title)
      Words("Shown in a window only", look: [InTerminal([Hidden])])
      Words("Shown in a terminal only", look: [InWindow([Hidden])])
      Words(
        "Faded and turned",
        look: [Fade(0.6), Turn(-3), Shift(across: 8, down: 0)],
      )
      Words(
        "Sized",
        look: [Width(160), Height(48), Fill(Well), Edge(paint: Soft, wide: 1)],
      )
    }
  }
}
```

```console
$ lidra draw badge.lid --rows 12 --columns 50
  Badge                                          ┃
                                                 ┃
                                                 ┃
    Ada                                          ┃
                                                 ┃
                                                 ┃
  Shown in a terminal only                       ┃
                                                 ┃
   Faded and turned                              ┃
                                                 ┃
  ┌──────────────────┐                           ┃
  │Sized             │                           │
```

## Dark mode

Every app has a dark mode without code for it. Each role of the theme and each `Tint` holds a light and a dark color, and the place takes the one that fits the system's setting.

For anything beyond color, the `Dark` variant holds traits for dark only, such as a flatter shadow:

```lidra
const raised = [Shade(Lifted), Dark([Shade(Flat), Edge(paint: Soft, wide: 1)])]
```

Both modes are checked. A color that reads well in light and badly in dark fails the build, as the next section shows.

## Words stay readable

Lidra checks that words stand out from what is behind them, in light and in dark. Small words need a contrast of 4.5 to 1. Large words, with a `Letter` of `Large`, `Huge` or at least 24 points, need 3 to 1.

**In a look.** Where a look written in the code sets both the ink and the fill, `lidra check` works out every mix of its variants in both modes:

```lidra
const faint = [Fill(Paper), Inked(Tint(light: 0xBBBBBB, dark: 0x444444))]

view Front(wrong: Wrong) { Words(wrong.title, look: faint) }
```

```console
$ lidra check wrong.lid
wrong.lid:6:15: words in this look cannot be read well in light: 0xBBBBBB on 0xFFFFFF is 1.91 to 1, and they need 4.5
  const faint = [Fill(Paper), Inked(Tint(light: 0xBBBBBB, dark: 0x444444))]
                ^
  goal Wrong: Show what the checker refuses.
```

A role can fail too. `Paper` is white in light and nearly black in dark, so as an ink on a fill that is dark in both modes it reads in light only:

```lidra
const sunset = Blend(
  from: Tint(light: 0x7A1FA2, dark: 0x4A148C),
  end: Tint(light: 0x0B57D0, dark: 0x0D47A1),
  turn: 90,
)

const title = [
  Letter(Huge),
  Weight(Bold),
  Inked(Paper),
  Fill(sunset),
  Pad(Medium),
  Corner(16),
]
```

```console
$ lidra check badge.lid
badge.lid:12:15: words in this look cannot be read well in dark: 0x121316 on 0x4A148C is 1.56 to 1, and they need 3
  const title = [
                ^
  goal Badge: Show a badge in several looks.
...
```

The fix is to say the color for both modes, `Tint(light: 0xFFFFFF, dark: 0xFFFFFF)`, or to leave `Inked` out and let the words take the ink that stands out. Both ends of a `Blend` are checked.

**On a screen.** The fill behind words often comes from another element, where no single look shows the pair. Colors are data, so a mock screen checks the rest with nothing drawn: each screen a test reaches, at the start and after each step, with the fill that really lies behind each word.

```lidra
view Front(wrong: Wrong) {
  Column(look: [Fill(Tint(light: 0x202020, dark: 0xF0F0F0))]) {
    Words(wrong.title, look: [Inked(Ink)])
  }
}
test doing [] shows ["Milk"]
```

```console
$ lidra test wrong.lid
wrong.lid:11:1: this test stopped before it finished
  test doing [] shows ["Milk"]
  ^
  the words "Milk" cannot be read well in light: 0x17181A on 0x202020 is 1.09 to 1, and they need 4.5
  goal Wrong: Show what the checker refuses.
```

**Over a picture or a blur** nothing can be worked out. `lidra check` lists such words as not proved, and a `Fill` between the words and the picture settles it:

```console
$ lidra check cover.lid
OK: 1 goal, 1 function, 0 actions, 1 view, 0 tests
Not proved readable, over a picture or a blur:
  Words (cover.lid:12)
...
```

```lidra
    Stack(look: [Width(240), Height(120)]) {
      Picture(label: "A leaf", from: Packed(leaf))
      Words(
        cover.title,
        look: [Placed(across: Start, down: End), Pad(Small), Fill(Panel)],
      )
    }
```

## Themes

A `Theme` values the seven roles and the two width breaks for the whole app.

```lidra
type Theme {
  paper: Paint
  panel: Paint
  well: Paint
  accent: Paint
  alert: Paint
  ink: Paint
  soft: Paint
  narrow: Decimal
  roomy: Decimal
}
```

`standard_theme()` gives the theme an app has when it is given none:

| Role | Light | Dark |
| --- | --- | --- |
| `paper` | `0xFFFFFF` | `0x121316` |
| `panel` | `0xF4F5F6` | `0x1C1E22` |
| `well` | `0xE9EAEC` | `0x26292E` |
| `accent` | `0x0B57D0` | `0x8AB4F8` |
| `alert` | `0xB3261E` | `0xF2B8B5` |
| `ink` | `0x17181A` | `0xF2F3F5` |
| `soft` | `0x55585E` | `0xB4B8BF` |

`narrow` is 600 and `roomy` is 840, in points.

Change a few with `copy`, keep the result in a `const`, and hand it to `screen.run` as `theme:`:

```lidra
const ours = standard_theme().copy(
  panel: Tint(light: 0xF6F0F8, dark: 0x241B29),
  accent: Tint(light: 0x7A1FA2, dark: 0xE1BEE7),
)

view Front(themed: Themed) {
  Page(title: "Themed") {
    Column(gap: Small, look: [Fill(Panel), Pad(Medium), Corner(12)]) {
      Readout(label: "Count", words: "{themed.count}")
      Button(label: "More", press: more(), tone: Strong)
    }
  }
}

fn main(screen: Screen) { screen.run(Front, theme: ours) }
```

A theme carries three rules, checked when the `const` is worked out while building:

| Rule | Requires |
| --- | --- |
| `own_colors` | Each color of a theme is a `Tint` |
| `ink_reads` | `Ink` stands out on `Paper`, `Panel` and `Well` |
| `fills_read` | `Ink` or `Paper` stands out on `Accent` and `Alert` |

```lidra
const ours = standard_theme().copy(ink: Tint(light: 0x999999, dark: 0xFFFFFF))
```

```console
$ lidra check wrong.lid
wrong.lid:6:7: ours cannot be worked out: Ink must stand out on Paper, Panel and Well.
  const ours = standard_theme().copy(ink: Tint(light: 0x999999, dark: 0xFFFFFF))
        ^
  goal Wrong: Show what the checker refuses.
```

Because of those rules, `copy` on a theme can fail. Writing it in a `const` has the build check it once. Where a program gives its screen a theme of its own, a look made only of roles is checked on the mock screen of each test, with that theme's colors.

## Fonts

`import ... from file` packs a font file that lies beside the code into the program and names it. `Face` uses it:

```lidra
import brand from file "fonts/Brand.ttf"

const title = [Face(brand), Letter(Large)]
```

A missing file fails the build. An element with no `Face` has the system's font, and so does every element in a place that cannot show a font of its own.

## What a place leaves out

Some traits are finish: a place that lacks one draws the nearest plain thing, and the program works the same. `lidra check` lists what each place drops for the looks a program uses:

```console
$ lidra check plans.lid
OK: 1 goal, 2 functions, 1 action, 1 view, 3 tests (3 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
Finish dropped on terminal: Shade (plans.lid:8), Hovered (plans.lid:13), Shade (plans.lid:13), Scale (plans.lid:14), Letter (plans.lid:23), Letter (plans.lid:36).
Finish dropped on phone: Hovered (plans.lid:13).
Finish dropped on native window: Hovered (plans.lid:13).
...
```

| Place | Drops |
| --- | --- |
| `page`, `window` | Nothing |
| `terminal` | `Shade`, `Blur`, `Fade`, `Face`, `Letter`, `Turn`, `Scale`, `Hovered`, `Dragged` and all motion |
| `phone`, `native window` | `Blur`, `Hovered`, `Dragged`, `Entering`, `Leaving`, `Same`, `Tied`, `Stages` |

A terminal keeps fills, inks, edges, padding, sizes, `Weight`, and the variants `Focused`, `Selected`, `Dark`, `Narrow` and `Roomy`.

## Common mistakes

| Mistake | Message |
| --- | --- |
| The same trait twice in a list | `this look has Fill twice, and only the later one would count` |
| Ink and fill too close | `words in this look cannot be read well in light: 0xBBBBBB on 0xFFFFFF is 1.91 to 1, and they need 4.5` |
| A color above `0xFFFFFF` | `a color is from 0 to 0xFFFFFF, and 0x1FFFFFF is not` |
| `Placed` outside a `Stack` | `a look with Placed works only on what stands directly in a Stack, and this stands somewhere else` |
| A theme whose ink cannot be read | `ours cannot be worked out: Ink must stand out on Paper, Panel and Well.` |

## See also

- Next: [Motion](motion.md)
- [Layout](layout.md)
- [Elements](elements.md)
- [Terminal views](terminal-views.md)
- [Testing a screen](testing.md)
- [Screens overview](overview.md)
