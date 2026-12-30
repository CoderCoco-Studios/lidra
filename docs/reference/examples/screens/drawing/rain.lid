goal Rain "Show four months of rain as bars, and say which one was picked."
  rule fits_room "Every bar lies inside the room the drawing was given."
  rule each_named "Each bar says its month and its rain to someone who cannot see it."

app Rain for Rain
  state picked: Option<Text> = None

type Month {
  name: Text
  rain: Int
}

const months = [
  Month(name: "March", rain: 80),
  Month(name: "April", rain: 35),
  Month(name: "May", rain: 20),
  Month(name: "June", rain: 60),
]

const sheet = Size(wide: 200, tall: 100)
const bar_look = [Fill(Accent), Corner(2), Moves(Spring(bounce: 0))]
const picked_look = [Like(bar_look), Fill(Alert)]

action pick(month: Text) { picked = Some(month) }

fn height(rain: Int, room: Size) -> Decimal
  keeps fits_room
{
  (room.tall - 20) * rain / 80
}
test fits_room: height(rain: 80, room: sheet) == 80
test height(rain: 20, room: sheet) == 20

fn bar(month: Month, at: Int, chosen: Option<Text>, room: Size) -> Shape
  keeps each_named
{
  const slot = room.wide / 4
  const tall = height(rain: month.rain, room)
  const box = Box(
    left: slot * at + 2,
    top: room.tall - 20 - tall,
    wide: slot - 4,
    tall,
  )
  const look = if chosen == Some(month.name) { picked_look } else { bar_look }
  const name = Letters(
    words: month.name,
    place: Point(across: slot * at + slot / 2, down: room.tall - 4),
    anchor: Middle,
  )
  Spot(
    label: "{month.name}: {month.rain} mm",
    press: pick(month.name),
    shapes: [
      Painted(look, shapes: [box]),
      Painted(look: [Letter(Small), Inked(Soft)], shapes: [name]),
    ],
  )
}

fn chart(chosen: Option<Text>, room: Size) -> List<Shape> {
  const floor = room.tall - 20
  var shapes: List<Shape> = [Painted(
    look: [Edge(paint: Soft, wide: 1)],
    shapes: [Line(
      from: Point(across: 0, down: floor),
      end: Point(across: room.wide, down: floor),
    )],
  )]
  for at, month in months { shapes = shapes.add(bar(month, at, chosen, room)) }
  shapes
}
test chart(chosen: None, room: sheet).count == 5
test chart(chosen: None, room: sheet) == chart(
  chosen: None,
  room: Size(wide: 200, tall: 100),
)

view Front(rain: Rain) {
  Page(title: "Rain") {
    Column(gap: Medium) {
      Drawing(
        label: "Rain by month",
        draw: fn(room) { chart(chosen: rain.picked, room) },
        look: [Height(160)],
      )
      match rain.picked {
        None => Words("Pick a bar.")
        Some(name) => Words("{name} is picked.")
      }
    }
  }
}
test each_named: Front(Rain()).read() == [
  "Rain",
  "Rain by month",
  "March: 80 mm",
  "April: 35 mm",
  "May: 20 mm",
  "June: 60 mm",
  "Pick a bar.",
]

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("April: 35 mm")] shows ["April is picked."]
