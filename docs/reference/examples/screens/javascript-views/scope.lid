goal Scope "Show a sound as a wave, and say which sample was picked."

app Scope for Scope
  state picked: Option<Int> = None
  state thick: Bool = false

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

const tone: List<Float32> = [0, 0.5, 1, 0.5, 0, -0.5, -1, -0.5]

action heard(told: Told) {
  picked = match told {
    Picked(at) => Some(at)
    Cleared => None
  }
}

action thicker() { thick = not thick }

view Front(scope: Scope) {
  Page(title: "Scope") {
    Wave(
      label: "Wave",
      samples: tone,
      pen_set: Pen(thick: scope.thick, name: "tone"),
      tell: heard,
      look: [Height(120)],
    )
    Toggle(label: "Thick line", on: scope.thick, press: thicker())
    match scope.picked {
      Some(at) => Words("Sample {at}")
      None => Words("Nothing picked")
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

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
