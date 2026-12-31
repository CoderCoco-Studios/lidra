goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  var found = "none"
  for row in 1 to 9 {
    var done = false
    for column in 1 to 9 {
      if row * column == 42 {
        found = "{row} x {column}"
        done = true
        break
      }
    }
    if done { break }
  }
  terminal.print(found)
}
