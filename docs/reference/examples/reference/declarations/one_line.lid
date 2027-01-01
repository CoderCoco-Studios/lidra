module OneLine "Show a record written on one line."

type Point {
  x: Int
  y: Int
}

type Unit {}

type Light = Red | Green

fn main(terminal: system.Terminal) {
  const corner = Point(x: 3, y: 4)
  const moved = corner.copy(y: 9)
  const unit = Unit()
  const light: Light = Green
  const same = if unit == Unit() and light == Green { "same" } else { "other" }
  terminal.print("{corner.x} {moved.y} {same}")
}
