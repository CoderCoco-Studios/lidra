goal Shapes "Show one of every shape a drawing can hold."

app Shapes for Shapes
  state pressed: Int = 0

import leaf from file "leaf.png"

action press() { pressed += 1 }

fn every(room: Size) -> List<Shape> {
  const wave = Path(
    from: Point(across: 10, down: 90),
    legs: [
      Curve(
        by: Point(across: 40, down: 60),
        then: Point(across: 70, down: 120),
        end: Point(across: 100, down: 90),
      ),
      Straight(end: Point(across: 130, down: 90)),
    ],
    closed: false,
  )
  [
    Box(left: 10, top: 10, wide: 40, tall: 30),
    Painted(
      look: [Fill(Accent)],
      shapes: [Oval(left: 60, top: 10, wide: 40, tall: 30)],
    ),
    Painted(
      look: [Edge(paint: Alert, wide: 3)],
      shapes: [
        Line(
          from: Point(across: 110, down: 10),
          end: Point(across: 150, down: 40),
        ),
        wave,
      ],
    ),
    Painted(
      look: [Letter(Large), Weight(Bold)],
      shapes: [Letters(
        words: "Total",
        place: Point(across: room.wide, down: 30),
        anchor: End,
      )],
    ),
    Image(from: Packed(leaf), left: 160, top: 60, wide: 60, tall: 24),
    Part(
      label: "Legend",
      shapes: [Box(left: 10, top: 110, wide: 12, tall: 12)],
    ),
    Spot(
      label: "Dot",
      press: press(),
      shapes: [Oval(left: 40, top: 106, wide: 20, tall: 20)],
    ),
  ]
}
test every(Size(wide: 300, tall: 150)).count == 7

view Front(shapes: Shapes) {
  Page(title: "Shapes") {
    Drawing(label: "Every shape", draw: every, look: [Height(150)])
    Words("Pressed {shapes.pressed} times")
  }
}
test Front(Shapes()).read() == [
  "Shapes",
  "Every shape",
  "Legend",
  "Dot",
  "Pressed 0 times",
]

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Dot")] shows ["Pressed 1 times"]
