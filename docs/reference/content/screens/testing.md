---
title: Testing a screen
summary: Every step and check of a doing test, reading a view as lines, mock screens, lidra draw, and what a screen test can and cannot see.
---

A screen is tested without a screen. A view is a value, and the test steps work on that value: a press finds the button by its label and sends its action, as the place would. No browser opens and no window is driven, so a screen test runs with the other tests in `lidra check`.

There are four ways to look at a screen from code and from the command line:

| You want | Use |
| --- | --- |
| The lines one view shows for given inputs | `view.read()` in a `test` |
| The lines on the screen after a person did some things | `test doing [steps] shows [lines]` |
| The whole screen after some steps, as lines or as rows of characters | `system.Screen.mock(steps: ...)`, then `screen.read()` or `screen.drawn()` |
| The first screen, printed | `lidra draw` |

The examples use one small app. It keeps a list of dinner guests. Its app line has three rules, and its actions fail with errors such as `NoName "Give the guest a name."`:

```lidra
view NewGuest(send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(
      label: "New guest",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
    )
    Button(label: "Add", press: submit(), tone: Strong)
  }
}

view Front(guests: Guests) {
  Page(title: "Guests") {
    Column(gap: Small) {
      NewGuest(send: add)
      for name in guests.names keyed name {
        Row(gap: Small, align: Middle) {
          Toggle(
            label: name,
            on: guests.here.contains(name),
            press: arrive(name),
          )
          Button(label: "About {name}", press: show(name), tone: Quiet)
        }
      }
      Slider(
        label: "Seats",
        value: guests.seats,
        most: 12,
        change: seat,
        least: 1,
      )
      Readout(
        label: "Arrived",
        words: "{guests.here.count} of {guests.names.count}",
      )
      Words("Swipe is not needed here.", look: [Narrow([Hidden])])
    }
    if guests.showing is Some(name) {
      Sheet(title: name, close: Some(close())) {
        Words(if guests.here.contains(name) {
          "{name} is here."
        } else {
          "{name} has not arrived."
        })
      }
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
```

## Reading a view

`read` gives the lines of a view, top to bottom, as a `List<Text>`:

```lidra
test Front(Guests()).read() == [
  "Guests",
  "New guest:",
  "Add",
  "Seats: 4",
  "Arrived: 0 of 0",
  "Swipe is not needed here.",
]
```

`Front(Guests())` is the view for the app's starting values. A view with state of its own is read with its starting state, and nothing is pressed. [Views](views.md#reading-a-view-in-a-test) has more on calling a view in a test.

Each element gives one line or none:

| Element | Its line |
| --- | --- |
| `Words`, `Hint`, `Prose` | The words. Each link in a `Prose` is one more line of its own |
| `Button`, `Picker`, `Menu`, `Feed`, `Picture`, `Drawing`, a shape with a label, `Drag`, `Landing`, a view that a file draws | The label |
| `Page`, `Sheet` | The title |
| `Readout`, `Field`, `Choice`, `DayField`, `Slider` | `Label: value`. An empty field is `Label:` |
| `Field(kind: Secret)` | `Label: hidden` once something is typed |
| `Toggle` | `Label: on` or `Label: off` |
| `Tabs` | One line for each tab. The selected one is `Label: chosen` |
| `Progress` | `Label: 40%`, or the label alone when no part is given |
| `Video` | `Label: playing` or `Label: stopped` |
| `Scroll` | Its label, when it has one |
| `Tile` | Its label, or `Label: on` or `Label: off` when it can be selected. What a tile holds is not read |
| `Row`, `Column`, `Grid`, `Stack`, `Popup`, `Sound`, `Shortcut` | No line. What they hold is read in order |

An element with the trait `Hidden` gives no line, and neither does anything it holds. `Narrow`, `Roomy`, `Selected`, `InTerminal` and `InWindow` are settled before the view is read, so the last line above is there in a window 800 points wide and missing in a narrow one. The other [variants](looks.md#variants), such as `Hovered` and `Dark`, never hold in a test.

`read` takes the room the view has, for views that ask for it: `view.read(room: Size(wide: 300, tall: 150))`. That size is the one it uses when you give none.

## A doing test

A `doing` test runs the whole program:

```lidra
test doing [Type(into: "New guest", text: "Ada"), Press("Add")] shows [
  "Ada: off",
  "Arrived: 0 of 1",
]
test no_blanks: doing [Press("Add")] shows ["Give the guest a name."]
test no_twice: doing [
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
] shows ["That guest is already on the list.", "New guest: Ada"]
test seats_enough: doing [
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
  Type(into: "New guest", text: "Bo"),
  Enter("New guest"),
  Slide(label: "Seats", value: 1),
] shows ["There are more guests than that.", "Seats: 4"]
test doing [
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
  Press("Ada"),
  Press("About Ada"),
] shows ["Ada: on", "Ada is here.", "Arrived: 1 of 1"]
test doing [
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
  Press("About Ada"),
  Back,
] shows ["Ada: off"]
```

Each of these tests does four things:

1. Runs `main` with mock access of every kind it asks for. The mock files are empty and the mock network answers nothing. See [Stand-ins for files, clock and network](../testing/stand-ins.md#the-whole-program-on-stand-ins).
2. Does the steps in order. Each step finds its element among the ones on the screen at that moment.
3. Reads the screen, as `read` does. When the last action failed, its error's words are the first line.
4. Passes when every text after `shows` is one of those lines.

A name before `doing`, as in `test no_blanks: doing`, says which rule or choice the test proves. `lidra test` fails while a rule has no test.

Three details matter when you write the lines:

- **A line is matched whole.** `"Arrived"` does not match `Arrived: 1 of 1`.
- **Order and count are not checked.** `shows ["Ada: off", "Guests"]` passes, and so does a line listed twice that is on the screen once. To pin the whole screen, use a mock screen and `==`, as [below](#a-mock-screen).
- **A failed action is on the screen.** The state stays as it was, which is why `seats_enough` can check both the notice and `Seats: 4`.

## Steps

A step is a value of the type `Step`. These are all of them:

| Step | What it does | What it finds |
| --- | --- | --- |
| `Press("Add")` | Sends the `press` action | A `Button`, `Toggle`, `Tile`, tab, `Shortcut`, link in a `Prose`, or shape with a `press`, by label |
| `Type(into: "Name", text: "Ada")` | Puts the text in the field, in place of what was there, and sends its `change` | A `Field` by label. For a `DayField` the text is a day such as `2026-12-26` |
| `Enter("Name")` | Sends the field's `done`, then its `enter` | A `Field` by label |
| `Back` | Sends the `back` of the page, or the `close` of the sheet or popup on top | A `Page` with a `back`, a `Sheet` with a `close`, or an open `Popup` |
| `Slide(label: "Seats", value: 6)` | Sends the slider's `change` with the value | A `Slider` by label. The value must lie between `least` and `most` |
| `Pick(label: "Repeat", option: "Daily")` | Sends the choice's `change` with the option | A `Choice` by label. The option must be one of its options |
| `LetGo(label: "Card", across: 0, down: 40, onto: Some("Done"))` | Sends the `drop` of the thing dragged, with speeds of 0 | A `Drag` by label, and a `Landing` when `onto` is given |
| `Give(label: "Photos", files: [...])` | Sends the `given` action with the files | A `Picker`, or a `Landing` that takes files, by label |
| `Frames(count: 30, held: Set([Left]))` | Sends `count` frames of a sixtieth of a second, with those keys held | The one `Drawing` with a `frame` |
| `Tell(label: "Film", event: Ended)` | Sends what the player would report | A `Video` by label |
| `Hears(label: "Stars", input: "pick", value: "4")` | Sends what the file's code would, with the value as JSON | A view that a file draws, by label, and its input by name |
| `Open("hill")` | Sends the action that `opened` gives for the address | Nothing on the screen. `screen.run` must be given `opened` |
| `SetAside` | Ends the app as a phone does, and starts it again | Nothing on the screen |

The pages on each element show these steps at work: [dragging and files](input.md) for `LetGo` and `Give`, [drawing](drawing.md#frame-by-frame) for `Frames`, [media](media.md) for `Tell`, [JavaScript views](javascript-views.md) for `Hears`, [fields](fields.md) for `Pick` and days, and [the overview](overview.md#pages-back-and-addresses) for `Open`.

`Step` has two more cases, `Say` and `Wait`. They belong to a program started with `main.start` in a tests file, and a `doing` test of a screen stops at either. See [Tests files and long tests](../testing/tests-files.md#running-the-whole-program).

### Typing and leaving a field

`Type` sends `change` at once. The field's `done` action, which a place sends when the person leaves the field, is sent when a later step goes elsewhere, or by `Enter`.

:::warning
When `Type` is the last step, the test ends with the person still in the field, and `done` is not sent. A test of what `done` does ends with `Enter` or with another step.
:::

### Setting the app aside

A phone ends apps that are out of sight, and Lidra brings the app back as it was: the app's state, each view's own state, and what is half typed. `SetAside` does the same in a test. The note is not written while a `Field(kind: Secret)` is on the screen, and then the app starts afresh:

```lidra
view Draft(out: fn(Text) -> Action) {
  state draft: Text = ""
  state lock: Text = ""
  action typed(letters: Text) { draft = letters }
  action locked(letters: Text) { lock = letters }
  Column(gap: Small) {
    Field(label: "Note", text: draft, change: Some(typed))
    if draft.starts_with("private") {
      Field(label: "Passphrase", text: lock, change: Some(locked), kind: Secret)
    }
    Button(label: "Send", press: out(draft))
  }
}
```

```lidra
test drafts_stay: doing [
  Type(into: "Note", text: "Buy milk"),
  SetAside,
] shows ["Note: Buy milk"]
test drafts_stay: doing [
  Type(into: "Note", text: "private things"),
  Type(into: "Passphrase", text: "plum"),
  SetAside,
] shows ["Note:", "Send"]
```

[Android](../platforms/android.md#when-the-phone-closes-the-app) describes what the phone does.

### Time and jobs

After each step, the test lets every [job](slow-work.md) that the state asks for run until it has nothing more to do, on mock time. A fetch has answered before the next step looks at the screen. Mock time moves by at most a minute between two steps, so a job that ticks forever is cut off there. [Slow work](slow-work.md#testing) has examples of both.

A `doing` test builds its own mock access, so the mock network has no answers. To test a screen against answers you choose, make the access yourself and use a mock screen.

## A mock screen

`system.Screen.mock` gives a `system.Screen` that a test can pass to `main`, or to `screen.run` directly. Afterwards the test asks what it shows:

```lidra
test {
  const screen = system.Screen.mock(steps: [
    Type(into: "New guest", text: "Ada"),
    Enter("New guest"),
    Press("Ada"),
  ])
  screen.run(Front)
  screen.read() == [
    "Guests",
    "New guest:",
    "Add",
    "Ada: on",
    "About Ada",
    "Seats: 4",
    "Arrived: 1 of 1",
    "Swipe is not needed here.",
  ]
}
test {
  const screen = system.Screen.mock(steps: [], width: 400)
  screen.run(Front)
  not screen.read().contains("Swipe is not needed here.")
}
test {
  const screen = system.Screen.mock(steps: [Press("Add")])
  screen.run(Front)
  screen.drawn(columns: 44, rows: 9) == [
    "  Guests",
    "",
    "  New guest                [ Add ]",
    "  ▸",
    "  Seats ━━━━━━━━●──────────────────── 4",
    "  Arrived: 0 of 0",
    "",
    "",
    " ! Give the guest a name.",
  ]
}
```

| Input of `system.Screen.mock` | Default | Meaning |
| --- | --- | --- |
| `steps` | `[]` | The steps to do, as in a `doing` test |
| `width` | `800` | The window's width in points, which settles `Narrow` and `Roomy` |
| `room` | `Size(wide: 300, tall: 150)` | The room a view is told it has when it asks |
| `terminal` | `false` | `true` makes `InTerminal` looks apply, with a width in cells. See [Terminal views](terminal-views.md) |

| Function | Gives |
| --- | --- |
| `screen.read()` | The lines, as `view.read()` gives them, with a notice first |
| `screen.drawn(columns: 80, rows: 24)` | The rows of characters that a terminal of that size would show |

The second test above reads the screen at a width of 400 points, where the last line is hidden. The third pins the picture after a failed press. A terminal of 44 columns is narrow as well, so the line is missing there too, and the notice is on the bottom row.

A view has `drawn` as well: `Front(Guests()).drawn(columns: 44, rows: 9)`.

`==` on `read()` checks every line, their order and their count. Use it for a screen whose exact content matters, and `doing` for the one or two lines that prove a rule. A test that pins every line breaks each time a label is reworded.

## Seeing the picture

`lidra draw` prints the first screen as a terminal would draw it:

```console
$ lidra draw guests.lid --rows 9 --columns 56
  Guests

  New guest                [ Add ]
  ▸
  Seats ━━━━━━━━━━━●───────────────────────────── 4
  Arrived: 0 of 0
```

It runs `main` with mock access, does no steps, and prints. `--columns` and `--rows` set the size, 80 by 24 when left out. It works for every app with a `system.Screen`, whichever places the app lists. Colors are left out, so a filled and a plain button look the same. [lidra draw](../tool/draw.md) is the full reference.

To see a later screen, put `drawn` in a test with the wrong rows and read the failure, which prints the rows it got. Then paste them in.

## When a test fails

A test whose lines are not on the screen says which line is missing and what is there. A step that finds nothing stops the test and lists what the screen has to press or fill in. This file has six tests that fail:

```lidra
view Front(lost: Lost) {
  Page(title: "Lost umbrellas") {
    Readout(label: "Count", words: "{lost.count}")
    Row(gap: Small) {
      Button(label: "More", press: more())
      Button(label: "More", press: more())
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test doing [Press("Less")] shows ["Count: 0"]
test doing [Press("More")] shows ["Count: 1"]
test doing [Type(into: "Count", text: "3")] shows ["Count: 3"]
test doing [Back] shows ["Count: 0"]
test doing [Wait(2.seconds)] shows ["Count: 0"]
test doing [] shows ["Count: 1", "Lost umbrellas"]
```

```console
$ lidra check lost.lid
lost.lid:18:1: this test stopped before it finished
  test doing [Press("Less")] shows ["Count: 0"]
  ^
  nothing here called Less can be pressed. The screen has: More, More
  app Lost: Count the umbrellas handed in.
lost.lid:19:1: this test stopped before it finished
  test doing [Press("More")] shows ["Count: 1"]
  ^
  2 things here called More can be pressed. The screen has: More, More
  app Lost: Count the umbrellas handed in.
lost.lid:20:1: this test stopped before it finished
  test doing [Type(into: "Count", text: "3")] shows ["Count: 3"]
  ^
  no field here is called Count. The screen has: More, More
  app Lost: Count the umbrellas handed in.
lost.lid:21:1: this test stopped before it finished
  test doing [Back] shows ["Count: 0"]
  ^
  nothing here can go back. The screen has: More, More
  app Lost: Count the umbrellas handed in.
lost.lid:22:1: this test stopped before it finished
  test doing [Wait(2.seconds)] shows ["Count: 0"]
  ^
  only a program that main.start gave can wait
  app Lost: Count the umbrellas handed in.
lost.lid:23:1: test failed
  test doing [] shows ["Count: 1", "Lost umbrellas"]
  ^
  Count: 1 is not on the screen
  it shows: "Lost umbrellas", "Count: 0", "More", "More"
  app Lost: Count the umbrellas handed in.
```

The other steps answer in the same way:

| Step | Message when it finds nothing |
| --- | --- |
| `Enter`, `Type` | `no field here is called Go` |
| `Slide` | `no slider here is called Go`, or `Seats goes from 1 to 12, and 20 is outside it` |
| `Pick` | `no choice here is called Go`, or `Repeat has no option called Sometimes. It has: Never, Daily` |
| `Type` into a `DayField` | `Due takes a day such as 2026-12-26, and "tomorrow" is not one` |
| `LetGo` | `nothing here called Card can be dragged`, or `there is no landing here called Done` |
| `Give` | `nothing here called Photos takes files` |
| `Frames` | `nothing here takes frames` |
| `Tell` | `no video here is called Film` |
| `Hears` | `no view here that a file draws is called Stars` |
| `Open` | `screen.run was given no opened, so no address leads into this program` |

A step that meets a [bug](../guide/errors.md) does not stop the app, as it would not for a person. The screen shows `That did nothing, because of a mistake in the program.`, and the test fails with the bug's words.

## Checks every screen test makes

While it does the steps, a test looks at every screen it passes through, and fails when one breaks a rule that only a running view can show:

| Check | Example of the message | More |
| --- | --- | --- |
| Words can be read on what is behind them, in light and in dark | `the words "Milk" cannot be read well in light: 0x17181A on 0x202020 is 1.09 to 1, and they need 4.5` | [Looks](looks.md#words-stay-readable) |
| A look that is `Tied` names a `Scroll`, `Drag` or `Page` on the screen | `a look is Tied to List, and no Scroll, Drag or Page shown is called that` | [Motion](motion.md) |
| A `Choice` holds one of its options | `Repeat holds "Sometimes", which is none of its options` | [Fields](fields.md) |
| Exactly one tab is selected | `none of these tabs is selected, and one always is: Home, Settings` | [Fields](fields.md#tabs) |
| No two shortcuts have the same keys | `the shortcuts More and Less have the same keys` | [Input](input.md#keys) |
| No two parts of a drawing have the same label | `two parts of the drawing Bars are called Bar` | [Drawing](drawing.md) |

A test that only presses its way through the app's screens, with `shows []`, makes these checks on each of them.

## What a screen test sees

A screen test sees what the view says, and what the program does with what a person does. It does not see a place.

| A test sees | A test does not see |
| --- | --- |
| Which elements are on the screen, in order, with their labels and values | Where an element is, how large it is, and what overlaps it |
| That a press, a typed text or a drop leads to the right state | Whether the element can be reached: one under a sheet or far down a scroll is pressed all the same |
| A failed action's notice | How long a notice stays |
| That words stand out from their fill | Fonts, pictures, shadows, and how a place rounds a corner |
| What a job does, on mock time and mock access | Real time, a real network, a slow device |
| That a look names what it is tied to | Motion: nothing moves in a test, and a `Leaving` element is gone at once |
| What a view that a file draws is given, and what the program does when it hears from it | The file's code, which is never run. The same holds for a camera, a film and a sound |
| The terminal's picture, through `drawn` | The page's, the window's and the phone's picture. Run the app there to see it |
| What `Narrow`, `Roomy`, `Selected` and `InTerminal` change | What `Hovered`, `Pressed`, `Focused` and `Dragged` change |

Two things follow. A test passes for an app that looks wrong, so look at the app in each place it lists before it ships: `lidra run app.lid --on page` and the others in [Platforms](../platforms/overview.md). And a step is not a person: `Press` needs the label exactly, and it presses a button that a person could not find.

:::why
A test that drove a real browser would see more, and would be slow, would need a browser on every machine, and would fail for reasons that have nothing to do with the program. Lidra's view is a plain value, so the test can ask the program itself what it shows. What only a place can show is left to looking.
:::

## Common mistakes

| Mistake | What happens |
| --- | --- |
| Part of a line after `shows`, such as `"Arrived"` | `Arrived is not on the screen`, with the lines it does show |
| Two things to press with one label | `2 things here called More can be pressed`. Give each its own label, which a screen reader needs too |
| An app, view or type named like a step, such as `Pick` | The name means yours, and the step cannot be written |
| Expecting `shows` to prove that something is gone | It cannot. Use `not screen.read().contains(...)` on a mock screen |
| `Type` as the last step, to test `done` | `done` is not sent. End with `Enter` |
| `Wait` in a `doing` test | `only a program that main.start gave can wait`. Jobs have already run on mock time |
| Expecting a fetch to answer in a `doing` test | The mock network answers nothing. Make a `system.Network.mock` and a mock screen |

## See also

- [Views](views.md), for what a view is and how a test calls one
- [Slow work](slow-work.md#testing), for jobs, mock networks and mock time
- [Terminal views](terminal-views.md), for what `drawn` and `lidra draw` draw
- [lidra draw](../tool/draw.md), for the command's options and exit status
- [Tests files and long tests](../testing/tests-files.md), for steps on a program that is not a screen
- [Tests reference](../reference/tests.md), for the grammar of `doing` and `shows`
