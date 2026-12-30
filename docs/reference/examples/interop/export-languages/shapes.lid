goal Shapes "Show how each kind of value looks in another language."

module Shapes for Shapes

export type Email: Text "An address, so that no other text is taken for one."
  rule has_at "An address has an @ in it." { value.contains("@") }

export type Color = Red | Green | Blue

export type Point {
  x: Float
  y: Float
}

export type Shape =
  | Nowhere
  | Circle(at: Point, size: Float)
  | Path(points: List<Point>, kind: Color)

export type Span {
  first: Int
  last: Int
  rule in_order "A span ends after it starts." { first <= last }
}

export type Sample {
  yes: Bool
  whole: Int
  small: Int32
  byte: UInt8
  large: UInt64
  near: Float
  single: Float32
  exact: Decimal
  words: Text
  raw: Bytes
  email: Email
  color: Color
  shape: Shape
  span: Option<Span>
  names: List<Text>
  ages: Map<Text, Int>
  colors: Set<Color>
  day: Date
  at: Time
  noon: TimeOfDay
  long: Duration
  weekday: Weekday
  data: Json
}

export error TooFar(point: Point, by: Float) "The point is {by} too far out."

export const origin: Point = Point(x: 0, y: 0)

export const most: Int = 100

export fn same(sample: Sample) -> Sample { sample }

export fn mail(address: Email) -> Text { address.value }

export fn farthest(points: List<Point>, from: Point = origin) -> Option<Point>
  fails TooFar
{
  var best: Option<Point> = None
  var most_far: Float = 0
  for point in points {
    const far = (point.x - from.x).size() + (point.y - from.y).size()
    if far > 1000.0 { fail TooFar(point, by: far - 1000.0) }
    if far >= most_far {
      best = Some(point)
      most_far = far
    }
  }
  best
}
