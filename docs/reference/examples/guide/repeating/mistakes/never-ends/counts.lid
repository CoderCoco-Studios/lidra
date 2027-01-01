module Counts "Add up what a tea shop sold."

recursive fn forever(n: Int) -> Int
  ends "Never."
{
  forever(n + 1)
}

fn main(terminal: Terminal) { terminal.print("{forever(3)}") }
