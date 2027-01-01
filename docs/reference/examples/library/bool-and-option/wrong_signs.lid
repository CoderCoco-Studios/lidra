module WrongSigns "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const a = true
  const b = false
  if a && !b { terminal.print("Yes.") }
}
