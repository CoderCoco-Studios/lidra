module WrongMissing "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const prices = ["tea": 2.5]
  const price = prices["tea"]
  terminal.print("{price * 2}")
}
