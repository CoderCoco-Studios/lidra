module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  const a = 7
  const b = a > 3 ? 1 : 2
  terminal.print("{b}")
}
