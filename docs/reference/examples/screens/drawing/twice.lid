goal Twice "Show a drawing with two parts."

app Twice for Twice
  state count: Int = 0

action more() { count += 1 }

fn both(room: Size) -> List<Shape> {
  [
    Part(
      label: "Bar",
      shapes: [Box(left: 0, top: 0, wide: room.wide / 2, tall: 10)],
    ),
    Part(
      label: "Bar",
      shapes: [Box(left: 0, top: 20, wide: room.wide, tall: 10)],
    ),
  ]
}

view Front(twice: Twice) {
  Page(title: "Twice") {
    Drawing(label: "Bars", draw: both)
    Button(label: "More {twice.count}", press: more())
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("More 0")] shows ["More 1"]
