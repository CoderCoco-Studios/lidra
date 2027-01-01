module WrongPromise "Show a mistake that the checker refuses."

type Point {
  x: Int
  y: Int
}

fn top<T: Ordered>(items: List<T>) -> Option<T> {
  var best = items.first() else return None
  for item in items {
    if item > best { best = item }
  }
  Some(best)
}

fn main(terminal: system.Terminal) {
  if top([Point(x: 1, y: 2)]) is Some(point) { terminal.print("{point.x}") }
}
