goal WrongMixed "Show a mistake that the checker refuses."

module WrongMixed for WrongMixed

fn main(terminal: Terminal) {
  const things = [1, "two"]
  terminal.print("{things.count}")
}
