module WrongWhole "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const price = 2.50
  terminal.print("{Int(price)}")
}
