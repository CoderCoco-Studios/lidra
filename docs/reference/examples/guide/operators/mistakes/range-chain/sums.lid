module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  var sum = 0
  for day in 1 to 5 to 9 { sum += day }
  terminal.print("{sum}")
}
