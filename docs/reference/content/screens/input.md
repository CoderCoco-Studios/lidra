---
title: Drag, files and keys
summary: Dragging with Drag and Landing, files a person drops, pastes or picks, the clipboard, keyboard shortcuts, and what the program learns about the pointer.
---

This page covers the ways a person acts on a screen besides pressing and typing: dragging an element, handing over files, using a keyboard shortcut and moving the pointer. In each case the place that draws the screen does the fast part by itself, and the program hears once, with an action.

| Need | Use |
| --- | --- |
| Drag something | [`Drag`](#dragging), with `Landing` for where it may go |
| Take files a person drops or pastes | [`Landing(given: ...)`](#files) |
| Let a person choose files | [`Picker`](#files) |
| Copy text to the clipboard | [`Button(copies: ...)`](#the-clipboard) |
| A keyboard shortcut | [`Shortcut`](#keys) |
| Keys held in a game | The `Tick` of a [`Drawing`](drawing.md#frame-by-frame) |
| React to the pointer being over something | The `Hovered` variant of a [look](looks.md#states-and-conditions) |

## Dragging

```lidra
view Drag(label: Text, along: Along, drop: fn(Drop) -> Action, look: List<Trait> = [], inside: View)
view Landing(label: Text, given: Option<fn(List<Given>) -> Action> = None, look: List<Trait> = [], inside: View)

type Along = Across | Down | Both
type Drop {
  across: Decimal
  down: Decimal
  speed_across: Decimal
  speed_down: Decimal
  onto: Option<Text>
}
```

A `Drag` wraps what can be dragged. While it is held it follows the finger or the pointer, frame by frame, and the program is told nothing. When it is let go, the screen sends `drop` once, with a `Drop`:

| Field | Holds |
| --- | --- |
| `across`, `down` | How far it was moved from where it stood, in points |
| `speed_across`, `speed_down` | How fast it was going when let go, in points a second. Zero when it was held still first |
| `onto` | The label of the `Landing` it was let go over, or `None` |

The action decides where the thing belongs now. Then the element travels from where it was let go to its place in the new screen. If its look has `Moves`, it travels that way, and a spring takes over the speed of the hand. If the action fails or changes nothing, it goes back to where it was.

:::why
An action for each move of the finger would need an answer from the program for every frame. A slow program would make the drag stutter. Letting the place follow the finger and asking the program once, at the end, keeps the drag smooth and the logic in one action.
:::

The file `board.lid` moves cards between two columns. Each column is a `Landing`, and each card a `Drag`:

```lidra
action moved(card: Text, let_go: Drop)
  keeps one_place
{
  const onto = let_go.onto else return
  todo = todo.filter(fn(one) { one != card })
  done = done.filter(fn(one) { one != card })
  if onto == "Done" { done = done.add(card) } else { todo = todo.add(card) }
}

const card_look = [
  Fill(Panel),
  Pad(Small),
  Corner(8),
  Moves(Spring(bounce: 0.2)),
  Dragged([Shade(Lifted), Scale(1.05)]),
]

view Pile(name: Text, cards: List<Text>) {
  Landing(
    label: name,
    look: [Width(200), Pad(Small), Edge(paint: Soft, wide: 1)],
  ) {
    Column(gap: Small) {
      Words(name, tone: Strong)
      for card in cards keyed card {
        Drag(
          label: card,
          along: Both,
          drop: fn(let_go) { moved(card, let_go) },
          look: card_look,
        ) {
          Words(card)
        }
      }
    }
  }
}

view Front(board: Board) {
  Page(title: "Board") {
    Row(gap: Medium) {
      Pile(name: "To do", cards: board.todo)
      Pile(name: "Done", cards: board.done)
    }
  }
}
```

```console
$ lidra draw board.lid --rows 8 --columns 60
  Board

  ┌───────────────────────┐  ┌───────────────────────┐
  │ To do                 │  │ Done                  │
  │  Write                │  │  Plan                 │
  │  Test                 │  └───────────────────────┘
  └───────────────────────┘
```

- **`along`** limits the direction: `Across`, `Down` or `Both`.
- **`Landing`** is a place to let go over. Its label is what `Drop.onto` holds. While something is dragged over a landing, a page outlines it.
- **`Dragged(look)`** is a variant: its look holds while the element is held. `card_look` lifts and enlarges the card.
- **`Moves`** in the look makes the card travel to its new place after the drop. See [Motion](motion.md).
- **The label is required.** A screen reader says it, and a test finds the `Drag` by it.

`read()` gives the label of a `Drag` and of a `Landing` before what is inside, which is why each card appears twice here:

```lidra
test Front(Board()).read() == [
  "Board",
  "To do",
  "To do",
  "Write",
  "Write",
  "Test",
  "Test",
  "Done",
  "Done",
  "Plan",
  "Plan",
]
```

### Without a pointer

A pointer is never the only way to drag. On a page the keyboard can reach a `Drag`: the arrow keys move it ten points at a time in the directions it allows, Enter lets it go, and Escape puts it back. In a terminal, Enter picks it up, the arrows move it, and Enter lets it go.

### Sorting, swiping, pulling

One element covers the usual gestures:

| Gesture | How |
| --- | --- |
| Move between lists | A `Drag` in `Landing`s, as above. The action reads `onto` |
| Sort a list | A `Drag` along `Down` for each row. The action works out the new position from `down` and the height of a row |
| Swipe away | A `Drag` along `Across` whose action removes the item when it went far or fast enough. `Leaving` carries it on in the same direction |
| Reveal something while pulling | A look with `Tied(to: label, ...)`, which follows how far the `Drag` has been pulled |

The file `swipe.lid` removes a message that was swiped 120 points or thrown fast. A word behind each row fades in while the row is pulled:

```lidra
fn goes(let_go: Drop) -> Bool
  keeps far_enough
{
  let_go.across.size() >= 120 or let_go.speed_across.size() >= 800
}
```

```lidra
action swiped(message: Text, let_go: Drop) {
  if goes(let_go) {
    messages = messages.filter(fn(one) { one != message })
  }
}

const row_look = [
  Fill(Panel),
  Pad(Small),
  Moves(Spring(bounce: 0)),
  Leaving([Fade(0), Shift(across: 300, down: 0)]),
  Dragged([Shade(Lifted)]),
]

view Front(swipe: Swipe) {
  Page(title: "Messages") {
    Column(gap: Small) {
      for message in swipe.messages keyed message {
        Stack {
          Words(
            "Remove",
            look: [
              Placed(across: Start, down: Middle),
              Fade(0),
              Tied(to: message, from: 0, end: 120, look: [Fade(1)]),
            ],
          )
          Drag(
            label: message,
            along: Across,
            drop: fn(let_go) { swiped(message, let_go) },
            look: row_look,
          ) {
            Words(message)
          }
        }
      }
    }
  }
}
```

The decision is a plain function of the `Drop`, so it is tested without a screen. Speed never reaches a `doing` test: the step `LetGo` sends a drop with no speed.

### Testing a drag

The step `LetGo(label:, across:, down:, onto:)` sends the `drop` of the one `Drag` with that label a `Drop` with those values and a speed of zero:

```lidra
test one_place {
  const screen = system.Screen.mock(steps: [LetGo(
    label: "Write",
    across: 220,
    down: 0,
    onto: Some("Done"),
  )])
  screen.run(Front)
  screen.read() == [
    "Board",
    "To do",
    "To do",
    "Test",
    "Test",
    "Done",
    "Done",
    "Plan",
    "Plan",
    "Write",
    "Write",
  ]
}
test doing [LetGo(label: "Write", across: 30, down: 5, onto: None)] shows [
  "To do",
  "Write",
  "Test",
]
```

A test names the landing itself. If `onto` names a landing that is not on the screen, the test fails with "there is no landing here called Done".

## Files

A program with a screen does not need the `system.Files` access to take a file from a person. The person hands over that file and no other, and the program receives its bytes.

```lidra
view Picker(label: Text, given: fn(List<Given>) -> Action, tone: Tone = Plain, look: List<Trait> = [])

type Given {
  name: Text
  kind: Text
  bytes: Bytes
}
```

| Element | Takes files when |
| --- | --- |
| `Picker(label:, given:)` | The person presses it and chooses in the system's file chooser |
| `Landing(label:, given: Some(...))` | The person drops files on it, or pastes while it has the keyboard. With one such landing on the screen, a paste anywhere goes to it |

Both call `given` with a `List<Given>`. Each `Given` has the file's `name`, its `kind` as a media type such as `image/png` (`application/octet-stream` when the system does not know), and its `bytes`.

The file `inbox.lid` takes files both ways:

```lidra
action got(given: List<Given>)
  keeps only_given
{
  for file in given {
    files = files.add("{file.name} ({file.kind})")
    bytes += file.bytes.count
  }
}

action clear() {
  files = []
  bytes = 0
}

action help() { helped = not helped }

view Front(inbox: Inbox) {
  Page(title: "Inbox") {
    Column(gap: Medium) {
      Row(gap: Small) {
        Picker(label: "Add files", given: got, tone: Strong)
        Button(
          label: "Copy link",
          press: help(),
          copies: Some("https://inbox.example.com/list"),
        )
        Button(label: "Clear", press: clear(), tone: Quiet)
      }
      Landing(
        label: "Drop files here",
        given: Some(got),
        look: [Pad(Large), Edge(paint: Soft, wide: 1)],
      ) {
        Words("Drop files here, or paste them.")
      }
      for name in inbox.files keyed name { Words(name) }
      Words("{inbox.files.count} files, {inbox.bytes} bytes")
      if inbox.helped { Words("Ctrl+K clears the list.", tone: Quiet) }
    }
    Shortcut(
      label: "Clear the list",
      keys: [CommandKey, Character("k")],
      press: clear(),
    )
    Shortcut(label: "Help", keys: [Numbered(1)], press: help())
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
```

```console
$ lidra draw inbox.lid --rows 12 --columns 64
  Inbox

  [ Add files … ] [ Copy link ] [ Clear ]

  ┌─────────────────────────────────────┐
  │                                     │
  │   Drop files here, or paste them.   │
  │                                     │
  └─────────────────────────────────────┘

  0 files, 0 bytes
 Ctrl+K Clear the list   F1 Help
```

- A `Landing` with no `given` takes only what a `Drag` lets go over it. With `given` it also takes files.
- Files arrive whole, in memory. A page refuses a drop of more than 150 MB at once and tells the person.
- In a terminal, a `Picker` and a `Landing` with `given` open a list of files to choose from.
- What the program does with the bytes is ordinary code. See [Bytes](../library/bytes.md).

The step `Give(label:, files:)` hands files to the `Picker` or `Landing` with that label:

```lidra
test only_given: doing [Give(
  label: "Add files",
  files: [
    Given(name: "a.txt", kind: "text/plain", bytes: "hello".bytes),
    Given(name: "b.png", kind: "image/png", bytes: "12".bytes),
  ],
)] shows ["a.txt (text/plain)", "b.png (image/png)", "2 files, 7 bytes"]
test doing [
  Give(
    label: "Drop files here",
    files: [Given(name: "a.txt", kind: "text/plain", bytes: "hello".bytes)],
  ),
  Press("Clear"),
] shows ["0 files, 0 bytes"]
```

## The clipboard

`Button(copies: Some(text))` puts that text on the clipboard when the button is pressed, before the button's action runs. The press is the moment at which systems allow an app to write to the clipboard. `Copy link` in `inbox.lid` does this.

A program cannot read the clipboard. Pasting text into a `Field` is the field's own work, and pasted files go to a `Landing`. No element or function of the standard library gives a program what is on the clipboard (`LAYER-016`).

:::why
The clipboard often holds a password, and systems ask the person each time an app reads it. An app that takes what the person pastes into a field or onto a landing gets what the person meant to give, and nothing else.
:::

## Keys

```lidra
view Shortcut(label: Text, keys: List<Key>, press: Action)
```

A `Shortcut` shows nothing and acts while it is on the screen: pressing its keys together sends `press`. Because it is an element, a shortcut belongs to the view that shows it, and is gone when that view is.

`inbox.lid` has two:

```lidra
    Shortcut(
      label: "Clear the list",
      keys: [CommandKey, Character("k")],
      press: clear(),
    )
    Shortcut(label: "Help", keys: [Numbered(1)], press: help())
```

| Input | Meaning |
| --- | --- |
| `label` | What the shortcut does. A place can list its shortcuts by it, a terminal shows it in its bottom line, and the step `Press(label)` presses it |
| `keys` | The keys held together: any of the modifiers `ShiftKey`, `ControlKey`, `AltKey`, `CommandKey`, and one other key |
| `press` | The action to send |

The other key is a case of [`Key`](drawing.md#the-keys): a named key such as `Space`, `Escape` or `ArrowLeft`, `Character("k")` for the key that types that letter, written in lower case, or `Numbered(1)` for the function key F1.

- **`CommandKey` is the key a system uses for shortcuts**: Command on a Mac, Control elsewhere. Write `CommandKey` and the shortcut is right on both.
- **One letter does not interrupt typing.** A shortcut of a single character does not act while a field has the keyboard.
- **Two shortcuts shown at once may not have the same keys.** That is a bug that names both:

```console
$ lidra check same.lid
same.lid:17:1: this test stopped before it finished
  test doing [Press("More")] shows ["Count: 1"]
  ^
  core.lid:3569:37: the shortcuts More and Less have the same keys
  app Same: Count with two shortcuts.
```

- **Give a shortcut and a button different labels**, or `Press` in a test cannot tell which you mean: "2 things here called Clear can be pressed". Both send the same action anyway, so press the button.

### Keys in a terminal

A terminal cannot send every combination of keys. For an app that lists `terminal`, `lidra check` names each shortcut that some terminals cannot tell from another key, as it does for `CommandKey` with `k` here:

```console
$ lidra check inbox.lid
OK: 1 app, 1 function, 3 actions, 1 view, 3 tests (3 run)
Layers: page yes. terminal yes. window yes. phone no: Picker (inbox.lid:27), given (inbox.lid:35). native window no: Picker (inbox.lid:27), given (inbox.lid:35).
Some terminals cannot tell these keys from others: Clear the list (inbox.lid:46).
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (inbox.lid:1).
```

Control with `c` always closes an app in a terminal, so a shortcut may not take it there:

```console
$ lidra check keys.lid
keys.lid:10:5: Control and c always close an app in a terminal, so no Shortcut can have them there
      Shortcut(label: "More", keys: [ControlKey, Character("c")], press: more())
      ^
  app Keys: Count with two shortcuts.
```

Keys that a terminal uses itself, such as Tab, Enter and Escape, are listed on [Terminal views](terminal-views.md#keys).

### Back, and keys in a game

Two kinds of key need no `Shortcut`:

- **Back.** `Page(back: Some(close()))` and `Sheet(close: ...)` take the system's way of going back: the browser's back button, Alt+Left in a window, Escape in a terminal, the back gesture on a phone. See [Pages, back and addresses](overview.md#pages-back-and-addresses).
- **A game.** A `Drawing` with `frame` gets the keys held and pressed in every `Tick`. See [Frame by frame](drawing.md#frame-by-frame).

## The pointer

The program is not told where the pointer is, with one exception. What a pointer does reaches the program as the same actions that a finger or a key sends:

| The pointer | Reaches the program as |
| --- | --- |
| Presses an element | The element's `press` action |
| Is over an element | Nothing. The `Hovered` variant of the element's look holds, and a [`Hint`](elements.md#hint) shows its words |
| Holds an element down | Nothing. The `Pressed` variant holds |
| Drags a `Drag` | One `Drop`, when it is let go |
| Presses a `Spot` of a drawing | The spot's `press` action |
| Moves over a `Drawing` with `frame` | `pointer` in each `Tick`: where it is, in the drawing's points, or `None` when it is elsewhere |

Because hovering is a look and not an event, nothing important may depend on it: a phone and a terminal have no hover, and `lidra check` lists `Hovered` as finish they drop. Lidra 0.2.0 has no element for a pinch, a turn of two fingers or a long press.

## Where these work

| | `page`, `window` | `terminal` | `phone`, `native window` |
| --- | --- | --- | --- |
| `Drag` | Yes | Yes, with the keyboard | No |
| `Landing` taking a `Drag` | Yes | Yes | No, since there is no `Drag` |
| `Picker`, `Landing` with `given` | Yes | Yes, as a list of files | No |
| `Button(copies:)` | Yes | Yes | The press sends its action, and nothing is copied |
| `Shortcut` | Yes | Yes, for keys a terminal can send | In a `native window`, while it has the keyboard |
| `Dragged`, `Hovered` | Yes | Dropped | Dropped |

`Drag`, `Picker` and a `Landing` with `given` are substance: `lidra check` reports `no` for a place that lacks them, and refuses an app whose app line lists that place.

## Common mistakes

| Mistake | What happens |
| --- | --- |
| Changing state in `drop` only when `onto` is set, and expecting the card to stay where it was let go | It goes back. A `Drag` rests where the view puts it. To keep a free position, store `across` and `down` in the state and use `Shift` |
| The same label on a `Shortcut` and a `Button` | `Press` in a test fails: "2 things here called Clear can be pressed" |
| Asking for `system.Files` to read a dropped file | Not needed. The bytes arrive in the `Given` |
| A shortcut of Control and `c` in an app on `terminal` | The checker refuses it |
| Listing `phone` for an app with a `Drag` or a `Picker` | The checker refuses the app and names the line |

## See also

- [Elements](elements.md#files-and-dragging), for `Picker`, `Landing` and `Drag` among the other elements
- [Motion](motion.md), for `Moves`, `Leaving` and `Tied`
- [Drawing, charts and games](drawing.md), for `Tick`, `Key` and spots
- [Terminal views](terminal-views.md), for the keys a terminal takes
- [Testing a screen](testing.md), for `LetGo`, `Give` and `Press`
- Next: [Tabs, choices, dates and fields](fields.md)
