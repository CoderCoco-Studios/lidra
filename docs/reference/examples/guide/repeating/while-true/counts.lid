module Counts "Add up what a tea shop sold."

fn main(terminal: system.Terminal) {
  var n = 0
  while true {
    n += 1
    if n * n > 50 { break }
  }
  terminal.print("{n}")
}
