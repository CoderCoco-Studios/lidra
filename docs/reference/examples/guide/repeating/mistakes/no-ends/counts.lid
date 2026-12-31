goal Counts "Add up what a tea shop sold."

module Counts for Counts

recursive fn count_down(from: Int) -> Int {
  if from <= 0 { 0 } else { count_down(from - 1) }
}

fn main(terminal: Terminal) { terminal.print("{count_down(3)}") }
