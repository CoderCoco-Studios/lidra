goal Halves "Find the middle of two numbers."
  rule between "The middle is never outside the two numbers."

module Halves for Halves

type Light = Red | Amber | Green

fn middle(low: Int, high: Int) -> Int
  keeps between
{
  (low + high).quotient(2)
}
test middle(low: 2, high: 6) == 4

test between: for any low: Int, high: Int {
  const mid = middle(low, high)
  if low <= high { mid >= low and mid <= high } else { true }
}

test for any names: List<Text> { names.reversed().reversed().count < 3 }

test for any light: Light, on: Bool { light != Amber or on }

fn main(terminal: Terminal) { terminal.print("{middle(low: 2, high: 6)}") }
