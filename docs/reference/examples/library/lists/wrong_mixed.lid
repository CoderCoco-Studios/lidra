module WrongMixed "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const things = [1, "two"]
  terminal.print("{things.count}")
}
