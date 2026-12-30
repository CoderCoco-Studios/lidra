# Screens

The same views run as a page in the browser, in a window of their own, and as rows of letters in a terminal. Your code never mentions HTML or CSS.

- [Views](#views)
  - [Views inside views](#views-inside-views)
- [A view’s own memory](#a-views-own-memory)
- [Slow work](#slow-work)
- [What you can put on a screen](#what-you-can-put-on-a-screen)
  - [Layouts without rows and columns](#layouts-without-rows-and-columns)
  - [If you know CSS](#if-you-know-css)
  - [Corners and edges](#corners-and-edges)
  - [Drop-downs and pop-ups](#drop-downs-and-pop-ups)
- [Looks](#looks)
- [Motion](#motion)
  - [Following a scroll, and several looks](#following-a-scroll-and-several-looks)
- [Drawing, charts and games](#drawing-charts-and-games)
- [Video and sound](#video-and-sound)
- [Drag, files and keys](#drag-files-and-keys)
- [Testing a screen](#testing-a-screen)
- [Terminal views](#terminal-views)
- [Where an app opens](#where-an-app-opens)
- [In its own window](#in-its-own-window)
- [With the computer’s own buttons](#with-the-computers-own-buttons)
- [On an Android phone](#on-an-android-phone)
  - [Its name and icon](#its-name-and-icon)
  - [When the phone closes the app](#when-the-phone-closes-the-app)
  - [What doesn’t work on a phone](#what-doesnt-work-on-a-phone)
- [Tabs, choices, days and kinds of field](#tabs-choices-days-and-kinds-of-field)
- [On iPhones (not built yet)](#on-iphones-not-built-yet)
- [Views drawn by JavaScript](#views-drawn-by-javascript)
- [Views from a package](#views-from-a-package)
  - [Use the camera](#use-the-camera)
  - [Play a Lottie file](#play-a-lottie-file)
  - [Share a view of your own](#share-a-view-of-your-own)
- [Later (not built yet)](#later-not-built-yet)

## Views

A `view` says what to show for the state it is given. `if`, `for` and `match` work right in the middle.

```
view Front(counter: Counter) {
  Page(title: "Counter") {
    Column(gap: Medium, look: card) {
      Readout(label: "Count", words: "{counter.count}")
      Row(gap: Small) {
        Button(label: "Less", press: less())
        Button(label: "More", press: more(), tone: Strong)
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
```

1. You press a button, and it sends an `action`.
2. The action changes the state, or fails and its message shows on the screen.
3. The views that use that state are worked out again.

A list needs `keyed`, so Lidra knows which row is which:

```
for name in studio.names keyed name.id {
  Row(look: row_look) { Words(name.text) }
}
```

### Views inside views

A view can use any other view, as in React. If its last input is a `View`, it can also wrap whatever you put in its block, like React’s `children`.

```
view Card(title: Text, inside: View) {
  Column(gap: Small, look: card) {
    Words(title)
    inside
  }
}

view Front(town: Town) {
  Page(title: "Town") {
    Card(title: "Map") {
      Card(title: "Chosen") { Words(town.chosen) }
    }
  }
}
```

A view can’t show itself.

## A view’s own memory

Half-typed words belong to the view, so typing never saves anything.

```
view AddName(send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Field(
    label: "Name",
    text: draft,
    change: Some(typed),
    enter: Some(submit()),
  )
  Button(label: "Add", press: submit())
}
```

If the app refuses the action, the words are still there.

## Slow work

`jobs` lists the work that should be going on now. Lidra starts it, stops it when it is no longer listed, and drops answers that come too late.

```
fn jobs(headlines: Headlines) -> List<Job> {
  match headlines.feed {
    Loading => [Fetch]
    Failed | Loaded => []
  }
}
```

A second function, `work`, does the job and gives back an action. For live chat or prices, it sends an action for each message.

## What you can put on a screen

| Kind | Names |
| --- | --- |
| Words | `Words`, `Readout`, `Prose`, `Progress` |
| Press and type | `Button`, `Toggle`, `Field`, `Slider`, `Picker`, `Menu`, `Tile` |
| Choose | `Tabs`, `Choice`, `DayField` |
| Hold others | `Page`, `Column`, `Row`, `Grid`, `Stack`, `Scroll`, `Sheet`, `Popup`, `Feed` |
| Pictures and sound | `Picture`, `Drawing`, `Video`, `Sound` |
| Move and drop | `Drag`, `Landing` |
| Help | `Hint`, `Shortcut` |

Buttons, fields, pictures and the like need a `label`, so a screen reader can always say what they are.

### Layouts without rows and columns

| To | Use |
| --- | --- |
| Put things on top of each other | `Stack`. The last one is on top |
| Put something in a corner | `Placed(across: End, down: Start)` in its look, inside a `Stack` |
| Put something at an exact spot | `Shift(across: 40, down: 30)` in its look, inside a `Stack` |
| Line things up both ways | `Grid(columns: [Fit, Share(1)])` |
| Let things flow onto the next line | `Row(wrap: true)` |
| Float above the whole page | `Sheet`, `Menu`, `Popup`, `Hint` |
| Keep something in sight while its part of the page scrolls | `Stick(Top)` in its look |
| Hold something at the edge of the window | `Pinned(Bottom)` in its look |
| Draw anything at all | `Drawing` |

This puts a button for each place at its own spot on a map:

```
view Pin(place: Place) {
  Column(look: [Shift(across: place.across, down: place.down)]) {
    Button(label: place.name, press: choose(place.name))
  }
}

Stack(look: [Width(320), Height(200), Fill(Accent)]) {
  for place in places keyed place.name { Pin(place) }
}
```

### If you know CSS

Lidra has its own short list of words for looks. In the browser they become real HTML and CSS. In a terminal, the same words become rows of letters.

| In CSS | In Lidra |
| --- | --- |
| `position: relative` | `Shift(across: 0, down: 14)`. Its old room stays empty |
| `position: absolute` | `Shift` inside a `Stack` |
| `position: absolute` in a corner | `Placed(across: End, down: Start)` inside a `Stack` |
| `position: sticky` | `Stick(Top)` |
| `position: fixed` | `Pinned(Bottom)` |
| `z-index` | The order in a `Stack`. `Sheet`, `Menu`, `Popup` and `Hint` are always on top |
| A drop-down | `Menu` |
| Styling the open list of a drop-down | `Menu(label: "Fruit", list: list_look)` |
| Your own pop-up beside something | `Popup` |

### Corners and edges

```
Stack {
  Picture(label: "Mia", from: Packed(mia))
  Words("3", look: [Placed(across: End, down: Start), Fill(Alert), Pad(Tiny)])
}

Row(look: [Pinned(Bottom), Fill(Panel), Pad(Small)]) {
  Button(label: "Pay", press: pay(), tone: Strong)
}
```

The first puts a small `3` on the top corner of a picture. The second keeps a `Pay` button at the bottom of the window.

- **`Placed`** takes `Start`, `Middle`, `End` or `Stretch` each way. `Stretch` fills that direction. It works only directly inside a `Stack`, and a test fails if it stands anywhere else.
- **`Pinned`** takes `Top`, `Bottom`, `Start` or `End`. It is as long as the edge, or as wide as its own `Width` and in the middle.
- **Nothing gets covered.** The page leaves room for what is pinned.
- Inside a `Sheet` or a `Popup`, `Pinned` holds to the edge of that instead.

### Drop-downs and pop-ups

A `Menu` opens below its button, or above it if there is no room. It stays on top of the page, and closes after a choice. Here, `list` is the look of the part that opens:

```
Menu(label: pick.fruit, list: [Fill(Panel), Corner(12)]) {
  for name in ["Apple", "Pear", "Plum"] keyed name {
    Tile(label: name, press: choose(name), look: item_look) { Words(name) }
  }
}
```

Each item can have its own look, also while the mouse is over it. `look` on the `Menu` is for its button.

A `Popup` holds anything, such as a date picker. It shows a view beside whatever is in its block:

```
Popup(shows: Calendar(day), open: picking, side: Bottom, align: Start, close: hide()) {
  Button(label: "Pick a day", press: show())
}
```

- **Your program opens it.** `open` is your own `state`, so a test can see it.
- **`close` is required.** Lidra sends that action when someone presses outside it or presses Escape. If one popup is inside another, only the top one closes.
- **`shows` is a call to a view,** such as `Calendar(day)`.
- **It stays beside its block** when the page scrolls. If there is no room below, it opens above.
- **Same width:** `align: Stretch` makes it as wide as its block, which suits a list under a field.
- **The keyboard stays where it was.** Tab goes into the popup.

All of these work in a terminal too.

## Looks

A look is a list, and it applies only where you name it.

```
const card = [
  Fill(Panel),
  Pad(Medium),
  Corner(12),
  Hovered([Shade(Lifted)]),
  Pressed([Scale(0.98)]),
  Narrow([Pad(Small)]),
]
```

| For | Use |
| --- | --- |
| Color | `Fill`, `Inked`, `Edge`. Paints: `Paper`, `Panel`, `Accent`, `Alert`, `Ink`, `Soft`, `Tint`, `Blend` |
| Shape and depth | `Corner`, `Shade`, `Blur`, `Fade` |
| Letters | `Face`, `Letter`, `Weight` |
| Space | `Pad`, `Width`, `Height`, `Share`, `Stick`, `Pinned`, `Placed`, `Hidden` |
| When something happens | `Hovered`, `Pressed`, `Focused`, `Selected`, `Disabled`, `Dragged` |
| Dark mode, and room | `Dark`, `Narrow`, `Roomy` |
| Reuse | `Like(card)` |

Lidra checks that words stand out from what is behind them, in light and dark. A `Theme` sets the colors for the whole app.

## Motion

Say how something arrives, moves and leaves. The screen draws the frames.

```
const row_look = [
  Moves(Spring(bounce: 0.2)),
  Entering([Fade(0), Shift(across: -24, down: 0)]),
  Leaving([Fade(0), Shift(across: 24, down: 0)]),
]
```

For people who turned motion down, slides become fades. `Calm([...])` changes what they get.

**One thing on two pages.** Give both the same name with `Same`, and the small one grows into the big one:

```
Tile(label: "Sea", press: show("sea"), look: [Same("cover-sea"), Width(80), Height(110)]) { Words("Sea") }
```

```
Stack(look: [Same("cover-sea"), Width(220), Height(300)]) { Words("Sea") }
```

### Following a scroll, and several looks

| Use | What it does |
| --- | --- |
| `Tied` | The look follows a scroll or a drag |
| `Stages` | Goes through several looks in turn |

This heading shrinks while the page scrolls the first 160 points:

```
Words(
  "Stories",
  look: [
    Letter(Huge),
    Stick(Top),
    Tied(
      to: "Stories",
      from: 0,
      end: 160,
      look: [Letter(Medium), Shade(Soft)],
    ),
  ],
)
```

This look swells and settles again, forever:

```
Stages(
  stages: [
    Stage(
      look: [Scale(1.2)],
      how: Timed(over: 0.3.seconds, curve: EaseOut),
    ),
    Stage(look: [], how: Spring(bounce: 0.3)),
  ],
  again: Forever,
)
```

`again` always says how often: `Once`, `Times(3)` or `Forever`. For people who turned motion down, a tied look changes all at once, and a look that repeats forever stays still. A terminal leaves both out.

## Drawing, charts and games

A function turns data into shapes.

```
fn bars(rain: List<Int>, room: Size) -> List<Shape> {
  var shapes: List<Shape> = []
  for at, tall in rain {
    const box = Box(left: at * 30, top: room.tall - tall, wide: 24, tall)
    shapes = shapes.add(Painted(look: [Fill(Accent)], shapes: [box]))
  }
  shapes
}
```

| Need | Use |
| --- | --- |
| Shapes | `Box`, `Oval`, `Line`, `Path`, `Letters`, `Image` |
| A shape you can press | `Spot(label: ..., press: ..., shapes: ...)` |
| A game | `frame:` on a `Drawing` sends an action for every frame, with the keys being held |

## Video and sound

The device’s own player does the hard part. Your view says what should be happening.

```
Video(
  label: "Rain",
  from: film,
  playing,
  at,
  volume: 1,
  captions: None,
  tell: heard,
)
```

You must give captions or say `None`, so they are never forgotten. `heard` is told when it starts, stops, moves on or fails.

## Drag, files and keys

| Need | Use |
| --- | --- |
| Drag something | `Drag`. It follows the finger, and your code hears once, at the end |
| Drop files, or choose one | `Landing(given: ...)`, `Picker(given: ...)` |
| Copy to the clipboard | `Button(copies: Some("text"), ...)` |
| A keyboard shortcut | `Shortcut(label: "Play or pause", keys: [Space], press: toggle())` |
| The Back button | `Page(title: ..., back: Some(close()))` |
| A link into the app | `Page(address: ...)`, and `opened:` in `screen.run` |

## Testing a screen

Tests press buttons by their label. No browser is needed.

```
test doing [Press("More")] shows ["Count: 1"]
test not_below_zero: doing [Press("Less")] shows ["It is already zero."]
```

## Terminal views

The same views, drawn in rows of letters. The app says where it runs, and opens on the first one.

```
app Helper for Helper on terminal, page
```

This is a small journal app, where the notes grow and you type at the bottom:

```
  Journal

  Rain
    /clear
  Note
  ▸ /
```

| Part | What it does |
| --- | --- |
| `Page` | Takes the whole window, and gives it back at the end |
| No `Page` | Uses only the rows it needs, under your command |
| `Feed(label: ...)` | A chat or log that follows the newest line |
| `Progress(label: ..., part: ...)` | How far something is |
| `Field(lines: 6)`, `Field(offers: [...])` | A field that grows, and one that suggests |
| `InTerminal([...])`, `InWindow([...])` | A look for one of the two only |
| Keys | Tab moves, Enter presses, Escape goes back, Ctrl+F finds words, Ctrl+C always closes. To drag, press Enter, use the arrows, and press Enter again |
| `lidra draw app.lid` | Prints the screen, so an AI can look at its own work |
| `lidra run app.lid --on page` | Opens it in the browser instead. For a built program, set `LIDRA_ON=page` |
| `LIDRA_ON=lines` | Prints plain lines and numbered choices, for a screen reader or an AI agent |

**What a terminal can’t show.** Shadows, blur and motion are dropped. Video and sound are an error for an app that lists `terminal`. A PNG or JPEG packed into the program is drawn in colored blocks, and any other picture shows its label.

Terminal views are tested on Linux only so far.

## Where an app opens

From version 0.2.0, Lidra picks the place each time the app starts, so you don’t need `--on` or an `on` in the code:

```
app Todo for Todo
```

A place that you name wins. Otherwise the app opens in its own window, or in the browser where no window can open:

| Where the app starts | What opens |
| --- | --- |
| Windows | Its own window, or the browser on an older Windows without WebView2 |
| Linux desktop | Its own window. Without WebKitGTK, the browser, and the terminal names the package to install |
| macOS | The browser, until windows are built there |
| A server, a container or SSH, with no desktop | No window. The app prints the address of its page |

An app that shows a view drawn by JavaScript, such as the camera, opens in the browser everywhere, since a window can’t show those yet. So does an app with a JavaScript library that calls the browser.

**To pick the place yourself:**

| You write | What it does |
| --- | --- |
| `lidra run todo.lid --on page` | Opens it in the browser this time. If the app lists no places, `--on` takes any place that can show it |
| `LIDRA_ON=page` | The same for a built program. It takes the places that the app lists. If the app lists none, it takes `page` or `window`, or only `page` if the app needs the browser |
| `app Todo for Todo on page` | Always the browser |
| `app Todo for Todo on terminal, page` | The first place is where it opens |

**One build for both.** `lidra build todo.lid` makes one program, which picks the place on the computer it runs on. You still write `--page`, `--wasm` or `--android`, since your PC can’t know that you’re building for a phone or a website.

**The computer’s own buttons stay a choice you write**, as `on native window`. Lidra doesn’t pick them for you, for two reasons:

- They can’t show films, dragging or file pickers yet. Adding a film would change the look of the whole app.
- On Windows, every built app would become a folder of about 56 MB instead of one file.

## In its own window

An app that names no place opens in a window of its own where it can. To name the window yourself, write it first in the line. Nothing else in your code changes:

```
app Todo for Todo on window, page
```

The first place in the line is where it opens. To pick another one from the line, write `lidra run todo.lid --on page`. For a program that is already built, set `LIDRA_ON=page`.

| System | What happens today |
| --- | --- |
| Linux | A real window |
| Windows 11 | A real window. It passes its tests on a rented Windows machine. The calculator example works on a real PC |
| macOS | The app opens in the browser for now, and says so |

- **No browser is packed inside.** The window uses the web view that the computer has. If a computer has none, the app opens in the browser and says why.
- **It opens at its last size.** On Windows it also opens at its last place. Linux doesn’t let an app choose that.
- **The title bar** shows the `title` of your `Page`.
- **Alt+Left** and the mouse’s back button go back. Closing the window ends the app.
- **Films and sound** may start by themselves. In a browser, the person has to press something first.

**Limits:** a view drawn by JavaScript, such as the camera, doesn’t work in a window yet. `lidra check` refuses it there.

## With the computer’s own buttons

`window` looks the same on every system. `native window` looks like the other apps on that computer, with no web page inside. You choose, and the two never swap by themselves:

```
app Todo for Todo on native window, page
```

| System | What happens today |
| --- | --- |
| Linux | The app uses GTK 4. If it isn’t there, the app names the package to install |
| Windows 11 | The app uses Microsoft’s own controls, WinUI 3. It passes its tests on a rented Windows machine. The calculator example works on a real PC |
| macOS | Not built yet. The app says so and ends |

**On Windows,** `lidra build todo.lid` writes a folder, `todo_window`, of about 56 MB. It holds your program and Microsoft’s files, so hand out the whole folder. The first build downloads about 60 MB.

**What doesn’t work here yet:**

- Films and sounds
- Dragging things, and choosing or dropping files
- Views drawn by JavaScript, such as the camera

`lidra check` refuses these, and names the line. Use `page` for them. Some finishing touches, such as blur, are left out without an error.

## On an Android phone

The same views become an app that you install, with the phone’s own buttons and fields. You only name the place:

```
app Todo for Todo on phone, window
```

The app is machine code, with no web page inside.

| Command | What it does |
| --- | --- |
| `lidra run todo.lid --on phone` | Puts it on the phone you plugged in, and opens it. What it prints shows in your terminal |
| `lidra run todo.lid --on phone --phone "Pixel 9"` | Picks one, if you have several |
| `lidra build todo.lid --android` | Writes `todo.apk` to hand out, and `todo.aab` for Google Play |
| `lidra run todo.lid`, on Linux | Opens it in a window of a phone’s size, if `phone` is the first place in the line |

**What you need:** Java, and Android’s build tools, which come with Android Studio. Lidra says which part is missing. Your phone needs Android 10 or newer.

**Keep your key.** The first `--android` build makes a key that signs your apps, and says where it is. Phones only take a new version that is signed with the same key, so keep a copy.

Lidra’s apps were tried on a simulated phone, not on a real one yet.

### Its name and icon

To hand your app out, add these lines to `packages.lid`. To try it, you don’t need them.

```
packages for Todo
  app "com.example.todo" 1.2.0
    name "To do"
    icon "art/icon.png"
```

- **The first text** tells your app from all others. Never change it once the app is out.
- **The icon** is one square PNG picture, at least 1024 points wide. Lidra makes the sizes that a phone wants.

### When the phone closes the app

Phones close apps to free memory. Yours comes back on the same screen, with half-typed words still there. You write nothing for it. If you close the app yourself, it starts afresh, with what it saved.

`SetAside` tests this without a phone:

```
test draft_kept: doing [
  Type(into: "New task", text: "Milk"),
  SetAside,
] shows ["New task: Milk"]
```

### What doesn’t work on a phone

- Libraries of other languages. For C, Rust and Go this comes later.
- The camera, and other views that a package brings. They come later too.
- Films and sounds
- Dragging things, and choosing or dropping files
- Starting other programs
- Serving web pages, and MCP

`lidra check` says so, and names the line.

```
shop.lid:6:1: zlib is in machine code, which Lidra does not build for phones yet
  import zlib_version from c "zlib" for Shop
```

## Tabs, choices, days and kinds of field

Four elements for common things. They work on a page, in a window, in a terminal and on Android.

```
Tabs(tabs: [
  Tab(label: "Tasks", selected: place == Tasks, press: show(Tasks)),
  Tab(label: "Settings", selected: place == Settings, press: show(Settings)),
]) {
  match place {
    Tasks => TaskList(todo)
    Settings => SettingsForm(todo)
  }
}
Choice(label: "Repeat", options: ["Never", "Daily"], chosen: task.repeat, change: repeat)
DayField(label: "Due", day: task.due, change: due)
Field(label: "Password", text: draft, change: Some(typed), kind: Secret)
```

Each place draws them its own way. This is an Android phone:

| Element | Phone | Page and window | Terminal |
| --- | --- | --- | --- |
| `Tabs` | A bar at the bottom | A row at the top, or down the side when there is room | A row at the top |
| `Choice` | The phone’s own picker | A drop-down | A menu |
| `DayField` | The phone’s calendar | The browser’s date field | You type `2026-12-26` |
| `Field(kind: ...)` | The keyboard that fits | The browser’s field of that kind | `Secret` shows dots |

The kinds are `Plain`, `Email`, `Number`, `Phone`, `WebAddress` and `Secret`.

- **One tab is always chosen.** A tab with a picture is `Pictured(label: ..., selected: ..., press: ..., picture: ...)`. On Android, more than five tabs stand in a row that moves.
- **A `Choice` gives text.** What is chosen must be one of its options.
- **A `DayField` gives a `Date`.** Its `day` is a `Date`, or `None` while nothing is chosen. If your app refuses a day, the old one comes back.
- **A `Secret` stays secret.** A test and a screen reader only learn that it is hidden. While one is on a phone’s screen, nobody can take a screenshot, and Lidra writes nothing down for when the phone closes the app.

A test chooses with `Pick`, and types a day with `Type`:

```
test doing [
  Pick(label: "Repeat", option: "Daily"),
  Type(into: "Due", text: "2026-12-26"),
] shows ["Repeat: Daily", "Due: 2026-12-26"]
```

## On iPhones (not built yet)

An app `on phone` will run here too, with no change to its code. `lidra build todo.lid --iphone` will write the folder `todo_iphone`, which a Mac builds.

|  | Android | iPhone |
| --- | --- | --- |
| Builds on | Any computer | A Mac, your own or a hosted one |
| Try it on your phone | Free | Free, but the app stops after 7 days until you build it again |
| Put it in the store | Needs a Google Play account | Needs Apple’s program, 99 US dollars a year |
| Oldest system | Android 10 | iOS 17 |

## Views drawn by JavaScript

Some things need JavaScript to draw them, such as a map, a chart or a 3D scene. You put that JavaScript in a file, and use it like any other view:

```
import view Stars(
  label: Text,
  count: Int,
  tell: fn(Int) -> Action,
) from file "stars.js" for Review
```

```
Stars(
  label: "Your stars",
  count: review.count,
  tell: fn(n) { rate(n) },
  look: [Height(40)],
)
```

The file `stars.js` has one function, `view`. This one shows five stars, and tells Lidra which one was pressed:

```
export function view(place) {
  let now
  const stars = [1, 2, 3, 4, 5].map((n) => {
    const star = document.createElement('button')
    star.onclick = () => now.tell(n)
    place.node.append(star)
    return star
  })
  return {
    show(inputs) {
      now = inputs
      stars.forEach((star, at) => { star.textContent = at < now.count ? '★' : '☆' })
    },
    gone() {},
  }
}
```

| Part | What it is |
| --- | --- |
| `place.node` | Where the file draws |
| `show(inputs)` | Runs at first, and again when an input changed |
| `gone()` | Runs when the view is no longer shown |
| `label` | Always needed. A screen reader says it |

- **It runs in a frame of its own.** The browser keeps it off the network and away from your files. The frame may use the graphics card.
- **It has to ask for a device.** Add a line under the import, such as `device "camera" "To see who is at the door."`. The browser then asks the person too. Without the line, the browser refuses.
- **A test runs no JavaScript.** The step `Hears` says what the view would have told Lidra:

```
test doing [Hears(
  label: "Your stars",
  input: "tell",
  value: "4",
)] shows ["You gave 4"]
```

**Limits:**

- A view that asks for a device can also reach the rest of your page. Browsers give a camera only to a frame that can. So this guards against accidents, not against harmful code.
- It works on web pages, not in a terminal.
- Such a view can’t use the network yet, so a map that loads its pictures from a site has to wait.
- It was tried in Chromium only, not in Firefox or Safari.

## Views from a package

A package can share a view that is drawn by JavaScript. So a camera or a 3D scene doesn’t have to be part of Lidra. Two such packages exist:

| Package | What it shows |
| --- | --- |
| `codercoco-studios/camera` | What the camera sees, with a button that takes a picture |
| `codercoco-studios/animation` | A Lottie file: an animation made in a design tool |

### Use the camera

```
import CameraView, Which, Seen, takes from lidra "codercoco-studios/camera" for Photos
  device "camera" "People photograph the parcel at the door."
```

```
CameraView(
  label: "Front door",
  which: BackCamera,
  tell: fn(seen) { heard(seen) },
)
```

`FrontCamera` looks at the person, and `BackCamera` looks away from them. `tell` hears what happens:

```
action heard(seen: Seen) {
  note = match seen {
    Started => "Ready"
    Took(picture) => "Picture: {picture.count} bytes"
    Failed(why) => "No camera: {why}"
  }
}
```

- **You allow each device.** Without the `device` line in your program, `lidra check` refuses. So a new version can’t quietly start using the microphone. The browser asks the person too.
- **A picture** is the bytes of a JPEG.
- **Tests need no camera.** The package gives you steps for that: `starts`, `takes` and `fails_to_show`.

```
test doing [takes(
  label: "Front door",
  picture: "four".bytes,
)] shows ["Picture: 4 bytes"]
```

### Play a Lottie file

```
import Animation from lidra "codercoco-studios/animation" for Photos
import party from file "party.lottie"
```

```
Animation(label: "Balloons", file: party.bytes, look: [Height(200)])
```

It plays again and again. `again: false` plays it once, and `playing: false` stops it. For people who asked for less motion, it stands still.

### Share a view of your own

Write `export` before the import. The camera package has this:

```
export type Which = FrontCamera | BackCamera

export type Seen = Started | Took(picture: Bytes) | Failed(why: Text)

export import view CameraView(
  label: Text,
  which: Which,
  tell: fn(Seen) -> Action,
) from file "camera.js" for Camera
  device "camera" "It shows what the camera sees, and takes a picture at a press."
```

**Limits:**

- The two packages aren’t on GitHub yet. Until then, copy their folders from Lidra’s own `packages` folder, and name the folder in your `packages.lid`:

```
packages for Photos
  lidra "codercoco-studios/camera" 1.0.0 from "packages/camera"
```

- They work on web pages only, and were tried in Chromium only.
- 3D has no package yet. It will be a separate project, built with Lidra.

## Later (not built yet)

- The app on iPhones, as described above, and with the own buttons of macOS
- Very long lists that build only the rows you see

Not designed yet: notifications, location, Bluetooth, video calls, printing and several windows.
