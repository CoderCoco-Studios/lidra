goal WrongSigns "Show a mistake that the checker refuses."

module WrongSigns for WrongSigns

fn main(terminal: Terminal) {
  const a = true
  const b = false
  if a && !b { terminal.print("Yes.") }
}
