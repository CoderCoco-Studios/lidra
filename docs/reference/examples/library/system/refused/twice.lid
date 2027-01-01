module Twice "Show a main that asks for one access twice."

fn main(
  terminal: system.Terminal,
  other: system.Terminal,
  random: system.Random,
) {
  terminal.print("one")
  other.print("{random.whole(1 to 1)}")
}
