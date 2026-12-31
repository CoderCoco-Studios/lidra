goal Sums "Show how Lidra works out a line."

module Sums for Sums

fn main(terminal: Terminal) {
  const n = 12
  const size = if n > 9 { "big" } else { "small" }
  const doubled = (if n > 9 { 2 } else { 1 }) * n
  terminal.print("{size} {doubled}")
}
