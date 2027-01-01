module WrongLength "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const name = "Mira"
  terminal.print("{name.length}")
}
