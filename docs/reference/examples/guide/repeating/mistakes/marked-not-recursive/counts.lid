module Counts "Add up what a tea shop sold."

recursive fn double(n: Int) -> Int
  ends "At once."
{
  n * 2
}

fn main(terminal: system.Terminal) { terminal.print("{double(3)}") }
