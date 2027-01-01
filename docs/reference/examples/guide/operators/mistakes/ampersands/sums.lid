module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  const a = 7
  const b = 2
  const c = a && b
  terminal.print("{c}")
}
