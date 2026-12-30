goal Twice "Show a main that asks for one access twice."

module Twice for Twice

fn main(terminal: Terminal, other: Terminal, random: Random) {
  terminal.print("one")
  other.print("{random.whole(1 to 1)}")
}
