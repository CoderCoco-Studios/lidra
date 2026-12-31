goal WrongClamp "Show a mistake that the checker refuses."

module WrongClamp for WrongClamp

fn main(terminal: Terminal) {
  const level = 300.clamp()
  terminal.print("{level}")
}
