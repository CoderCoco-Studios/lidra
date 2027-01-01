module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  const a = true
  terminal.print(if !a { "x" } else { "y" })
}
