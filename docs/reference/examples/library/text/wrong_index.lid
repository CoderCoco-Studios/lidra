module WrongIndex "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const name = "Mira"
  terminal.print(name[0] else "")
}
