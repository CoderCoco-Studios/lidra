---
title: Views from a package
summary: Using views that a package brings, with the camera and Lottie animation packages as examples, device lines, test steps, and sharing your own view.
---

A package can bring a view. Underneath, such a view is [drawn by JavaScript](javascript-views.md), but you do not see the JavaScript: you import the view from the package and use it like an element. This is how Lidra has a camera and plays animations from design tools without either being part of the language.

Two such packages exist in Lidra 0.2.0:

| Package | Brings | Shows |
| --- | --- | --- |
| `codercoco-studios/camera` | `CameraView`, the types `Which` and `Seen`, the steps `starts`, `takes` and `fails_to_show` | What a camera sees, with a button that takes a picture |
| `codercoco-studios/animation` | `Animation` | A Lottie file: an animation made in a design tool |

This page shows how to use both, and how to write a package that brings a view of your own.

:::why
A camera, a map, a 3D scene and an animation player are large, and few programs need each one. In the standard library, every program would carry them and the language would have to name every device. As packages, a program takes the ones it uses, and anyone can write another.
:::

## Getting the packages

Both packages are in the `packages` folder of Lidra's repository. Copy the folder of the one you want beside your program, and name it in [the project file](../packages/project-file.md) with `from`:

```lidra
project Parcel
  lidra "codercoco-studios/camera" 1.0.0 from "packages/camera"
```

[Packages written in Lidra](../packages/lidra-packages.md) explains the line. A package that nothing imports is reported: "nothing imports codercoco-studios/animation".

## Use the camera

The file `parcel.lid` shows the back camera and says how large each picture is:

```lidra
goal Parcel "Photograph a parcel at the door, and say how large the picture is."
  rule says_why "When there is no camera, the screen says why."

app Parcel for Parcel
  state note: Text = "Waiting for the camera"
  state taken: Int = 0

import CameraView,
  Which,
  Seen,
  starts,
  takes,
  fails_to_show from lidra "codercoco-studios/camera" for Parcel
  device "camera" "People photograph the parcel at the door."

action heard(seen: Seen)
  keeps says_why
{
  note = match seen {
    Started => "Ready"
    Took(picture) => "Picture: {picture.count} bytes"
    Failed(why) => "No camera: {why}"
  }
  if seen is Took { taken += 1 }
}

view Front(parcel: Parcel) {
  Page(title: "Parcel") {
    CameraView(
      label: "Front door",
      which: BackCamera,
      tell: fn(seen) { heard(seen) },
      look: [Height(320)],
    )
    Words(parcel.note)
    Words("{parcel.taken} taken", tone: Quiet)
  }
}

fn main(screen: Screen) { screen.run(Front) }
```

```console
$ lidra check parcel.lid
OK: 1 goal, 1 function, 1 action, 1 view, 4 tests (4 run)
Layers: page yes. terminal no: a view drawn by JavaScript (parcel.lid:29). window no: a view drawn by JavaScript (parcel.lid:29). phone no: a view drawn by JavaScript (parcel.lid:29). native window no: a view drawn by JavaScript (parcel.lid:29).
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (parcel.lid:4).
```

`CameraView` takes these inputs, and a `look` like every view:

| Input | Type | Meaning |
| --- | --- | --- |
| `label` | `Text` | What the camera is for. A screen reader says it, and it is shown with the reason when the camera cannot be |
| `which` | `Which` | `FrontCamera` looks at the person, `BackCamera` away from them. On a machine without the one asked for, the camera there is used |
| `tell` | `fn(Seen) -> Action` | Told what happens |

```lidra
type Which = FrontCamera | BackCamera
type Seen = Started | Took(picture: Bytes) | Failed(why: Text)
```

| `Seen` | When |
| --- | --- |
| `Started` | The person agreed, and the camera is showing |
| `Took(picture)` | The button in the view was pressed. `picture` is the bytes of a JPEG, as large as the camera gives, and not mirrored |
| `Failed(why)` | The person refused, there is no camera, it could not be opened, or it stopped. The view shows its label and the reason in place of the camera |

What the view does by itself:

- It draws the picture and a button, `Take picture`. The front camera is shown mirrored, as a mirror would show it. The picture it takes is not mirrored.
- The camera is off as soon as the view is no longer shown, also when the person agrees only after that.
- A browser gives a page a camera only when the page came over HTTPS or from the same machine. Otherwise the view tells `Failed`.

To show a picture again, keep its bytes in the state. To store it, write the bytes with the [`Files`](../library/files.md) access.

### You allow each device

The import carries a `device` line: the browser's name for the device, and your reason for using it.

```lidra
import CameraView,
  Which,
  Seen,
  starts,
  takes,
  fails_to_show from lidra "codercoco-studios/camera" for Parcel
  device "camera" "People photograph the parcel at the door."
```

The package's own import has such a line, and a program that imports the view repeats it in its own words. Without it, `lidra check` refuses the import and shows the line to add:

```lidra
import CameraView, Which, Seen from lidra "codercoco-studios/camera" for Door
```

```console
$ lidra check door.lid
door.lid:6:1: codercoco-studios/camera brings CameraView, which may use the camera, so this import has to allow it
  import CameraView, Which, Seen from lidra "codercoco-studios/camera" for Door
  ^
  try: device "camera" "It shows what the camera sees, and takes a picture at a press."
  goal Door: Show who is at the door.
```

So a new version of a package cannot quietly begin to use the microphone: your program would stop checking until you allow it. The browser asks the person too, when the view first appears.

`lidra intent` lists each device with its reason and the package that asks for it:

```console
$ lidra intent parcel.lid | tail -3
view CameraView of codercoco-studios/camera/camera.lid may use the camera: It shows what the camera sees, and takes a picture at a press.
packages
  lidra codercoco-studios/camera 1.0.0 for Parcel
```

### Tests need no camera

A test runs no JavaScript and opens no camera. The package offers steps that send what a camera would:

| Step | Sends |
| --- | --- |
| `starts(label:)` | `Started` |
| `takes(label:, picture:)` | `Took(picture)` |
| `fails_to_show(label:, why:)` | `Failed(why)` |

```lidra
test Front(Parcel()).read() == [
  "Parcel",
  "Front door",
  "Waiting for the camera",
  "0 taken",
]
test doing [starts(label: "Front door")] shows ["Ready"]
test doing [takes(label: "Front door", picture: "four".bytes)] shows [
  "Picture: 4 bytes",
  "1 taken",
]
test says_why: doing [fails_to_show(
  label: "Front door",
  why: "there is no camera here",
)] shows ["No camera: there is no camera here"]
```

Each is a function that gives a [`Step`](testing.md#steps), so it stands in a `doing` list beside `Press` and `Type`. Import the steps along with the view.

## Play a Lottie file

Lottie is a file format for animations that designers make in tools such as After Effects. The `animation` package plays such a file. The file `party.lid`:

```lidra
goal Party "Play an animation, and let the person stop it."

app Party for Party
  state playing: Bool = true

import Animation from lidra "codercoco-studios/animation" for Party
import slide from file "slide.lottie"

action turn() { playing = not playing }

view Front(party: Party) {
  Page(title: "Party") {
    Animation(
      label: "A sliding square",
      file: slide.bytes,
      playing: party.playing,
      look: [Width(200), Height(100)],
    )
    Button(
      label: if party.playing { "Stop" } else { "Play" },
      press: turn(),
    )
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Party()).read() == ["Party", "A sliding square", "Stop"]
test doing [Press("Stop")] shows ["A sliding square", "Play"]
```

`import slide from file "slide.lottie"` packs the file into the program, and `slide.bytes` gives its bytes.

| Input | Type | Default | Meaning |
| --- | --- | --- | --- |
| `label` | `Text` | | What the animation shows, for someone who cannot see it |
| `file` | `Bytes` | | A Lottie file: its JSON, or a `.lottie` file, which holds the JSON and its pictures in a zip |
| `playing` | `Bool` | `true` | Whether it plays. When it turns false the animation stops where it is. When it turns true it goes on from there, or from the start if it had come to its end |
| `again` | `Bool` | `true` | Whether it plays again and again. With `false` it plays once and rests on its last picture |

- **Less motion.** While the person's system asks for less motion, the animation shows its last picture and stands still.
- **No code from the file runs.** A Lottie file can hold JavaScript expressions that work out parts of the animation. The package plays the file without that part, since a file could otherwise hold any code.
- **A wrong file** shows the label and "this file is not a Lottie animation" in place of the animation.
- **No device.** The package asks for none, so the import needs no `device` line.

The package uses two npm packages, `lottie-web` and `fflate`. The first `lidra check` of a program that imports it fetches them:

```text
Fetching fflate 0.8.4, lottie-web 5.13.0
```

For movement between two looks of an element, you do not need a file: see [Motion](motion.md).

## Share a view of your own

A package brings a view by writing `export` before an `import view`. The folder `packages/stars` holds a package with three files.

`stars.lid`, a module that exports the view and a step for tests:

```lidra
goal Stars "Let a person rate something with one to five stars."
  choice five "There are always five stars. A count lost: ratings would not compare between apps."

module Stars for Stars

export import view StarsView(
  label: Text,
  count: Int,
  tell: fn(Int) -> Action,
) from file "stars.js" for Stars

export fn rates(label: Text, stars: Int) -> Step {
  Hears(label, input: "tell", value: Json.write(stars))
}
test rates(label: "Your stars", stars: 4) == Hears(
  label: "Your stars",
  input: "tell",
  value: "4",
)
```

`stars.js`, the file that draws, as on [Views drawn by JavaScript](javascript-views.md#a-view-from-a-file). And the project file, which gives the package its name and version:

```lidra
project Stars
  publishes "example/stars" 1.0.0
    license "MIT"
  needs lidra 0.2
```

A program names the package in its own project file and imports what it uses:

```lidra
goal Rating "Rate a film."

app Rating for Rating
  state count: Int = 0

import StarsView, rates from lidra "example/stars" for Rating

action rate(stars: Int) { count = stars }

view Front(rating: Rating) {
  Page(title: "Rating") {
    StarsView(
      label: "Your stars",
      count: rating.count,
      tell: rate,
      look: [Height(40)],
    )
    Words("You gave {rating.count}")
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [rates(label: "Your stars", stars: 4)] shows ["You gave 4"]
```

```console
$ lidra check rating.lid
OK: 1 goal, 1 function, 1 action, 1 view, 1 test (1 run)
Layers: page yes. terminal no: a view drawn by JavaScript (rating.lid:12). window no: a view drawn by JavaScript (rating.lid:12). phone no: a view drawn by JavaScript (rating.lid:12). native window no: a view drawn by JavaScript (rating.lid:12).
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (rating.lid:3).
```

What makes a view good to share:

| Do | Why |
| --- | --- |
| Export the types of its inputs | The program needs `Which` and `Seen` to call the view and to match on what it is told |
| Export steps for tests, as functions that give a `Hears` step | The program's tests then speak in the package's words, and do not depend on how the view reports |
| Give each `device` line an honest reason | The program's author reads it when `lidra check` shows the line to add |
| Give inputs defaults where one value suits most programs | `Animation` is used with only a label and a file |
| Report every failure with a function input | The program can show it. A view that fails silently leaves a blank |
| List npm packages in the package's project file | The build fetches them and puts all into one file |

[Publishing a package](../packages/publishing.md) covers versions and publishing, and [What a package can do](../packages/security.md) what a program allows a package.

## Limits

- Views from a package are drawn by JavaScript, so they show on a page in a browser only. `lidra check` reports `no` for a window, a terminal, a phone and a native window.
- Such a view cannot use the network.
- Both packages were tried in Chromium. Firefox and Safari have not been tried.

:::planned
Lidra 0.2.0 has no package for three-dimensional scenes. It is designed as a project of its own, built with Lidra, on top of views that a package brings. Today a package can draw with the graphics card in its own JavaScript.
:::

## Common mistakes

| Mistake | Message, or what happens |
| --- | --- |
| Importing `CameraView` without a `device` line | "codercoco-studios/camera brings CameraView, which may use the camera, so this import has to allow it" |
| Importing the view but not its types | `Seen` and `BackCamera` are not known. Import `Which` and `Seen` too |
| Listing a package that nothing imports | "nothing imports codercoco-studios/animation", with the command that removes it |
| Expecting a picture when the page did not come over HTTPS | The view tells `Failed`, and shows why |
| Listing `window` or `terminal` for an app with a `CameraView` | The checker refuses the app and names the line |

## See also

- [Views drawn by JavaScript](javascript-views.md), for the contract a package's JavaScript keeps
- [Packages written in Lidra](../packages/lidra-packages.md)
- [The project file](../packages/project-file.md)
- [What a package can do](../packages/security.md)
- [Motion](motion.md), for movement without a file
- Next: [Testing a screen](testing.md)
