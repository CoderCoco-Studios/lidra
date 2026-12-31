goal Controls "Show each element that is pressed or typed in."

app Controls for Controls
  state count: Int = 0
  state loud: Bool = false
  state name: Text = ""
  state note: Text = ""
  state volume: Decimal = 3
  state fruit: Text = "Apple"

action more() { count += 1 }
action switch() { loud = not loud }
action named(words: Text) { name = words }
action noted(words: Text) { note = words }
action turned(to_level: Decimal) { volume = to_level }
action choose(which: Text) { fruit = which }

view Front(controls: Controls) {
  Page(title: "Controls") {
    Column(gap: Small) {
      Button(label: "More", press: more())
      Button(label: "Save", press: more(), tone: Strong)
      Button(label: "Skip", press: more(), tone: Quiet)
      Button(label: "Delete", press: more(), tone: Danger)
      Button(
        label: "Copy the count",
        press: more(),
        copies: Some("{controls.count}"),
      )
      Toggle(label: "Loud", on: controls.loud, press: switch())
      Field(label: "Name", text: controls.name, change: Some(named))
      Field(label: "Note", text: controls.note, done: Some(noted), lines: 3)
      Field(label: "Town", text: "", offers: ["Oslo", "Lima"])
      Slider(label: "Volume", value: controls.volume, most: 10, change: turned)
      Tile(
        label: "Apple",
        press: choose("Apple"),
        selected: Some(controls.fruit == "Apple"),
      ) {
        Words("Apple", tone: Strong)
        Words("Crisp and sour", tone: Quiet)
      }
      Menu(label: "Fruit: {controls.fruit}") {
        for name in ["Apple", "Pear", "Plum"] keyed name {
          Tile(label: name, press: choose(name)) {
            Words(name)
          }
        }
      }
      Readout(label: "Count", words: "{controls.count}")
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Controls()).read() == [
  "Controls",
  "More",
  "Save",
  "Skip",
  "Delete",
  "Copy the count",
  "Loud: off",
  "Name:",
  "Note:",
  "Town:",
  "Volume: 3",
  "Apple: on",
  "Fruit: Apple",
  "Apple",
  "Pear",
  "Plum",
  "Count: 0",
]
test doing [
  Press("Loud"),
  Type(into: "Name", text: "Ada"),
  Slide(label: "Volume", value: 7),
  Press("Pear"),
] shows ["Loud: on", "Name: Ada", "Volume: 7", "Fruit: Pear", "Apple: off"]
