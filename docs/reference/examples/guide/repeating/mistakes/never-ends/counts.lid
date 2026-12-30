goal Counts "Add up what a tea shop sold."

module Counts for Counts

recursive fn forever(n: Int) -> Int
  ends "Never."
{
  forever(n + 1)
}

fn main(terminal: Terminal) { terminal.print("{forever(3)}") }
