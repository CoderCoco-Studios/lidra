module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  const days = 1 to 5
  var sum = 0
  for day in days { sum += day }
  terminal.print("{sum}")
}
