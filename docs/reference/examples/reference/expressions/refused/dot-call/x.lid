module X "Try things."

type Point {
  x: Int
}

fn double(point: Point) -> Int { point.x * 2 }

fn four() -> Int { Point(2).double() }
