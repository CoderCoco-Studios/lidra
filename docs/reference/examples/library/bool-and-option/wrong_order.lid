module WrongOrder "Show a mistake that the checker refuses."

type Point {
  x: Int
  y: Int
}

fn main(terminal: system.Terminal) {
  if Point(x: 1, y: 2) < Point(x: 1, y: 3) { terminal.print("Less.") }
}
