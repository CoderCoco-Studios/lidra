module WrongClamp "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const level = 300.clamp()
  terminal.print("{level}")
}
