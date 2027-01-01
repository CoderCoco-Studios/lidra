module WrongFails "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const typed = "12"
  terminal.print("{Int(typed)}")
}
