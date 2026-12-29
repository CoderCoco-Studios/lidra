goal Rainfall "Show half a year of rain as bars, and say which month was pointed at."
  rule fits_room "Every bar lies inside the room the drawing was given."
  rule each_named "Each bar says its month and its rain to someone who cannot see it."
  choice tallest_fills "The wettest month fills the height. A fixed scale lost: a dry half year would be a flat line."

app Rainfall for Rainfall
  state picked: Option<Text> = None

type Month {
  name: Text
  rain: Int
}

const half_year = [
  Month(name: "January", rain: 62),
  Month(name: "February", rain: 48),
  Month(name: "March", rain: 80),
  Month(name: "April", rain: 35),
  Month(name: "May", rain: 20),
  Month(name: "June", rain: 0),
]

const sheet = Size(wide: 300, tall: 100)
const between = 4
const bar_look = [Fill(Accent), Corner(2), Moves(Spring(bounce: 0))]
const picked_look = [Like(bar_look), Fill(Alert)]

action pick(month: Text) { picked = Some(month) }

fn most(months: List<Month>) -> Int {
  var highest = 1
  for month in months {
    if month.rain > highest { highest = month.rain }
  }
  highest
}
test most(half_year) == 80
test most([]) == 1

fn bar_height(rain: Int, highest: Int, room: Size) -> Decimal
  keeps fits_room, tallest_fills
{
  if highest == 0 { return 0 }
  room.tall * rain / highest
}
test tallest_fills: bar_height(rain: 80, highest: 80, room: sheet) == 100
test bar_height(rain: 20, highest: 80, room: sheet) == 25
test fits_room: for any rain in 0 to 80 {
  bar_height(rain, highest: 80, room: sheet) <= sheet.tall
}

fn bars(months: List<Month>, chosen: Option<Text>, room: Size) -> List<Shape>
  keeps fits_room, each_named
{
  const count = months.count
  if count == 0 { return [] }
  const slot = room.wide / count
  const highest = most(months)
  var drawn: List<Shape> = []
  for position, month in months {
    const tall = bar_height(rain: month.rain, highest, room)
    const box = Box(
      left: slot * position + between / 2,
      top: room.tall - tall,
      wide: slot - between,
      tall,
    )
    const look = if chosen == Some(month.name) { picked_look } else { bar_look }
    const spot = Spot(
      label: "{month.name}: {month.rain} mm",
      press: pick(month.name),
      shapes: [Painted(look, shapes: [box])],
    )
    drawn = drawn.add(spot)
  }
  drawn
}
test bars(months: half_year, chosen: None, room: sheet).count == 6
test fits_room {
  const drawn = bars(months: half_year, chosen: None, room: sheet)
  drawn.all(fn(shape) {
    match shape {
      Spot(shapes: [Painted(shapes: [Box(left, wide)])]) => left >= 0 and left + wide <= sheet.wide
      _ => false
    }
  })
}
test bars(months: [], chosen: None, room: sheet) == []

view Front(rain: Rainfall) {
  Page(title: "Rain") {
    Column(gap: Medium) {
      Drawing(
        label: "Rain by month",
        draw: fn(room) { bars(months: half_year, chosen: rain.picked, room) },
        look: [Height(160)],
      )
      match rain.picked {
        None => Words("Point at a bar.")
        Some(name) => Words("{name} is picked.")
      }
    }
  }
}
test each_named: Front(Rainfall()).read() == [
  "Rain",
  "Rain by month",
  "January: 62 mm",
  "February: 48 mm",
  "March: 80 mm",
  "April: 35 mm",
  "May: 20 mm",
  "June: 0 mm",
  "Point at a bar.",
]

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("March: 80 mm")] shows ["March is picked."]
