goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  var total = 135
  var steps = 0
  while total > 100 {
    total -= 10
    steps += 1
  }
  terminal.print("{total} after {steps} steps")
  var rest = [3, 4, 0, 5]
  var sum = 0
  while rest is [first, ..others] and first != 0 {
    sum += first
    rest = others
  }
  terminal.print("{sum}")
}
