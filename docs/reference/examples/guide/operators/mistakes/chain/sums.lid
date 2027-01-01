module Sums "Show how Lidra works out a line."

fn main(terminal: Terminal) {
  const n = 7
  terminal.print(if 0 < n < 10 { "in" } else { "out" })
}
