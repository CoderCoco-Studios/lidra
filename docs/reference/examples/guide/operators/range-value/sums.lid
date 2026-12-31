goal Sums "Show how Lidra works out a line."

module Sums for Sums

fn main(terminal: Terminal) {
  const days = 1 to 5
  var sum = 0
  for day in days { sum += day }
  terminal.print("{sum}")
}
