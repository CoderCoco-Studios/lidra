module X "Try things."

type Point {
  x: Int
}

fn across(point: Point) -> Int {
  match point {
    Point(x) => x
  }
}
