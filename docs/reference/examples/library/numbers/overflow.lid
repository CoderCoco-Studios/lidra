goal Overflow "Show what happens when a number is too big for an Int."

module Overflow for Overflow

fn doubled(times: Int) -> Int {
  var n = 1
  for _ in 0 until times { n *= 2 }
  n
}

fn main(terminal: Terminal) {
  terminal.print("{doubled(62)}")
  terminal.print("{doubled(64)}")
}
