---
prefix: BRING
---
# Views that a package brings

Status: approved by the owner, the camera moving out included.

## Context and Design Philosophy

Some things that a page can show are not for everyone: a camera, a 3D scene, a map, an
animation from a design tool. They belong in packages and not in the language. For that a
package must be able to bring JavaScript that draws, and to ask for a device. This design
gives both, and nothing in it names a camera, a map or a graphics card.

The JavaScript draws in a frame of its own. It gets plain data, and reports plain
data back. So the program stays testable without it, and the browser itself holds it to
what was agreed.

## Bringing one

```
type Which = FrontCamera | BackCamera
type Seen = Started | Took(picture: Bytes) | Failed(why: Text)

export import view CameraView(
  label: Text,
  which: Which,
  tell: fn(Seen) -> Action,
) from file "camera.js" for Camera
  device "camera" "It shows what the camera sees, and takes a picture at a press."
```

```js
export function view(place) {
  const film = document.createElement('video')
  place.node.append(film)
  return {
    show(inputs) { /* at first, and whenever an input has changed */ },
    gone() { /* no longer shown */ },
  }
}
```

- **Used like any view**: `CameraView(label: "Front door", which: BackCamera, tell: fn(seen) { heard(seen) })`.
  It takes a `look` too, which applies to its frame.
- **`label` is required.** `read()` gives it, and a screen reader says it before what is inside.
- **Inputs** are data, or a function from one value to an `Action`. The JavaScript gets data as JSON gives it,
  except that an input which is itself `Bytes` or `List<Float32>` arrives as `Uint8Array` or `Float32Array`. An input is sent
  again only when it changed, so a scene with a million numbers is sent once.
- **`inputs.tell({ Took: { picture } })`** calls a function. Its value is checked against the type. One that does
  not fit is not handed on, and the view shows a notice that says what was wrong.
- **`place.colors`** are the theme's, such as `place.colors.accent`, for light or dark as the page is now. When that
  changes, `show` is called again.
- **It loads anew** when the element moves to another place on the page, as browsers do with frames. What it must keep
  belongs in the program's state.
- **The file may import npm packages** that `packages.lid` lists. The build puts all into one file, as
  for [JavaScript libraries in a page](../webjs/webjs-design.md), with esbuild, fetched once for the machine.

## What it can reach

| | No `device` line | With `device "camera"` |
|---|---|---|
| Draw in its own frame, the graphics card included | Yes | Yes |
| The camera, after the person agrees | No | Yes |
| Any other device | No | No |
| The network, files, what the browser keeps for the site | No | No network and no files |
| The rest of the page | No | Not hindered |

**The browser holds it to this**, and not Lidra's own checks. In a trial in Chromium [T1] a closed frame was refused
the camera, the network, the page around it and stored data. It could use the graphics card.

**A device opens the frame a little.** Browsers give a device only to a frame that counts as part of the same site,
and such a frame can also reach the page around it. So a `device` line guards against accidents and not
against malice, as `access` does for libraries in Node.

**The program says it again.** The name in quotes is the browser's own: `camera`, `microphone`, `geolocation`. A
program that imports the package repeats the line, and `lidra check` refuses it until it does:

```
import CameraView, Which, Seen from lidra "ann/camera" for Photos
  device "camera" "People photograph the parcel at the door."
```

A new version of the package cannot begin to ask for a device without that. This is the rule that
[publishing](../publishing/publishing-design.md) has for `access`.

## In a test

Nothing of the JavaScript runs. The step `Hears(label:, input:, value:)` stands in for it, with the
value as JSON. A package offers steps in its own words:

```
export fn takes(label: Text, picture: Bytes) -> Step {
  Hears(label, input: "tell", value: Json.write(Took(picture)))
}
```

## Where it shows

A page has it. A terminal has not, so it is substance there. A layer with no browser in it shows the label and a
notice, unless the package brings a view for that layer, which is not designed yet.

## What moves out

| Package | Brings | In the standard library |
|---|---|---|
| Camera, in `packages/camera` | `CameraView`, `Which`, `Seen` and the steps `starts`, `takes` and `fails_to_show` | No camera and no microphone |
| Animation, in `packages/animation` | `Animation(label:, file:, playing:, again:)`, which plays Lottie files with `lottie-web` | [Longer motion](../longer/longer-design.md) only |
| 3D, a project of its own | Scenes, and later more | None. What was worked out is in [surface](../surface/surface-design.md) |

## Phases

1. `import view ... from file` and the step `Hears`. A program can use a file of its own at once.
2. `device`, and the camera as a package in a folder.
3. The animation player as a package in a folder.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the JavaScript runs | A frame of its own | In the page itself | It could change what other views show, and nothing would hold it back |
| | | In the program's worker | It cannot draw on the page there |
| What is named | A file with a function `view` | An npm package itself | None has this shape, so a few lines must join the two. They belong to the package, where they can be read |
| Devices | The browser's names, in quotes | A type for each, given to `main` | The language would have to know every device |
| | | One word for all of them | A map that wants the person's place would get the camera too |
| A frame with a device | Part of the site | Closed, with the page handing over the pictures | Lidra's page would need code for each device, which is what this takes away |
| Joining a 3D scene | Inputs, with long lists as bytes | A way to call the card from Lidra | Many calls for each picture. The package can keep its own form of a scene |

## Open Questions & Future Decisions

### Deferred
1. The network for such a view, as map tiles need.
2. Views for layers with no browser.
3. A view that asks for each picture as a `Drawing` with `frame` does.
4. A view that opens over the page, outside its frame.

## References

- T1: [docs/trials/views/frame.js](../../trials/views/frame.js). Chromium on Linux with a made-up camera. Firefox and
  Safari have not been tried.
