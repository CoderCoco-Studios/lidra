---
title: Elements
summary: A catalogue of every element in the standard library, with its signature, each input, what a test reads from it, and an example.
---

An element is a view that the standard library declares. Every screen is built from the elements on this page, used directly or wrapped in [views](views.md) of your own. There are no other building blocks: a program cannot reach below them to HTML or a widget toolkit, which is why the same views run in every [place](overview.md#one-description-several-places).

The names are in scope in every file, with no import. `lidra guide Button` prints the signature of one element.

## Summary

| Kind | Elements |
| --- | --- |
| Words | [`Words`](#words), [`Readout`](#readout), [`Prose`](#prose), [`Progress`](#progress) |
| Press | [`Button`](#button), [`Toggle`](#toggle), [`Tile`](#tile), [`Menu`](#menu), [`Shortcut`](#shortcut) |
| Type and set | [`Field`](#field), [`Slider`](#slider), [`Choice`](#choice), [`DayField`](#dayfield) |
| Hold others | [`Page`](#page), [`Column`](#column), [`Row`](#row), [`Grid`](#grid), [`Stack`](#stack), [`Scroll`](#scroll), [`Feed`](#feed), [`Tabs`](#tabs) |
| Lie over the page | [`Sheet`](#sheet), [`Popup`](#popup), [`Hint`](#hint), and the open list of a [`Menu`](#menu) |
| Pictures and sound | [`Picture`](#picture), [`Drawing`](#drawing), [`Video`](#video), [`Sound`](#sound) |
| Files and dragging | [`Picker`](#picker), [`Landing`](#landing), [`Drag`](#drag) |

## Rules for every element

**Named values.** An element with one required input takes it bare, `Words("Hello")`. With more, each value is named: `Button(label: "Add", press: add())`. A value may be left out where its input has a default, shown after `=` in the signature.

**Labels.** Whatever is pressed, typed in or pictured has a required `label`. Assistive technology reads it, and a test finds the element by it. An element that already shows words, such as a `Button`, shows its label. Others, such as a `Picture`, show nothing of it and are still found by it.

**Looks.** Every element but `Shortcut` and `Sound` takes `look: List<Trait> = []`, which says how it is painted and how much room it takes. With no look an element has the theme's look for its kind. The tables below leave `look` out. See [Looks](looks.md).

**Children.** An element whose last input is `inside: View` holds other views. They are written in a block after it, never inside the parentheses, and empty parentheses are left out: `Column { ... }`.

**Actions.** An input of type `Action` takes an action written with its values, `press: add("Milk")`. An input that is a function, such as `change: fn(Text) -> Action`, takes an action's name or a function value. See [Actions as inputs](views.md#actions-as-inputs).

**What a test reads.** `read()` gives one line for most elements. Each entry below says which.

## Words

### Words

```lidra
view Words(words: Text, tone: Tone = Plain, look: List<Trait> = [])
```

Shows a piece of text. It wraps to the room it has.

| Input | Meaning |
| --- | --- |
| `words` | The text |
| `tone` | `Plain`, `Strong`, `Quiet` or `Danger`. A page draws `Strong` in bold letters, `Quiet` in the theme's `Soft` ink and `Danger` in `Alert` |

Reads as its words.

```lidra
      Words("Plain words")
      Words("Strong words", tone: Strong)
      Words("Quiet words", tone: Quiet)
      Words("Danger words", tone: Danger)
```

### Readout

```lidra
view Readout(label: Text, words: Text, look: List<Trait> = [])
```

Shows a value with the name of what it is, such as a total or a status.

| Input | Meaning |
| --- | --- |
| `label` | What the value is |
| `words` | The value, as text |

Reads as `label: words`, and as `label:` when the words are empty. A test of a counter looks for `"Count: 1"`.

```lidra
      Readout(label: "Total", words: "42")
```

### Prose

```lidra
view Prose(parts: List<Wording>, look: List<Trait> = [])
```

Shows one paragraph of mixed words that wraps as one.

```lidra
type Wording = Plain(words: Text) | Styled(words: Text, look: List<Trait>) | Link(words: Text, press: Action)
```

| Part | Meaning |
| --- | --- |
| `Plain(words)` | Words in the paragraph's own look |
| `Styled(words:, look:)` | Words with a look of their own |
| `Link(words:, press:)` | Words that send an action when pressed |

Reads as all its words joined into one line, followed by a line for each `Link`, which the step `Press` can press.

```lidra
      Prose([
        Plain("Read "),
        Styled(words: "all of", look: [Weight(Bold)]),
        Plain(" "),
        Link(words: "the terms", press: open_terms()),
        Plain(" first."),
      ])
```

### Progress

```lidra
view Progress(label: Text, part: Option<Decimal> = None, look: List<Trait> = [])
```

Shows how far something is.

| Input | Meaning |
| --- | --- |
| `label` | What is going on |
| `part` | How much is done, from 0 to 1. `None` shows that work is going on with no known end |

Reads as `label: 40%` with a part, and as the label alone without.

```lidra
      Progress(label: "Uploading", part: Some(0.4))
      Progress(label: "Waiting")
```

The four elements above, drawn in a terminal:

```console
$ lidra draw texts.lid --rows 11 --columns 60
  Words

  Plain words
  Strong words
  Quiet words
  ! Danger words
  Total: 42
  Read all of the terms first.
  Uploading ━━━━━━━━━━━━━━━━──────────────────────── 40%
  ⠋ Waiting
```

## Press

### Button

```lidra
view Button(label: Text, press: Action, tone: Tone = Plain, copies: Option<Text> = None, look: List<Trait> = [])
```

Sends an action when pressed.

| Input | Meaning |
| --- | --- |
| `label` | The words on the button |
| `press` | The action to send |
| `tone` | `Plain` is filled with the theme's `Panel`, `Strong` with `Accent`, `Danger` with `Alert`. `Quiet` has no fill, and a page underlines it |
| `copies` | Text to put on the clipboard at the press |

Reads as its label. The step `Press("Add")` presses it.

`copies` is the only way to the clipboard. Systems allow writing to it at a press, and reading it is not offered because a clipboard holds passwords. Pasting into a field is the field's own work.

```lidra
      Button(label: "More", press: more())
      Button(label: "Save", press: more(), tone: Strong)
      Button(label: "Skip", press: more(), tone: Quiet)
      Button(label: "Delete", press: more(), tone: Danger)
      Button(
        label: "Copy the count",
        press: more(),
        copies: Some("{controls.count}"),
      )
```

### Toggle

```lidra
view Toggle(label: Text, on: Bool, press: Action, look: List<Trait> = [])
```

Shows something that is on or off, and sends an action when pressed.

| Input | Meaning |
| --- | --- |
| `label` | What is switched |
| `on` | Whether it is on now |
| `press` | The action to send. The toggle does not flip by itself: the action changes the state that `on` shows |

Reads as `label: on` or `label: off`. While it is on, the `Selected` variant of its look holds.

```lidra
      Toggle(label: "Loud", on: controls.loud, press: switch())
```

### Tile

```lidra
view Tile(label: Text, press: Action, selected: Option<Bool> = None, look: List<Trait> = [], inside: View)
```

A button with contents of its own: a card, a row of a list, an item of a menu.

| Input | Meaning |
| --- | --- |
| `label` | What a screen reader says in place of the contents |
| `press` | The action to send |
| `selected` | `Some(true)` or `Some(false)` for a tile that is one of a choice. `None` for a plain button |
| `inside` | What the tile shows |

Reads as its label in place of what is inside it, with `: on` or `: off` where `selected` is given. While `selected` is `Some(true)`, the `Selected` variant of its look holds.

```lidra
      Tile(
        label: "Apple",
        press: choose("Apple"),
        selected: Some(controls.fruit == "Apple"),
      ) {
        Words("Apple", tone: Strong)
        Words("Crisp and sour", tone: Quiet)
      }
```

### Menu

```lidra
view Menu(label: Text, look: List<Trait> = [], list: List<Trait> = [], inside: View)
```

A button that opens a list below it, or above it where there is no room below. The list lies over the page and closes after a choice.

| Input | Meaning |
| --- | --- |
| `label` | The words on the button |
| `look` | The look of the button |
| `list` | The look of the box that opens. Without a `Fill` it has the theme's `Panel` |
| `inside` | The items, usually `Tile`s |

Reads as its label, then what is inside. A test presses an item without opening the menu first.

```lidra
      Menu(label: "Fruit: {controls.fruit}") {
        for name in ["Apple", "Pear", "Plum"] keyed name {
          Tile(label: name, press: choose(name)) {
            Words(name)
          }
        }
      }
```

Use `Menu` for a short list of actions. For one text out of several, [`Choice`](#choice) is drawn by each place in its own way. For anything else beside a button, use [`Popup`](#popup).

### Shortcut

```lidra
view Shortcut(label: Text, keys: List<Key>, press: Action)
```

A keyboard shortcut. It shows nothing and acts while its view is shown.

| Input | Meaning |
| --- | --- |
| `label` | What the shortcut does. A place can list every shortcut by it |
| `keys` | The keys held together, such as `[CommandKey, Character("s")]` |
| `press` | The action to send |

`CommandKey` stands for the key a system uses for shortcuts: Command on a Mac, Control elsewhere. `read()` gives nothing for a shortcut, and the step `Press("Save")` presses it by its label. A terminal lists shortcuts on its last row.

```lidra
          Shortcut(
            label: "Save",
            keys: [CommandKey, Character("s")],
            press: saved(),
          )
```

[Drag, files and keys](input.md) lists every `Key` and what a terminal can tell apart.

## Type and set

### Field

```lidra
view Field(label: Text, text: Text, change: Option<fn(Text) -> Action> = None, done: Option<fn(Text) -> Action> = None, enter: Option<Action> = None, lines: Int = 1, offers: List<Text> = [], kind: Kind = Plain, look: List<Trait> = [])
```

A box to type in.

| Input | Meaning |
| --- | --- |
| `label` | What to type |
| `text` | The text the program holds for it |
| `change` | Given the new text at each letter |
| `done` | Given the text when the field is left after a change, or Enter is pressed |
| `enter` | An action sent when Enter is pressed |
| `lines` | More than 1 makes a field for several lines |
| `offers` | Suggestions to pick from while typing |
| `kind` | `Plain`, `Email`, `Number`, `Phone`, `WebAddress` or `Secret`. Each place gives the keyboard or the field that fits. A `Secret` is one line and shows dots |

Reads as `label: text`, as `label:` when empty, and as `label: hidden` for a `Secret` that holds something. The steps `Type(into: "Name", text: "Ada")` and `Enter("Name")` type and press Enter.

A field owns the text being typed and its cursor. It reports with `change`, `done` or both, and takes the view's `text` only when the program has handled what it reported and gives something different. Use `done` alone when nothing else needs the half-typed text. Use `change` with a [state of the view](view-state.md) when a button beside the field uses it.

```lidra
      Field(label: "Name", text: controls.name, change: Some(named))
      Field(label: "Note", text: controls.note, done: Some(noted), lines: 3)
      Field(label: "Town", text: "", offers: ["Oslo", "Lima"])
```

[Tabs, choices, dates and fields](fields.md) covers the kinds of field in each place.

### Slider

```lidra
view Slider(label: Text, value: Decimal, most: Decimal, change: fn(Decimal) -> Action, least: Decimal = 0, look: List<Trait> = [])
```

Sets a number by sliding.

| Input | Meaning |
| --- | --- |
| `label` | What is set |
| `value` | The number the program holds |
| `least`, `most` | The ends of the slide. `least` is 0 unless given |
| `change` | Given the new number |

Reads as `label: value`. The step `Slide(label: "Volume", value: 7)` moves it, and fails the test for a value outside `least` and `most`. A slider owns its value while it is held.

```lidra
      Slider(label: "Volume", value: controls.volume, most: 10, change: turned)
```

The elements of the last two sections in a terminal:

```console
$ lidra draw controls.lid --rows 21 --columns 60
  Controls

  [ More ]
  [ Save ]
  [ Skip ]
  [ Delete ]
  [ Copy the count ]
  [ ] Loud
  Name
  ▸
  Note
  ›
  Town
  ›
  Volume ━━━━━━━━━━━━━●────────────────────────────── 3
  ● Apple
  ┃ Crisp and sour
  [ Fruit: Apple ▾ ]
  Count: 0
```

### Choice

```lidra
view Choice(label: Text, options: List<Text>, chosen: Text, change: fn(Text) -> Action, look: List<Trait> = [])
```

Picks one text out of a list. A page shows a drop-down, a phone its own picker, a terminal a menu.

| Input | Meaning |
| --- | --- |
| `label` | What is chosen |
| `options` | The texts to choose from |
| `chosen` | The one chosen now. It must be one of the options, or the program stops with a bug that names the label and the options |
| `change` | Given the option that was picked |

Reads as `label: chosen`. The step `Pick(label: "Repeat", option: "Daily")` chooses.

### DayField

```lidra
view DayField(label: Text, day: Option<Date>, change: fn(Date) -> Action, look: List<Trait> = [])
```

Picks a day. A page shows the browser's date field, a phone its calendar, and in a terminal you type the day.

| Input | Meaning |
| --- | --- |
| `label` | What the day is |
| `day` | The day chosen, or `None` while there is none |
| `change` | Given the `Date` that was picked |

Reads as `label: 2026-12-26`, and as `label:` with no day. A test types the day: `Type(into: "Due", text: "2026-12-26")`.

```lidra
          Choice(
            label: "Repeat",
            options: ["Never", "Daily"],
            chosen: more.repeat,
            change: repeats,
          )
          DayField(label: "Due", day: more.due, change: falls)
          Field(
            label: "Password",
            text: more.secret,
            change: Some(typed),
            kind: Secret,
          )
```

A test chooses with `Pick`, and types a day with `Type`:

```lidra
test doing [
  Pick(label: "Repeat", option: "Daily"),
  Type(into: "Due", text: "2026-12-26"),
  Type(into: "Password", text: "pear"),
  Press("Save"),
] shows ["Repeat: Daily", "Due: 2026-12-26", "Password: hidden", "Saved"]
```

[Tabs, choices, dates and fields](fields.md) covers `Tabs`, `Choice`, `DayField` and field kinds in depth.

## Hold others

[Layout](layout.md) explains how these share room. This section gives their inputs.

### Page

```lidra
view Page(title: Text, back: Option<Action> = None, address: Option<Text> = None, look: List<Trait> = [], inside: View)
```

A screenful. An app's front view usually has one `Page` at its top, and shows another by a `match` on its state.

| Input | Meaning |
| --- | --- |
| `title` | The page's name. A window shows it in its title bar |
| `back` | The action for a back button, key or swipe. The step `Back` sends it |
| `address` | An address for this page that can be shared. `opened:` of `screen.run` turns one back into an action |
| `inside` | What the page shows, laid out as a column with a gap between its lines |

Reads as its title. With no look, a page is filled with the theme's `Paper` and pads its contents. In a terminal a `Page` takes the whole window, and an app with no `Page` uses only the rows it needs.

[Pages, back and addresses](overview.md#pages-back-and-addresses) has an example with `back` and `address`.

### Column

```lidra
view Column(gap: Measure = Exactly(0), align: Align = Start, wrap: Bool = false, look: List<Trait> = [], inside: View)
```

Puts what it holds one under another.

| Input | Meaning |
| --- | --- |
| `gap` | The room between two children: `Tiny`, `Small`, `Medium`, `Large`, `Huge` or `Exactly(points)` |
| `align` | Where children stand across the column: `Start`, `Middle`, `End` or `Stretch` |
| `wrap` | Whether children that do not fit go on into a next column |

Reads as nothing itself. Its children are read in order.

### Row

```lidra
view Row(gap: Measure = Exactly(0), align: Align = Start, wrap: Bool = false, look: List<Trait> = [], inside: View)
```

Puts what it holds side by side. The inputs are those of `Column`, with `align` saying where children stand up and down the row, and `wrap: true` letting them flow onto a next line.

```lidra
      Row(gap: Small, align: Middle) {
        Words("Row:")
        Button(label: "One", press: ask())
        Button(label: "Two", press: ask())
      }
```

### Grid

```lidra
view Grid(columns: List<Columns>, gap: Measure = Exactly(0), align: Align = Start, look: List<Trait> = [], inside: View)
```

Lines its children up in columns. The children fill the grid in order, a row at a time.

```lidra
type Columns = Fit | Share(parts: Decimal) | Exactly(points: Decimal)
```

| Input | Meaning |
| --- | --- |
| `columns` | One entry for each column: `Fit` is as wide as its widest cell, `Exactly(80)` is 80 points, and `Share(1)` takes a part of the room that is left |
| `gap` | The room between cells, both ways |
| `align` | Where each child stands across its cell |

```lidra
      Grid(columns: [Fit, Share(1), Exactly(80)], gap: Small) {
        Words("Tea")
        Words("Green, loose")
        Words("4.50")
        Words("Coffee")
        Words("Beans, dark")
        Words("7.20")
      }
```

### Stack

```lidra
view Stack(align: Align = Start, look: List<Trait> = [], inside: View)
```

Puts its children on top of each other. The last one written is on top.

| Input | Meaning |
| --- | --- |
| `align` | Where each child stands in the stack, both ways. A child with `Placed` in its look stands where that says |

```lidra
      Stack(look: [Width(240), Height(60), Fill(Panel)]) {
        Words("Under")
        Words("New", look: [Placed(across: End, down: Start)])
      }
```

### Scroll

```lidra
view Scroll(along: Along = Down, label: Option<Text> = None, look: List<Trait> = [], inside: View)
```

A part of the page that scrolls by itself.

| Input | Meaning |
| --- | --- |
| `along` | `Down`, `Across` or `Both` |
| `label` | A name for it, which a screen reader gives. A look that follows the scroll with `Tied` names it by this label |

Reads as its label if it has one, then its children. A scroll owns its position. Give it a `Height` (or a `Width`, for `Across`) so that it has an edge to scroll in.

```lidra
      Scroll(label: Some("Log"), look: [Height(60)]) {
        for line in ["first", "second", "third", "fourth", "fifth"] keyed line {
          Words(line)
        }
      }
```

:::planned
Very long lists that build only the rows in sight are designed as `Scroll(count:, seen:)` and are not in Lidra 0.2.0. A `Scroll` builds every row it is given.
:::

### Feed

```lidra
view Feed(label: Text, look: List<Trait> = [], inside: View)
```

A chat or a log: a scrolling list that follows its newest line. When the person has scrolled back, it stays where they are reading and offers a way to the newest.

| Input | Meaning |
| --- | --- |
| `label` | What the feed is |
| `inside` | Its lines, oldest first |

Reads as its label, then its lines. A feed owns its position. With `Share(1)` in its look it takes the room that is left in its column, which suits a chat with a field under it.

```lidra
      Feed(label: "Chat") {
        Words("Hello")
        Words("Hello to you")
      }
```

### Tabs

```lidra
view Tabs(tabs: List<Tab>, look: List<Trait> = [], inside: View)
```

A bar of tabs with the contents of the chosen one.

```lidra
type Tab = Tab(label: Text, selected: Bool, press: Action) | Pictured(label: Text, selected: Bool, press: Action, picture: Source)
```

| Input | Meaning |
| --- | --- |
| `tabs` | The tabs. Exactly one is `selected`, or the program stops with a bug that lists them |
| `inside` | What the chosen tab shows, usually picked by a `match` on the same state |

Reads as a line for each tab, `label: chosen` for the selected one, then the contents. `Press("Settings")` presses a tab. A page puts the bar at the top, or down the side where there is room. A phone puts it at the bottom.

```lidra
    Tabs(tabs: [
      Tab(label: "Tasks", selected: more.place == Tasks, press: go(Tasks)),
      Tab(
        label: "Settings",
        selected: more.place == Settings,
        press: go(Settings),
      ),
    ]) {
      match more.place {
        Tasks => Column(gap: Small) {
```

## Lie over the page

These four are drawn over everything else. There are no depth numbers in Lidra: what lies on top is decided by which element it is, and inside a `Stack` by the order written.

### Sheet

```lidra
view Sheet(title: Text, close: Option<Action> = None, look: List<Trait> = [], inside: View)
```

A panel over the page that must be answered or closed: a question, a form, a detail.

| Input | Meaning |
| --- | --- |
| `title` | Its heading |
| `close` | The action for closing it. The step `Back` and the Escape key send it |
| `inside` | What it shows |

Reads as its title, then its contents. Whether a sheet is shown is your own state: write it inside an `if`.

```lidra
      if holders.asking {
        Sheet(title: "Delete everything?", close: Some(answer())) {
          Button(label: "Keep it", press: answer())
        }
      }
```

### Popup

```lidra
view Popup(shows: View, open: Bool, close: Action, side: Side = Bottom, align: Align = Start, look: List<Trait> = [], inside: View)
```

Shows a view beside whatever is in its block, over the page. Use it for a date picker, suggestions under a field, or any box of your own beside a button.

| Input | Meaning |
| --- | --- |
| `shows` | A use of a view, such as `Days(holders.day)` |
| `open` | Whether it is shown now. While it is not, nothing of it exists: no words to read and nothing to press |
| `close` | The action for a press outside it and for Escape |
| `side` | `Top`, `Bottom`, `Start` or `End` of the block. If there is no room there and more on the opposite side, it goes there |
| `align` | Which ends line up. `Stretch` makes it at least as wide as what it is beside |
| `look` | Its box. Without a `Fill` it has the theme's `Panel` |
| `inside` | What it stands beside, which is always shown |

```lidra
      Popup(shows: Days(holders.day), open: holders.picking, close: hide()) {
        Button(label: "Day: {holders.day}", press: show())
      }
```

- The program opens it. `open` is your own state, so an action can close it and a test can see it.
- It follows its block when the page scrolls.
- A press on the block is not a press outside, so a button that opens and closes works.
- With a popup in a popup, one press outside closes one.
- The keyboard stays where it was. The next Tab goes into the popup.

In a test, the contents can be read and pressed once the popup is open:

```lidra
test doing [Press("Day: Monday")] shows ["Monday: on", "Tuesday: off"]
test doing [Press("Day: Monday"), Press("Tuesday")] shows ["Day: Tuesday"]
```

:::why
A `Menu` opens and closes by itself. A date picker has to close when a day is chosen, which only the program knows, so a popup's `open` is the program's state.
:::

### Hint

```lidra
view Hint(words: Text, look: List<Trait> = [], inside: View)
```

Explains what is in its block. A page shows the words beside the block while the pointer or the keyboard is on it.

| Input | Meaning |
| --- | --- |
| `words` | The explanation |
| `inside` | What is explained |

Reads as its contents, then its words.

```lidra
      Hint(words: "Asks before anything is deleted.") {
        Button(label: "Delete all", press: ask(), tone: Danger)
      }
```

The holders of this page, drawn in a terminal with nothing open:

```console
$ lidra draw holders.lid --rows 24 --columns 60
  Holders

  Row: [ One ] [ Two ]

  Tea    Green, loose                           4.50
  Coffee Beans, dark                            7.20

  Under                      New




  first                                                  ┃
  second                                                 ┃
  third                                                  ┃
  fourth                                                 │

  Hello
  Hello to you

  [ Day: Monday ]

  [ Delete all ]
```

## Pictures and sound

### Picture

```lidra
view Picture(label: Text, from: Source, look: List<Trait> = [])
```

Shows a picture.

```lidra
type Source = Packed(file: PackedFile) | At(address: Text)
```

| Input | Meaning |
| --- | --- |
| `label` | What the picture shows, for someone who cannot see it |
| `from` | `Packed(name)` for a file packed into the program, or `At(address)` for one on the network |

Reads as its label.

`import leaf from file "leaf.png"` packs a file that lies beside the code into the program and names it. A missing file fails the build, and the view needs no `system.Files` access. A picture named with `At` is fetched only through the `system.Network` given to `screen.run` as `net:`, so `main` still lists everything the program can reach. With no `net`, nothing is fetched.

```lidra
import leaf from file "leaf.png"
```

```lidra
          Picture(
            label: "A leaf",
            from: Packed(leaf),
            look: [Width(120), Height(48)],
          )
```

### Drawing

```lidra
view Drawing(label: Text, draw: fn(Size) -> List<Shape>, frame: Option<fn(Tick) -> Action> = None, look: List<Trait> = [])
```

Shows shapes that a function works out from the room it is given: a chart, a diagram, a game.

| Input | Meaning |
| --- | --- |
| `label` | What the drawing shows |
| `draw` | Given the `Size` of the drawing in points, gives its shapes |
| `frame` | Given a `Tick` for every frame, with the time passed and the keys held. For games |

Reads as its label, then a line for each `Part` or `Spot` among its shapes.

```lidra
fn sign(room: Size) -> List<Shape> {
  [
    Painted(
      look: [Fill(Accent)],
      shapes: [Box(left: 0, top: 0, wide: room.wide, tall: room.tall)],
    ),
    Part(label: "Sun", shapes: [Oval(left: 10, top: 10, wide: 30, tall: 30)]),
  ]
}
```

```lidra
          Drawing(label: "Sign", draw: sign, look: [Width(120), Height(50)])
```

[Drawing, charts and games](drawing.md) covers every shape.

### Video

```lidra
view Video(label: Text, from: Source, playing: Bool, at: Duration, volume: Decimal, captions: Option<Captions>, tell: fn(Played) -> Action, controls: Controls = Ours, look: List<Trait> = [])
```

Plays a film with the device's own player. The view says what should be happening, and the player reports what does.

| Input | Meaning |
| --- | --- |
| `label` | What the film is |
| `from` | Where it is: `Packed` or `At` |
| `playing` | Whether it should be playing |
| `at` | Where in the film it should be |
| `volume` | How loud, from 0 to 1 |
| `captions` | `Some(Captions(from:, language:))` or `None`. It has no default, so captions are never forgotten by accident |
| `tell` | Given each `Played` event: `Ready`, `Started`, `Stopped`, `Reached`, `Waiting`, `Ended`, `Failed` |
| `controls` | `Ours` for controls built from your own elements, `Standard` for the player's |

Reads as `label: playing` or `label: stopped`. The step `Tell(label: "Rain", event: Started)` stands in for the player in a test.

```lidra
      Video(
        label: "Rain",
        from: At("https://films.example.com/rain.mp4"),
        playing: media.playing,
        at: media.at,
        volume: 1,
        captions: None,
        tell: heard,
      )
```

### Sound

```lidra
view Sound(from: Source, playing: Bool, volume: Decimal = 1, again: Bool = false, tell: Option<fn(Played) -> Action> = None)
```

Plays a sound. It shows nothing and takes no look.

| Input | Meaning |
| --- | --- |
| `from` | Where the sound is |
| `playing` | Whether it should be playing |
| `volume` | How loud, from 0 to 1 |
| `again` | Whether it starts over when it ends |
| `tell` | Given each `Played` event |

Reads as nothing.

```lidra
      Sound(
        from: At("https://films.example.com/rain.mp3"),
        playing: media.playing,
      )
```

`Video` and `Sound` are substance that a terminal, a phone and a native window lack, as `lidra check` says for this file:

```console
$ lidra check media.lid
OK: 1 app, 1 function, 2 actions, 1 view, 2 tests (2 run)
Layers: page yes. terminal no: Video (media.lid:24), Sound (media.lid:33). window yes. phone no: Video (media.lid:24), Sound (media.lid:33). native window no: Video (media.lid:24), Sound (media.lid:33).
native: yes. page: yes. wasm: no, it has a Screen and 1 more. phone: no, it does not list phone (media.lid:1).
```

[Video and sound](media.md) covers both in depth.

## Files and dragging

### Picker

```lidra
view Picker(label: Text, given: fn(List<Given>) -> Action, tone: Tone = Plain, look: List<Trait> = [])
```

A button that opens the system's file chooser.

```lidra
type Given {
  name: Text
  kind: Text
  bytes: Bytes
}
```

| Input | Meaning |
| --- | --- |
| `label` | The words on the button |
| `given` | Given the files the person picked, each with its name, a kind such as `image/png`, and its bytes |
| `tone` | As for a `Button` |

Reads as its label. The program needs no `system.Files` access: the person handed over those files and no others. The step `Give(label:, files:)` hands files over in a test.

### Landing

```lidra
view Landing(label: Text, given: Option<fn(List<Given>) -> Action> = None, look: List<Trait> = [], inside: View)
```

A place to drop things on.

| Input | Meaning |
| --- | --- |
| `label` | The name of the place. A `Drop` names it in `onto` |
| `given` | Given the files a person drops or pastes here. With `None`, the landing only takes what a `Drag` lets go over it |
| `inside` | What it shows |

Reads as its label, then its contents.

### Drag

```lidra
view Drag(label: Text, along: Along, drop: fn(Drop) -> Action, look: List<Trait> = [], inside: View)
```

Something that can be dragged. It follows the finger or the pointer by itself, and the program hears once, when it is let go.

| Input | Meaning |
| --- | --- |
| `label` | What is dragged |
| `along` | `Across`, `Down` or `Both` |
| `drop` | Given a `Drop`: how far it moved, how fast, and the label of the `Landing` it was let go over, if any |
| `inside` | What it shows |

Reads as its label, then its contents. The step `LetGo(label:, across:, down:, onto:)` drops it in a test.

```lidra
          Picker(label: "Add a file", given: got)
          Landing(label: "Drop files here", given: Some(got)) {
            Words("Drop files here")
          }
          Drag(label: "Handle", along: Across, drop: dropped) {
            Words("Drag me")
          }
```

```lidra
test doing [Give(
  label: "Add a file",
  files: [Given(name: "a.txt", kind: "text/plain", bytes: "hi".bytes)],
)] shows ["1 files"]
test doing [LetGo(
  label: "Handle",
  across: 40,
  down: 0,
  onto: None,
)] shows ["Moved 40 across"]
```

`Picker`, `Drag` and a `Landing` with `given` are substance that a phone and a native window lack. [Drag, files and keys](input.md) covers them in depth.

## Views that are not in the standard library

A view drawn by JavaScript, declared with `import view`, is used like an element and takes a `label` and a `look`. Packages share such views, a camera among them. See [Views drawn by JavaScript](javascript-views.md) and [Views from a package](package-views.md).

## What each place draws

| Element | Page and window | Terminal |
| --- | --- | --- |
| `Button` | A button | `[ Add ]` |
| `Toggle` | A switch | `[ ] Loud` |
| `Field` | A text box | Its label, and a line to type on |
| `Slider` | A slider | A bar with a knob and the value |
| `Progress` | A bar | A bar with a percentage, or a spinner |
| `Menu`, `Choice` | A drop-down | `[ Fruit ▾ ]`, opening a list |
| `Picture` | The picture | A PNG or JPEG packed into the program in colored blocks, its label otherwise |
| `Sheet`, `Popup` | A box over the page | A box over the rest, closed by Escape |

The system's own controls on a [phone](../platforms/android.md) and in a [native window](../platforms/native-window.md) draw each element as that system does.

## See also

- Next: [Layout](layout.md)
- [Looks](looks.md)
- [Tabs, choices, dates and fields](fields.md)
- [Drag, files and keys](input.md)
- [Testing a screen](testing.md)
- [Terminal views](terminal-views.md)
