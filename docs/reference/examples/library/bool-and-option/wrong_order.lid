goal WrongOrder "Show a mistake that the checker refuses."

module WrongOrder for WrongOrder

type Point {
  x: Int
  y: Int
}

fn main(terminal: Terminal) {
  if Point(x: 1, y: 2) < Point(x: 1, y: 3) { terminal.print("Less.") }
}
