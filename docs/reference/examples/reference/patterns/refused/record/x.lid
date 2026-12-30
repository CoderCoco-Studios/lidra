goal X "Try things."

module X for X

type Point {
  x: Int
}

fn across(point: Point) -> Int {
  match point {
    Point(x) => x
  }
}
