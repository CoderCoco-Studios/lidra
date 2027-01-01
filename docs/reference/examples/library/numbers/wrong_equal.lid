module WrongEqual "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const ratio = Float(0.1) + Float(0.2)
  if ratio == Float(0.3) { terminal.print("Equal.") }
}
