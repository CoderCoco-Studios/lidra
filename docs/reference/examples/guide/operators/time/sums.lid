goal Sums "Show how Lidra works out a line."

module Sums for Sums

fn main(terminal: Terminal) {
  const wait = 5.seconds + 2.minutes
  const longer = wait * 2
  terminal.print("{wait.value} {longer.value}")
  terminal.print(if longer > wait { "longer" } else { "not" })
}
