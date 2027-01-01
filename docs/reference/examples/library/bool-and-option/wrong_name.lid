module WrongName "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const found = Some(5)
  if not (found is Some(n)) { terminal.print("Nothing.") }
}
