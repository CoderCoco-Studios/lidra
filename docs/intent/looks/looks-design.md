---
prefix: LOOK
---
# Looks

Status: approved by the owner.

## Context and Design Philosophy

A look says how an element is painted and how much room it takes. A program makes
its own looks and names them. A look is data: a list of traits. It applies only
where it is named, so reading one line of a [view](../screens/screens-design.md)
says how that element looks. There are no selectors, no cascade and no style
passed down by accident. [Motion](../motion/motion-design.md) adds traits that
move.

## A look

```
const card = [Fill(Panel), Corner(12), Pad(Medium), Shade(Soft)]

const plan_look = [
  Like(card),
  Edge(paint: Soft, wide: 1),
  Hovered([Shade(Lifted)]),
  Pressed([Scale(0.98)]),
  Selected([Edge(paint: Accent, wide: 2)]),
  Narrow([Pad(Small)]),
]
```

Every element takes `look:`, a `List<Trait>`.

| Kind | Traits |
|---|---|
| Paint | `Fill`, `Edge`, `Corner`, `Shade`, `Blur`, `Fade` |
| Words | `Face`, `Letter` for size, `Weight`, `Inked` |
| Room | `Pad`, `Width`, `Height`, `Share`, `Hidden`, `Stick`, `Placed`, `Pinned` |
| Drawn elsewhere, room unchanged | `Shift`, `Turn`, `Scale` |
| Another look | `Like(look)` |
| Variants | `Pressed`, `Hovered`, `Focused`, `Disabled`, `Selected`, `Dark`, `Narrow`, `Roomy` |

- **In order, later wins.** `Like(card)` brings in every trait of `card`, and a
  trait after it replaces the same trait from it.
- **A variant holds traits** that apply while its condition holds. One inside
  another needs both.
- **The same trait twice in one written list is an error.** `Like` is the way to
  build on a look.
- **A look is data.** It can be a `const`, the result of a function, or part of a
  state. A look that depends on a value is a function: `fn tag(paint: Paint)`.
- **The layer picks the variants.** Pressed, hovered and narrow never ask the
  program.

**Paints.** `Paper`, `Panel`, `Well`, `Accent`, `Alert`, `Ink` and `Soft` are
roles. A `Theme` record, given to `screen.run`, values each for light and dark, and
`standard_theme().copy(accent: ...)` changes a few. A
program's own color is `Tint(light: 0x1F5FBF, dark: 0x8AB4F8)`, always both.
`Blend(from:, end:, turn:)` runs one paint into another.

**Sizes.** Gaps, padding and letter sizes are named steps, `Small` or `Large`,
valued by the theme. Corners, edges, widths and heights are points. `Exactly(12)` gives points, the system's unit that is the
same on coarse and fine screens. Letters always grow with the person's setting.

**One thing is passed down.** Words with no `Inked` take whichever of the theme's
inks stands out most from the fill behind them. Everything else an element shows
comes from its own look or the theme.

## Room

| Need | Answer |
|---|---|
| One after another | `Row` and `Column`, with a gap, an alignment, and `Share` of spare room |
| Wrapping | `Row(wrap: true)` |
| Lines in both directions | `Grid(columns: [Fit, Share(1), Exactly(80)])` |
| Overlap | `Stack`: later children lie on top, each placed by its alignment |
| A corner, the window's edge, beside something | `Placed`, `Pinned` and `Popup`, in the [places design](../places/places-design.md) |
| Above everything | `Sheet`, `Menu`, `Popup` and `Hint`, which the layer draws over the page. There are no depth numbers |
| Scrolling | `Scroll`. `Stick(Top)` holds a child at the edge while its parent is in sight |
| Two arrangements | Both written, each `Hidden` in the other's variant |

`Start` and `End` stand for left and right, so right-to-left writing needs no
change. Android added them later [R1]. Rows, columns and grids are what browsers
and native engines such as Yoga and Taffy both lay out [R2][R3].

**By the room it gets.** `Narrow` holds when the element's frame is under 600
points wide, and `Roomy` from 840, the breaks Android uses for windows [R4]. A
theme can move them. The frame is the nearest `Page`, `Sheet`, `Scroll`, grid
cell or element with a `Width` above it: something whose width does not depend on
what is inside. So a card looks right in a narrow column of a wide window. CSS
asked the window first and added questions to the container later [R5].

A grid's cell is as wide as its column. `Fit` has no width of its own, so there the
grid's counts.

No view reads a size. A hidden line is not laid out, read aloud or found by a
test. A mock screen has a width, `system.Screen.mock(steps:, width: 400)`,
and the step `Slide(label:, value:)` moves a `Slider`.

## Elements

The standard library declares the elements, and a program builds its views from
them: `Words`, `Readout`, `Button`, `Tile`, `Toggle`, `Field`, `Slider`,
`Picture`, `Row`, `Column`, `Grid`, `Stack`, `Scroll`, `Page`, `Sheet`, `Menu` and
`Hint`. A `Tile` is a button with contents of its own. Each has a look from the
theme, used when none is given. `tone: Strong` picks another of the theme's.

Whatever is pressed, typed in or pictured has a required `label`. Assistive
technology reads the same tree, in the shape AccessKit takes [R6], and tests find
elements by it. `Page(title:, back:)` holds the action a back button, key or swipe
sends, so pages are state and a `match`, as Android's navigation became [R7].

**Mixed words.** `Prose([Plain("Read "), Styled("this", look: strong), Link("the
terms", press: open_terms())])` is one paragraph that wraps as one. A box where a
person writes styled text is a later element.

## Words stay readable

- **Contrast.** The checker works out every variant of a look written in the
  code, in light and dark. Where it sets both ink and fill, words need 4.5 to 1,
  and large words 3 to 1 [R8]. Colors are data, so a mock screen checks the
  rest with nothing drawn: every screen a test reaches, with the fill that
  really lies behind each word. Both ends of a `Blend` are checked.
- **Over a picture or a blur** nothing can be worked out. The check asks for a
  `Fill` between, or lists the words as not proved.
- **Size.** A `Height` on something that holds words is a least height, so larger
  letters are never cut off.
- **Focus.** What can be pressed shows the theme's ring when it has the keyboard,
  unless its look has a `Focused` variant.

## Fonts and pictures

```
import brand from file "fonts/Brand.ttf"
import logo from file "art/logo.png"
```

`from file` packs a file beside the code into the program and names it. A missing
file, or a kind the tool does not know, fails the build. `Face(brand)` uses the
font, and `Picture(label: "Logo", from: Packed(logo))` the picture.
`from: At(address)` names one on the network. The layer fetches it only through a
`system.Network` handed to `screen.run`, so `main` still lists all a program can reach.

## Phases

Phase 3 checks traits, variants and `from file`, hides what is `Hidden` on a
mock screen, and runs the contrast checks. Phase 4 draws every trait and
element in the first layer, with themes, fonts and pictures. Phase 10 brings the
same looks to the other layers.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Form | A list of traits, as data | Style sheets with selectors | A rule far away changes an element, and nothing can check it |
| | | A record with a field for each trait | Records have no fields left out, and a variant is a part of a look |
| | | A function from pressed, hovered and width to a look | The layer would have to ask the program at each hover |
| Passing down | Only the ink that stands out | Color, font and size, as CSS does | The theme sets type everywhere. A look then says all the rest |
| Width | The frame's | The window's | A view used in a narrow column must not think it is wide |
| | | A view that reads its size | The layer would wait for the program while laying out |
| Two arrangements | Both written, one hidden | The window's width as a view's input | Resizing asks the program nothing. The cost: both are worked out |
| Own colors | A light and dark pair | One color | Dark cannot be forgotten |
| Depth | `Sheet`, `Menu`, `Popup`, `Hint` | Numbers | Numbers from different files fight each other |
| Fonts and pictures | Packed by `import ... from file` | A path read while running | The build proves the file is there, and the view needs no `system.Files` |

## Open Questions & Future Decisions

### Deferred
1. Breaks other than `Narrow` and `Roomy` on one element.
2. Looks for the parts inside a standard element, such as a slider's knob.
3. Print-like text: columns, hyphens, words that run round a shape.
4. A least size for what is pressed, set by each system.

## References

- R1: https://android-developers.googleblog.com/2013/03/native-rtl-support-in-android-42.html
- R2: https://www.yogalayout.dev/docs/about-yoga
- R3: https://github.com/DioxusLabs/taffy
- R4: https://developer.android.com/develop/adaptive-apps/guides/use-window-size-classes
- R5: https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries
- R6: https://github.com/AccessKit/accesskit
- R7: https://android-developers.googleblog.com/2025/05/announcing-jetpack-navigation-3-for-compose.html
- R8: https://www.w3.org/WAI/WCAG21/Understanding/contrast-minimum
