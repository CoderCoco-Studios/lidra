goal Sums "Show how Lidra works out a line."

module Sums for Sums

fn main(terminal: Terminal) {
  const a: Float = 0.1
  const b: Float = 0.2
  const sum = a + b
  terminal.print(if sum.near(other: 0.3, within: 0.001) {
    "near"
  } else {
    "far"
  })
  terminal.print(if sum > 0.3 { "above" } else { "not above" })
}
