goal Sums "Show how Lidra works out a line."

module Sums for Sums

fn main(terminal: Terminal) {
  const n = 7
  terminal.print(if n > 0 and n < 10 or n == 0 { "in" } else { "out" })
}
