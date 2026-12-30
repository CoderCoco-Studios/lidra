goal Counts "Add up what a tea shop sold."

module Counts for Counts

recursive fn double(n: Int) -> Int
  ends "At once."
{
  n * 2
}

fn main(terminal: Terminal) { terminal.print("{double(3)}") }
