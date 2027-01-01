module WrongSort "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const sizes = [3, 1, 2].sort()
  terminal.print("{sizes.count}")
}
