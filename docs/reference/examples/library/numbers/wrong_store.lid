goal WrongStore "Show a mistake that the checker refuses."

module WrongStore for WrongStore

fn main(terminal: Terminal) {
  const level: UInt8 = 200
  const more: UInt8 = level + 1
  terminal.print("{more}")
}
