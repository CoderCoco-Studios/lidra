goal WrongFails "Show a mistake that the checker refuses."

module WrongFails for WrongFails

fn main(terminal: Terminal) {
  const typed = "12"
  terminal.print("{Int(typed)}")
}
