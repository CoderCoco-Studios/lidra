---
prefix: SURF
---
# Surfaces

Status: not part of Lidra. At the owner's suggestion, 3D becomes a project of its
own, built with Lidra. This document is kept as a start for that project. What Lidra itself needs for it is in
[views that a package brings](../brought/brought-design.md).

## Context and Design Philosophy

A `Surface` is an element drawn by the graphics card: three dimensions, very large
scenes, and effects written as shaders. As a [drawing](../drawing/drawing-design.md)
gives shapes, a surface gives a scene: plain data that a function works out. A test
can compare it, and a [layer](../layers/layers-design.md) sends it to the card.

The shader is a WGSL file that the author writes and the program packs. Lidra reads
it while building, so a shader that is wrong, or data that does not fit it, is found
before anyone sees a black square.

## A surface

```
import cube from file "cube.wgsl"

view Front(orbit: Orbit) {
  Surface(
    label: "A turning cube",
    scene: fn(room) { scene(orbit.turn, room) },
  )
}

fn scene(turn: Decimal, room: Size) -> Scene {
  const eye = Matrix.eye(angle: 60, room)
  const place = Matrix.moved(x: 0, y: 0, z: -3).then(Matrix.turned(y: turn))
  Scene(passes: [
    Pass(clear: Some(Panel), draws: [
      Draw(
        shader: cube,
        corners: 36,
        data: [
          "sees": Numbers(eye.then(place).numbers),
          "sun": Numbers([0.45, 0.8, 0.39]),
          "corners": Numbers(cube_corners),
        ],
      ),
    ]),
  ])
}
```

| Type | Holds |
|---|---|
| `Scene` | `passes`, in order, and `over`: shapes of a drawing that lie on top |
| `Pass` | What to clear to, its `draws`, and `onto`: a name, when it makes a picture for a later pass and not the screen |
| `Draw` | A shader, how many `corners`, how many `times` to repeat them, the `data`, and whether it is `solid` or lets what is behind show through |
| `Data` | `Numbers(List<Float32>)`, `Counts(List<Int32>)`, `Picture(Source)`, or `Made(name)` for a picture that an earlier pass made |

**Data goes by the shader's names.** `var<uniform> sun: vec3f` in the shader is
`"sun"` in `data`. There are no numbered slots, and no description of how a corner
is laid out: a shader reads its corners from a list by their number.

**Numbers stand side by side.** WGSL wants gaps between some values, a common cause
of scrambled pictures. The author gives every number with nothing between, in the
order of the shader's own `struct`, and the layer puts them where the card wants
them.

**What is nearer hides what is farther**, and edges are smooth, with nothing to ask
for.

**`frame`** is as on a `Drawing`: an action for each tick, and the step `Frames`.
Without it the scene is drawn once, and again when it changes.

**`Matrix`** is sixteen `Float32` with `eye`, `moved`, `turned`, `scaled`, `then`
and `seen`, which gives where a point lands in the room, for a label over it.

## Checked while building

The tool reads each packed shader with `naga`, the reader that Firefox uses [R1].

- A mistake in the shader is reported by `lidra check` at its line in the WGSL file.
- A `Draw` that leaves out a name, gives one the shader does not have, or gives too
  few numbers for a row, is a bug that names it. Tests find it with no card, since
  every test that shows the surface looks.
- Every shader of the program is compiled before the first picture is shown.

## Read and pressed

`read()` gives the label, then each `Part` and `Spot` in `over`. A `Spot` there is
pressed as in a drawing. So a planet can carry its name, and be chosen from the
keyboard.

## Sent once

A list that has not changed is not sent again, however often the scene is worked
out. In a turning scene only the matrix crosses. In a trial, 400 cubes were 86,400
numbers: about half a megabyte as text, sent once.

## Where it shows

Only a page with WebGPU has surfaces: Chrome and Edge on Windows and Mac, Safari
from 26, Firefox on Windows and newer Macs, and most newer Android phones. On Linux
it depends on the graphics card, and Firefox there does not have it yet [R2]. Where
it is missing, the surface shows its label, `over` and a notice. A terminal has none, and
an app that lists `terminal` is refused.

## Phases

First the types, the reading of shaders and the tests. Then drawing on the page.
The layer with no web page follows its own design.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| What Lidra offers | Data and shaders | Ready-made solids, lights and materials | That is an engine, and each wish leads to the next. An example with a shader to copy covers the first cube |
| | | A JavaScript engine such as three.js | It keeps its own state, out of reach of tests and rules. `import view` is the way to one |
| Joining data to a shader | By the shader's names | WebGPU's numbered groups and bindings | A wrong number draws nonsense and says nothing |
| Corners | A list that the shader reads | Vertex buffers with a layout | One way for all data, and nothing to keep in step with the shader |
| Gaps between numbers | Put in by the layer | Given by the author | Nothing would show the mistake |
| Checking shaders | `naga`, inside the tool | In the browser, at first use | The person would meet the mistake |
| | | A reader of Lidra's own | A second compiler to keep up with WGSL |
| Without WebGPU | A notice | WebGL as well | WebGL cannot read lists in a shader, so every scene would need a second form |

`naga` is the first code of others in the `lidra` tool. It adds about 2 MB to 10, and
nothing to programs.

## Open Questions & Future Decisions

### Deferred
1. Compute shaders: work on the card with nothing drawn.
2. Reading a picture back from the card.
3. Loading models such as glTF. A Lidra function can turn `Bytes` into lists.

## References

- Trial: [docs/trials/surface](../../trials/surface/surface.js). Software drawing,
  one Linux machine, Chromium.
- R1: https://github.com/gfx-rs/wgpu/tree/trunk/naga
- R2: https://github.com/gpuweb/gpuweb/wiki/Implementation-Status
