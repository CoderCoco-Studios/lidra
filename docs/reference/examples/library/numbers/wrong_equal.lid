goal WrongEqual "Show a mistake that the checker refuses."

module WrongEqual for WrongEqual

fn main(terminal: Terminal) {
  const ratio = Float(0.1) + Float(0.2)
  if ratio == Float(0.3) { terminal.print("Equal.") }
}
