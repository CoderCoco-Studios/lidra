goal Shapes "Work out how much paint a shape needs."

module Shapes for Shapes

type Shape =
  | Square(side: Decimal)
  | Rectangle(wide: Decimal, high: Decimal)
  | Dot

fn area(shape: Shape) -> Decimal {
  match shape {
    Square(side) => side * side
    Rectangle(wide, high) => wide * high
    Dot => 0
  }
}

fn main(terminal: Terminal) {
  terminal.print("{area(Square(3))}")
  terminal.print("{area(Rectangle(wide: 2, high: 4.5))}")
  terminal.print("{area(Dot)}")
}
