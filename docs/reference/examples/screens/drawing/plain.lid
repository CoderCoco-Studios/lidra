goal Plain "Show a drawing that takes no frames."

app Plain for Plain
  state count: Int = 0

action more() { count += 1 }

fn bar(room: Size) -> List<Shape> {
  [Box(left: 0, top: 0, wide: room.wide, tall: 10)]
}

view Front(plain: Plain) {
  Page(title: "Plain") {
    Drawing(label: "Bar", draw: bar)
    Button(label: "More {plain.count}", press: more())
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Frames(count: 1, held: Set([]))] shows ["More 0"]
