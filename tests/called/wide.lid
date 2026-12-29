goal Wide "Hold every kind of value."

module Wide for Wide

export type Email: Text "An address, so that no other text is taken for one."
  rule has_at "An address has an @ in it." { value.contains("@") }

export type Color = Red | Green | Blue

export type Shape =
  | Nowhere
  | Circle(at: Point, size: Float)
  | Path(points: List<Point>, kind: Color)
  | Both(one: Shape, default: Shape)

export type Point {
  x: Float
  y: Float
}

export type Span {
  first: Int
  last: Int
  rule in_order "A span ends after it starts." { first <= last }
}

export type Small {
  a: Int8
  b: Int16
  c: Int32
  d: UInt8
  e: UInt16
  f: UInt32
  g: UInt64
  h: Float32
}

export type Tree {
  name: Text
  below: List<Tree>
  first: Option<Tree>
}

export type Page<T> {
  items: List<T>
  next: Option<Int>
}

export type All {
  yes: Bool
  whole: Int
  exact: Decimal
  near: Float
  small: Small
  words: Text
  raw: Bytes
  email: Email
  maybe_email: Option<Email>
  color: Color
  shape: Shape
  span: Option<Span>
  tree: Tree
  days: Map<Date, Int>
  colors: Set<Color>
  by_color: Map<Color, List<Text>>
  maybe: List<Option<Int>>
  at: Time
  noon: TimeOfDay
  long: Duration
  weekday: Option<Weekday>
  page: Page<Email>
}

export const start: Span = Span(first: 1, last: 9)

export const shapes: List<Shape> = [
  Nowhere,
  Circle(at: Point(x: 0.5, y: -1), size: 2),
  Path(points: [], kind: Blue),
  Both(one: Nowhere, default: Nowhere),
]

export const ages: Map<Text, Option<Int>> = ["Ann": Some(41), "Bo\"b": None]

export fn same(all: All) -> All { all }

export fn mail(address: Email) -> Text { address.value }
