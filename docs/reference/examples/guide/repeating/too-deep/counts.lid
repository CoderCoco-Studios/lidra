goal Counts "Add up what a tea shop sold."

module Counts for Counts

recursive fn depth(n: Int) -> Int
  ends "At zero."
{
  if n <= 0 { 0 } else { 1 + depth(n - 1) }
}

fn main(terminal: Terminal) { terminal.print("{depth(100_000_000)}") }
