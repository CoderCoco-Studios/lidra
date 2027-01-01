module WrongMix "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const ratio = Float(0.5)
  const price = 2.50
  terminal.print("{ratio * price}")
}
