module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  const count = 3
  terminal.print(if count { "some" } else { "none" })
}
