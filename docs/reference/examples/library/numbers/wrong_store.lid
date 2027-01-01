module WrongStore "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const level: UInt8 = 200
  const more: UInt8 = level + 1
  terminal.print("{more}")
}
