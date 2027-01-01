module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  const n = 7
  terminal.print(if n > 0 and n < 10 or n == 0 { "in" } else { "out" })
}
