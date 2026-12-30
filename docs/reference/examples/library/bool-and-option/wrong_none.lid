goal WrongNone "Show a mistake that the checker refuses."

module WrongNone for WrongNone

fn main(terminal: Terminal) {
  const found = None
  terminal.print(found else "nothing")
}
