module WrongBool "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const ready = true
  terminal.print("Ready: {ready}")
}
