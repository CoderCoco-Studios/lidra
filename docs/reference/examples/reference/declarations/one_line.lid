goal OneLine "Show a record written on one line."

module OneLine for OneLine

type Point {
  x: Int
  y: Int
}

type Unit {}

type Light = Red | Green

fn main(terminal: Terminal) {
  const corner = Point(x: 3, y: 4)
  const moved = corner.copy(y: 9)
  const unit = Unit()
  const light: Light = Green
  const same = if unit == Unit() and light == Green { "same" } else { "other" }
  terminal.print("{corner.x} {moved.y} {same}")
}
