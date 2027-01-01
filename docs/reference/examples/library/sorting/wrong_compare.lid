module WrongCompare "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const sizes = [3, 1, 2].sorted_by(fn(a, b) { a < b })
  terminal.print("{sizes.count}")
}
