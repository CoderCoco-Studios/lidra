goal WrongSort "Show a mistake that the checker refuses."

module WrongSort for WrongSort

fn main(terminal: Terminal) {
  const sizes = [3, 1, 2].sort()
  terminal.print("{sizes.count}")
}
