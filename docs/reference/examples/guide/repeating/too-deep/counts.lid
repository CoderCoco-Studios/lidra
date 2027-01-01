module Counts "Add up what a tea shop sold."

recursive fn depth(n: Int) -> Int
  ends "At zero."
{
  if n <= 0 { 0 } else { 1 + depth(n - 1) }
}

fn main(terminal: system.Terminal) { terminal.print("{depth(100_000_000)}") }
