---
title: Screens overview
summary: How a Lidra app shows a screen, with state, views, actions and one description that runs in a browser, a window, a terminal and a phone.
---

A screen in Lidra is described, not programmed step by step. The app holds state, a `view` says what to show for that state, and a press or a typed letter sends an `action` that changes the state. The same description runs as a page in the browser, in a window of its own, as rows of characters in a terminal and as an app on a phone. Your code never names HTML, CSS or a widget toolkit.

This page teaches the model with one small app. The other pages of this section cover each part in depth: [views](views.md), [a view's own state](view-state.md), [slow work](slow-work.md), the [elements](elements.md) you build a screen from, [layout](layout.md) and [looks](looks.md).

## A whole app

The file `counter.lid` is a complete program with a screen:

```lidra
goal Counter "Count things, one press at a time."
  rule not_below_zero "The count never goes below zero."

app Counter for Counter
  state count: Int = 0

error AtZero "It is already zero."

action more() { count += 1 }

action less() fails AtZero
  keeps not_below_zero
{
  if count == 0 { fail AtZero }
  count -= 1
}

view Front(counter: Counter) {
  Page(title: "Counter") {
    Column(gap: Medium, look: [Fill(Panel), Pad(Medium), Corner(12)]) {
      Readout(label: "Count", words: "{counter.count}")
      Row(gap: Small) {
        Button(label: "Less", press: less())
        Button(label: "More", press: more(), tone: Strong)
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("More")] shows ["Count: 1"]
test not_below_zero: doing [Press("Less")] shows ["It is already zero."]
```

Check it. `lidra check` also runs the tests, so `lidra test` straight after it reports them as unchanged:

```console
$ lidra check counter.lid
OK: 1 goal, 1 function, 2 actions, 1 view, 3 tests (3 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (counter.lid:4).
```

```console
$ lidra test counter.lid
OK: 1 goal, 1 function, 2 actions, 1 view, 3 tests (unchanged)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
```

`lidra run counter.lid` opens the app. `lidra draw counter.lid` prints its first screen as rows of characters, which is how the screens in this documentation are shown:

```console
$ lidra draw counter.lid --rows 7 --columns 40
  Counter


    Count: 0

    [ Less ] [ More ]
```

## The four parts

| Part | Written as | What it is |
| --- | --- | --- |
| State | `state` lines under `app` | Everything the program is about. One record, named after the app |
| Actions | `action` | The only code that changes the state. An action may `fail` |
| Views | `view` | What to show for the state it is given. A view changes nothing |
| The loop | `screen.run(Front)` in `main` | Shows the view, waits for an event, runs its action, shows the view again |

`app Counter for Counter` declares the app and ties it to the goal `Counter`. Its `state` lines become the fields of a record type also called `Counter`, and `Counter()` is that record with its starting values. [Apps: state and actions](../guide/apps.md) covers apps and actions in full.

A view is a function of the state. `Front` takes the whole app as `counter: Counter` and lists what the screen holds: a `Page` with a `Column`, a `Readout` and two `Button`s. `Page`, `Column`, `Readout` and `Button` are [elements](elements.md), views that the standard library declares.

`Screen` is an access, called a capability elsewhere: `main` asks for it in its parameters, and only code that is handed a `Screen` can show one. [Access](../guide/access.md) explains the idea.

## One step, all or nothing

`less()` in `press: less()` does not run the action. Written inside a view, a call of an action makes a value of type `Action` and leaves the state alone. The button keeps that value and sends it when it is pressed. Then one step runs:

1. The action runs, and so does each action it gives back.
2. The views are worked out for the state the actions leave, and so is the list of [jobs](slow-work.md).
3. `save` is called, if `screen.run` was given one and an action of the app ran.
4. Only then are the app's state and each view's own state replaced, and the screen changes.

If any part fails, nothing changes. The message of the error appears in a notice on the screen until the next step. Pressing `Less` at zero fails with `AtZero`, so the count stays and the screen says why:

```text
  Counter


    Count: 0

    [ Less ] [ More ]

 ! It is already zero.
```

These rows are what `drawn` gives for a mock screen after that press. The same file holds the test that proves it:

```lidra
test {
  const screen = Screen.mock(steps: [Press("Less")])
  screen.run(Front)
  screen.drawn(columns: 40, rows: 8) == [
    "  Counter",
    "",
    "",
    "    Count: 0",
    "",
    "    [ Less ] [ More ]",
    "",
    " ! It is already zero.",
  ]
}
```

:::why
A step that half works leaves a screen that disagrees with the state. Because a step is all or nothing, what is shown always matches what is stored, and with `save` what is stored on disk too. A failed action needs no code to undo it.
:::

A bug, such as an index outside a list, also changes nothing. The screen reports it on standard error and says in the notice that the press did nothing.

## Where state lives

Whatever changes on a screen lives in one of three places.

| Place | Holds | Saved by `save` | Declared by |
| --- | --- | --- | --- |
| The app's `state` | What the program is about | Yes | The `app` |
| A view's `state` | What only that view shows: a draft, open or closed | Never | The view. See [A view's own state](view-state.md) |
| An element | What moves faster than code can answer: a cursor, a scroll position, a playhead | Never | The standard library |

An element owns a value so that typing and scrolling never wait for your program. A `Field` keeps the text being typed and its cursor, and tells the program at each letter. The view's value replaces the element's only when the program has handled everything it was told and then gives something different. `lidra intent` lists which elements of a program keep a value of their own.

## One description, several places

A view never names what draws it. The place an app runs in draws the elements its own way.

| Place | What draws the screen |
| --- | --- |
| `page` | A page in the browser |
| `window` | A window of the app's own, drawn by the system's web view |
| `native window` | The system's own controls: GTK 4 on Linux, WinUI 3 on Windows |
| `terminal` | Rows of characters, with keys to move and press |
| `phone` | An Android app with the phone's own controls |

The app line lists the places an app runs in, and it opens in the first:

```lidra
app Counter for Counter on terminal, page
  state count: Int = 0
```

This is the same counter in a terminal that prints plain lines and numbered choices, a form made for screen readers and AI agents. The answers `2`, `2`, `1`, `1`, `1` are read from standard input:

```console
$ printf '2\n2\n1\n1\n1\n' | lidra run counter.lid --on lines
Counter
Count: 0
[1] Less
[2] More
Count: 1
Count: 2
Count: 1
Count: 0
It is already zero.
```

An app that names no place opens in a window of its own where the computer has a desktop and a web view, and in the browser otherwise. [Where a program runs](../platforms/overview.md) gives the full rule and the `--on` option.

:::planned
In Lidra 0.2.0 an app with no `on` in its app line always opens in the browser. `lidra run` prints the address of the page.
:::

### What a place cannot show

Not every place can show everything. `lidra check` compares the elements and looks your views use with what each place has, and prints the result for every program whose `main` asks for a `Screen`:

```console
$ lidra check media.lid
OK: 1 goal, 1 function, 2 actions, 1 view, 2 tests (2 run)
Layers: page yes. terminal no: Video (media.lid:26), Sound (media.lid:35). window yes. phone no: Video (media.lid:26), Sound (media.lid:35). native window no: Video (media.lid:26), Sound (media.lid:35).
native: yes. page: yes. wasm: no, it has a Screen and 1 more. phone: no, it does not list phone (media.lid:3).
```

There are two kinds of gap.

| Kind | Examples | In a place without it |
| --- | --- | --- |
| Finish | `Shade`, `Blur`, `Fade`, `Hovered`, motion, a font of your own | The nearest plain thing is drawn, and `check` lists it under `Finish dropped`. The program works the same |
| Substance | `Video`, `Sound`, `Drag`, `Picker`, a view drawn by JavaScript | It cannot be shown. `check` says `no` for that place |

If the app line lists a place that lacks substance the app uses, `check` refuses the program and names the line. No Lidra code asks a place what it can do, so a program cannot behave differently from one system to another without the checker knowing.

## What `screen.run` takes

`screen.run` takes the view of the whole app, which must take the app as its only input, and these named values. All but the view may be left out.

| Value | Type | Meaning |
| --- | --- | --- |
| `start` | The app | The state to begin with. The app's starting values when left out |
| `save` | `fn(App)`, may fail | Called in each step that ran an action of the app. If it fails, the step changes nothing |
| `jobs` | `fn(App) -> List<Job>` | The slow work that should be going on for this state. See [Slow work](slow-work.md) |
| `work` | `fn(Job) -> Action` | Does one job. Given together with `jobs` |
| `theme` | `Theme` | The app's colors and width breaks. See [Looks](looks.md#themes) |
| `net` | `Network` | Lets elements fetch pictures and films named with `At(address)` |
| `opened` | `fn(Text) -> Action` | Turns an address that leads into the app into an action |
| `record` | `fn(Did)` | Called for each action of a step that worked, with its name and values |

`screen.run` returns when the window is closed, after stopping every job.

`start` and `save` make an app that is still there tomorrow. `lidra guide todo_screen` prints a whole program that loads and saves a to-do list, and [Worked project: a to-do app with a screen](../start/project-todo.md) builds one step by step.

### Pages, back and addresses

A `Page` holds a screenful. Which page shows is state, and a `match` in the view picks it. `back` is the action that a back button, a key or a swipe sends. `address` gives the page an address to share, and `opened` turns such an address back into an action:

```lidra
action visit(address: Text) {
  showing = if photos.contains(address) { Some(address) } else { None }
}

view Front(album: Album) {
  match album.showing {
    None => Page(title: "Album") {
      for name in album.photos keyed name {
        Button(label: name, press: show(name))
      }
    }
    Some(name) => Page(title: name, back: Some(close()), address: Some(name)) {
      Words("A photo of the {name}.")
    }
  }
}

fn main(screen: Screen, terminal: Terminal) {
  screen.run(
    Front,
    opened: visit,
    record: fn(did) { terminal.print("{did.name} {Json.write(did.values)}") },
  )
}
```

Because navigation is state, a test can go to a page and back without a browser:

```lidra
test doing [Open("hill")] shows ["hill", "A photo of the hill."]
test doing [Press("sea"), Back] shows ["Album", "sea", "hill"]
```

## Testing and looking

Three tools let you and an AI agent see a screen without opening one.

| Tool | Gives |
| --- | --- |
| `Front(Counter()).read()` | The lines of a view as a screen reader would say them: words, a button's label, `label: value` for a field |
| `test doing [steps] shows [lines]` | Runs `main` with mock access, does each step, and passes when each line is on the screen |
| `lidra draw file.lid` | The first screen as rows of characters, 80 columns by 24 rows unless `--columns` and `--rows` say otherwise |

Steps find elements by their label, which is why every element that is pressed, typed in or pictured has a required `label`. The same label is what assistive technology reads. [Testing a screen](testing.md) lists every step.

## See also

- Next: [Views](views.md)
- [A view's own state](view-state.md)
- [Elements](elements.md)
- [Apps: state and actions](../guide/apps.md)
- [Apps, actions and views](../reference/apps-and-views.md) in the language reference
- [lidra draw](../tool/draw.md)
