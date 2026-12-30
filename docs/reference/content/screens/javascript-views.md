---
title: Views drawn by JavaScript
summary: Declaring a view that a JavaScript file draws with import view, the contract of the JavaScript side, devices, what the frame can reach, and testing with Hears.
---

Some things need JavaScript to draw them: a map, a signature pad, a chart from an existing library, a scene drawn by the graphics card, the picture from a camera. Lidra's [elements](elements.md) and [`Drawing`](drawing.md) do not cover these, and they do not have to. You put the JavaScript in a file, declare it with `import view`, and use it like any other view.

The JavaScript draws in a frame of its own. It is given plain data and reports plain data back. So the rest of the program stays testable without it, and the browser itself holds it to what was agreed.

## A view from a file

The file `review.lid` shows five stars that a file `stars.js` draws:

```lidra
goal Review "Rate something from one to five stars."
  rule in_range "A rating is from 1 to 5."

app Review for Review
  state count: Int = 0

import view Stars(
  label: Text,
  count: Int,
  tell: fn(Int) -> Action,
) from file "stars.js" for Review

error OutOfRange "A rating is from 1 to 5."

action rate(stars: Int) fails OutOfRange
  keeps in_range
{
  if stars < 1 or stars > 5 { fail OutOfRange }
  count = stars
}

view Front(review: Review) {
  Page(title: "Review") {
    Stars(
      label: "Your stars",
      count: review.count,
      tell: fn(n) { rate(n) },
      look: [Height(40)],
    )
    Words(if review.count == 0 {
      "Not rated yet"
    } else {
      "You gave {review.count}"
    })
  }
}

fn main(screen: Screen) { screen.run(Front) }
```

The file `stars.js` lies beside it:

```js
// Draws five stars, and tells Lidra which one was pressed.
export function view(place) {
  let now
  const stars = [1, 2, 3, 4, 5].map((n) => {
    const star = document.createElement('button')
    star.style.color = place.colors.accent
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

`lidra check` reads the JavaScript too, and reports where the program can be shown:

```console
$ lidra check review.lid
OK: 1 goal, 1 function, 1 action, 2 views, 3 tests (3 run)
Layers: page yes. terminal no: a view drawn by JavaScript (review.lid:24). window no: a view drawn by JavaScript (review.lid:24). phone no: a view drawn by JavaScript (review.lid:24). native window no: a view drawn by JavaScript (review.lid:24).
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (review.lid:4).
```

### The declaration

```lidra
import view Stars(
  label: Text,
  count: Int,
  tell: fn(Int) -> Action,
) from file "stars.js" for Review
```

`import view Name(inputs) from file "path" for Goal` declares a view named `Name`. The path is relative to the Lidra file. The declaration lists the inputs and their types, and that list is the whole contract between the two languages.

| Rule | Why |
| --- | --- |
| One input is `label: Text` | A screen reader says it before what is inside, and `read()` gives it. The view also takes a `look`, without declaring one, which applies to its frame |
| Every other input is data, or a function from one value of data to an `Action` | Only data can cross to JavaScript. A function is how the JavaScript reports back |
| The file exports a function `view` | That is what Lidra calls |
| The file needs nothing a page lacks | It runs in a browser, so a part of Node cannot be imported |

"Data" is what [JSON](../library/json.md) can carry: numbers, text, booleans, lists, maps, records, choice types and options of those. An access such as `Screen`, and a function of two values, are not:

```lidra
import view Dial(
  level: Int,
  screen: Screen,
  tell: fn(Int, Int) -> Action,
) from file "bad.js" for Broken
  device "webcam" "To look at the dial."
```

```console
$ lidra check broken.lid
broken.lid:6:13: Dial needs an input label: Text, which tells people who cannot see it what it is
  import view Dial(
              ^
  goal Broken: Show a dial.
broken.lid:8:3: screen is a Screen, and JavaScript is given only data, or a function from one value of data to an Action
    screen: Screen,
    ^
  goal Broken: Show a dial.
broken.lid:9:3: tell is a function, and JavaScript is given only data, or a function from one value of data to an Action
    tell: fn(Int, Int) -> Action,
    ^
  goal Broken: Show a dial.
broken.lid:9:9: a function type with 2 values names each one, such as fn(count: Int, size: Int)
    tell: fn(Int, Int) -> Action,
          ^
  goal Broken: Show a dial.
broken.lid:11:10: no browser has a device called webcam
    device "webcam" "To look at the dial."
           ^
  it has camera, microphone, geolocation, accelerometer, gyroscope, magnetometer, bluetooth, usb, serial, hid, midi, gamepad, display-capture, xr-spatial-tracking
  goal Broken: Show a dial.
```

The file is checked as well. A file with no function `view` is refused with "it has no function view to call", and one that imports `node:fs` with "That is a part of Node, which no page has".

The view is used like any view, and it is built into the program only if some view uses it.

## The JavaScript side

The file exports one function:

```js
export function view(place) {
  // Runs once, when the view first appears. Build the DOM here.
  return {
    show(inputs) { /* at first, and again whenever an input has changed */ },
    gone() { /* the view is no longer shown: stop timers, let go of devices */ },
  }
}
```

| Part | What it is |
| --- | --- |
| `place.node` | The element to draw in: the body of the view's own frame. The frame is as large as the view's `look` makes it |
| `place.colors` | The theme's colors for light or dark as the page is now, as text such as `#0B57D0`: `paper`, `panel`, `well`, `accent`, `alert`, `ink`, `soft`. When the mode changes, `show` is called again |
| `show(inputs)` | Called with all inputs at first, and again with all of them when one has changed |
| `gone()` | Called when the view is no longer shown. The frame is taken away afterward, which turns its devices off |

Both functions may be left out. If the JavaScript throws, the page shows the view's label and what went wrong in the view's place, and the program goes on.

### Inputs

`inputs` holds one property for each declared input but `label`, by its Lidra name.

| Lidra type | In JavaScript |
| --- | --- |
| `Int`, `Float`, `Decimal` and the other numbers | A number |
| `Text`, `Bool` | A string, a boolean |
| `List<T>`, `Set<T>`, `Map<Text, T>` | An array, an array, an object |
| A record | An object with its fields |
| A choice type | A case with no fields is its name as a string, `"Cleared"`. A case with fields is an object with one property, `{ Picked: { at: 2, loud: 1 } }` |
| `Option<T>` | The value. `None` is `null`, or a field left out of a record |
| `Bytes` inside a record or a list | Text in base64 |
| An input that is itself `Bytes` | A `Uint8Array` |
| An input that is itself `List<Float32>` | A `Float32Array` |
| `fn(T) -> Action` | A function of one value |

The shapes are those of [`Json.write`](../library/json.md#how-each-type-is-written), with two additions for large data: an input whose own type is `Bytes` or `List<Float32>` arrives as a typed array, and an input is sent again only when it changed. A scene of a million numbers is sent once.

### Telling Lidra

Calling a function input reports back: `now.tell(4)` in `stars.js`. The value is read as JSON and checked against the type the declaration gives. If it fits, the program handles the action that the function gives for it, as one [step](overview.md#one-step-all-or-nothing). If it does not fit, nothing is handed on, and the view shows a notice that says what was wrong.

The file `scope.lid` shows the richer types. It hands a view a `List<Float32>` and a record, and is told a choice type:

```lidra
type Pen {
  thick: Bool
  name: Text
}

type Told = Picked(at: Int, loud: Float32) | Cleared

import view Wave(
  label: Text,
  samples: List<Float32>,
  pen_set: Pen,
  tell: fn(Told) -> Action,
) from file "wave.js" for Scope

```

```js
// Draws samples as a line, and tells Lidra where the pointer pressed.
export function view(place) {
  const canvas = document.createElement('canvas')
  place.node.append(canvas)
  let now
  canvas.onclick = (event) => {
    if (!now) return
    const at = Math.floor((event.offsetX / canvas.clientWidth) * now.samples.length)
    now.tell({ Picked: { at, loud: now.samples[at] } })
  }
  canvas.ondblclick = () => now && now.tell('Cleared')
  return {
    show(inputs) {
      now = inputs
      canvas.width = place.node.clientWidth
      canvas.height = place.node.clientHeight
      const pen = canvas.getContext('2d')
      pen.strokeStyle = now.pen_set.thick ? place.colors.accent : place.colors.ink
      pen.lineWidth = now.pen_set.thick ? 3 : 1
      pen.beginPath()
      now.samples.forEach((loud, at) => {
        pen.lineTo((at / now.samples.length) * canvas.width, (0.5 - loud / 2) * canvas.height)
      })
      pen.stroke()
    },
    gone() {},
  }
}
```

A `Uint8Array` passed to a function arrives in Lidra as `Bytes`.

### What it must not assume

- **It loads anew when the element moves** to another place on the page, as browsers do with frames. Whatever must survive belongs in the program's state, handed back in as an input.
- **It keeps no secrets from the program.** Everything the view knows came in through `show`.
- **It has no clock that the program can see.** What the program should react to is reported with a function.

### Using npm packages

The file may import npm packages that [the project file](../packages/project-file.md) lists. The build puts the file and what it imports into one file. [JavaScript libraries in pages and .wasm files](../platforms/javascript-in-wasm.md) describes how packages are listed and bundled.

## What the JavaScript can reach

Each view drawn by JavaScript runs in a frame of its own, and the browser enforces the limits.

| | No `device` line | With a `device` line |
| --- | --- | --- |
| Draw in its own frame, the graphics card and WebAssembly included | Yes | Yes |
| The device it names, after the person agrees | No | Yes |
| Any other device | No | No |
| The network | No | No |
| Files, and what the browser stores for the site | No | No network and no files |
| The rest of the page | No | Not hindered |

The frame is a sandboxed `iframe` that may run scripts and nothing else. Its content policy allows no connection to any server, so it cannot fetch, load a remote script, or send anything away. Every device is switched off for it.

:::why
JavaScript that ran in the page itself could change what other views show, read what the person types elsewhere, and nothing would hold it back. In a frame it can draw, and it can talk to the program through the declared inputs. The declaration is short enough to read, and it is all there is.
:::

:::warning
A view with a `device` line can also reach the page around it. Browsers give a device only to a frame that counts as part of the same site, and such a frame is not sealed off. A `device` line therefore guards against accidents and not against harmful code. Read the JavaScript of a view that asks for a device, or trust who wrote it.
:::

A view cannot use the network in Lidra 0.2.0, so a map that loads its tiles from a server cannot be written this way yet. Data the view needs is fetched by the program, with its `Network` access, and handed in as an input.

## Devices

A view that uses a camera, a microphone or another device says so with a `device` line under its import: the browser's name for the device, and the reason in words.

```lidra
import view Level(
  label: Text,
  limit: Int,
  tell: fn(Int) -> Action,
  failed: fn(Text) -> Action,
) from file "level.js" for Noise
  device "microphone" "It measures how loud the room is. Nothing is recorded."
```

The browser then asks the person, and the JavaScript asks the browser in the usual way:

```js
// Shows how loud the microphone hears, as a bar, and tells Lidra when it is loud.
export function view(place) {
  const bar = document.createElement('div')
  bar.style.height = '100%'
  bar.style.background = place.colors.accent
  place.node.append(bar)
  let now, stream, timer
  navigator.mediaDevices.getUserMedia({ audio: true }).then((got) => {
    stream = got
    const sound = new AudioContext()
    const meter = sound.createAnalyser()
    sound.createMediaStreamSource(stream).connect(meter)
    const heard = new Uint8Array(meter.fftSize)
    timer = setInterval(() => {
      meter.getByteTimeDomainData(heard)
      const loud = Math.max(...heard) - 128
      bar.style.width = `${loud}%`
      if (now && loud > now.limit) now.tell(loud)
    }, 100)
  }, (why) => now && now.failed(String(why.message)))
  return {
    show(inputs) { now = inputs },
    gone() {
      clearInterval(timer)
      stream?.getTracks().forEach((track) => track.stop())
    },
  }
}
```

The names are the browser's own:

```text
camera, microphone, geolocation, accelerometer, gyroscope, magnetometer, bluetooth,
usb, serial, hid, midi, gamepad, display-capture, xr-spatial-tracking
```

Any other name is refused: "no browser has a device called webcam". A view may have several `device` lines.

`lidra intent` lists each device a program can use, with its reason:

```console
$ lidra intent noise.lid
goal Noise: Warn when the room gets loud.
app Noise
  state loudest: Int
  state trouble: Text
  action heard(loud: Int)
  action broke(why: Text)
view Level may use the microphone: It measures how loud the room is. Nothing is recorded.
```

A person may refuse, and a machine may have no such device. Report that to the program with a function, as `failed` does here, so that the screen can say so.

## Testing

A test runs no JavaScript. On a mock screen a view drawn by JavaScript is its label, and `read()` gives that label.

The step `Hears(label:, input:, value:)` stands in for the JavaScript. It calls the function input named `input` of the view with that label, with `value` read as JSON:

```lidra
test Front(Review()).read() == ["Review", "Your stars", "Not rated yet"]
test doing [Hears(
  label: "Your stars",
  input: "tell",
  value: "4",
)] shows ["You gave 4"]
test in_range: doing [Hears(
  label: "Your stars",
  input: "tell",
  value: "9",
)] shows ["A rating is from 1 to 5.", "Not rated yet"]
```

For a value that is not a bare number, write the JSON as text or make it with `Json.write`:

```lidra
test Json.write(Picked(
  at: 2,
  loud: 1,
)) == "\{\"Picked\":\{\"at\":2,\"loud\":1\}\}"
test Json.write(Pen(
  thick: true,
  name: "tone",
)) == "\{\"thick\":true,\"name\":\"tone\"\}"

test doing [Hears(
  label: "Wave",
  input: "tell",
  value: "\{\"Picked\":\{\"at\":2,\"loud\":1\}\}",
)] shows ["Sample 2"]
test doing [
  Hears(
    label: "Wave",
    input: "tell",
    value: Json.write(Picked(at: 2, loud: 1)),
  ),
  Hears(label: "Wave", input: "tell", value: "\"Cleared\""),
] shows ["Nothing picked"]
```

A step fails when the view, the function or the type does not fit:

```lidra
test doing [Hears(
  label: "Your stars",
  input: "tell",
  value: "\"four\"",
)] shows ["You gave 4"]
test doing [Hears(
  label: "Your stars",
  input: "rated",
  value: "4",
)] shows ["You gave 4"]
test doing [Hears(
  label: "Stars",
  input: "tell",
  value: "4",
)] shows ["You gave 4"]
```

```console
$ lidra check deaf.lid
deaf.lid:23:1: this test stopped before it finished
  test doing [Hears(
  ^
  Your stars cannot take this. tell was given what does not fit its type. the top: "four" is not a number
  goal Deaf: Rate something from one to five stars.
deaf.lid:28:1: this test stopped before it finished
  test doing [Hears(
  ^
  Your stars cannot take this. it has no function called rated
  goal Deaf: Rate something from one to five stars.
deaf.lid:33:1: this test stopped before it finished
  test doing [Hears(
  ^
  no view here that a file draws is called Stars. The screen has: Your stars
  goal Deaf: Rate something from one to five stars.
```

So the contract is tested from the Lidra side: every action the view can cause, with every shape of value. What the JavaScript draws is tested with the tools of JavaScript.

## Where it works

A view drawn by JavaScript is substance, and only a page in a browser has it:

| Place | A view drawn by JavaScript |
| --- | --- |
| `page` | Yes |
| `window` | No, in Lidra 0.2.0 |
| `terminal`, `phone`, `native window` | No |

`lidra check` reports `no` for the other places, and refuses an app whose app line lists one of them. An app that uses such a view and names no place opens in the browser.

:::note
Views drawn by JavaScript were tried in Chromium. Firefox and Safari have not been tried.
:::

## Common mistakes

| Mistake | Message, or what happens |
| --- | --- |
| No `label` among the inputs | "Dial needs an input label: Text, which tells people who cannot see it what it is" |
| An access or a function of two values as an input | "JavaScript is given only data, or a function from one value of data to an Action" |
| `export default` in place of `export function view` | "it has no function view to call" |
| Keeping state in the JavaScript and expecting it to survive | The frame loads anew when the element moves. Keep it in the program and hand it in |
| `fetch` in the JavaScript | The browser refuses it. Fetch in the program and hand the data in |
| Naming a type like one of Lidra's, such as `Settings` | "Lidra already has a type called Settings" |

## See also

- [Drawing, charts and games](drawing.md), for drawing without JavaScript
- [JSON](../library/json.md), for how each type is written
- [JavaScript libraries in pages and .wasm files](../platforms/javascript-in-wasm.md)
- [Testing a screen](testing.md), for `Hears`
- [What a package can do](../packages/security.md)
- Next: [Views from a package](package-views.md), for views that others wrote: the camera and Lottie
