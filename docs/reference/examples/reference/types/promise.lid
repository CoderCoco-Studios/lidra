goal Promise "Show promises that are missing or broken."

module Promise for Promise

type Point {
  x: Int
  y: Int
}

fn same<T>(left: T, right: T) -> Bool { left == right }

fn largest<T: Ordered>(first: T, second: T) -> T {
  if first > second { first } else { second }
}

fn corner() -> Point {
  largest(first: Point(x: 1, y: 2), second: Point(x: 3, y: 4))
}
