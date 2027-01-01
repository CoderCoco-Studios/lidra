module WrongNone "Show a mistake that the checker refuses."

fn main(terminal: Terminal) {
  const found = None
  terminal.print(found else "nothing")
}
