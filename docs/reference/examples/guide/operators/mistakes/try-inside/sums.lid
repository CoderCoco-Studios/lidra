goal Sums "Show how Lidra works out a line."

module Sums for Sums

fn main(terminal: Terminal, settings: Settings) fails DivideByZero {
  const count = settings.words.count
  const sum = 1 + try 10 / count
  terminal.print("{sum}")
}
