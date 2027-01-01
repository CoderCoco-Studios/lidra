module WrongElse "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const count = 5
  terminal.print("{count else 0}")
}
