goal Numbers "Show how number types meet."

module Numbers for Numbers

fn half(count: Int) -> Decimal { count / 2 }

fn widened(small: Int8, whole: Int, exact: Decimal) -> Decimal {
  small + whole + exact
}

fn sum(left: UInt8, right: UInt8) -> Int { left + right }

fn quick(single: Float32, double: Float) -> Float { single + double }

fn main(terminal: Terminal) {
  const count = 7
  const price = 2.50
  const ratio: Float = 0.5
  const byte: UInt8 = 255
  terminal.print("{half(count)} {price * count} {ratio} {byte}")
  terminal.print(
    "{widened(small: 1, whole: 2, exact: 0.5)} {sum(left: 200, right: 100)}",
  )
  terminal.print("{quick(single: 1.5, double: 2.25)} {0.1 + 0.2}")
}
