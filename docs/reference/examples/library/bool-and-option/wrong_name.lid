goal WrongName "Show a mistake that the checker refuses."

module WrongName for WrongName

fn main(terminal: Terminal) {
  const found = Some(5)
  if not (found is Some(n)) { terminal.print("Nothing.") }
}
