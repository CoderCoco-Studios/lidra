module WrongItem "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const sizes = Set([Float(1.5), Float(2.5)])
  terminal.print("{sizes.count}")
}
