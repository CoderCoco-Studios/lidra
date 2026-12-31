goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  var n = 0
  while true {
    n += 1
    if n * n > 50 { break }
  }
  terminal.print("{n}")
}
