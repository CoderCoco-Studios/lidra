goal WrongBool "Show a mistake that the checker refuses."

module WrongBool for WrongBool

fn main(terminal: Terminal) {
  const sizes = [3, 1, 2].sorted_by(fn(n) { n > 1 })
  terminal.print("{sizes.count}")
}
