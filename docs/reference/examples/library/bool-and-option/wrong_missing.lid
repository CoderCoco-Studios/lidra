goal WrongMissing "Show a mistake that the checker refuses."

module WrongMissing for WrongMissing

fn main(terminal: Terminal) {
  const prices = ["tea": 2.5]
  const price = prices["tea"]
  terminal.print("{price * 2}")
}
