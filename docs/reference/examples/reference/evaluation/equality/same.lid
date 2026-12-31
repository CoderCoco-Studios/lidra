goal Same "Show when two values are equal."

module Same for Same

type Point {
  x: Int
  y: Int
}

type Shape = Dot | Box(side: Int)

fn main(terminal: Terminal) {
  var copy = [1, 2]
  const first = copy
  copy[0] = 9
  if first == [1, 2] and copy == [9, 2] { terminal.print("a copy is its own value") }
  if Point(x: 1, y: 2) == Point(x: 1, y: 2) { terminal.print("records with equal fields") }
  if Box(2) != Box(3) and Dot != Box(0) { terminal.print("cases differ by case and by value") }
  if 1 == 1.0 and 0.50 == 0.5 { terminal.print("numbers by value") }
  if ["a": 1, "b": 2] == ["b": 2, "a": 1] { terminal.print("maps whatever the order") }
  if Set([1, 2]) == Set([2, 1]) { terminal.print("sets whatever the order") }
  if [1, 2] != [2, 1] { terminal.print("lists in order") }
  if "a" < "b" and "a" < "ab" and "Z" < "a" { terminal.print("texts by code point") }
}
