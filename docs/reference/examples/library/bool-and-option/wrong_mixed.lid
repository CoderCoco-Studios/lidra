goal WrongMixed "Show a mistake that the checker refuses."

module WrongMixed for WrongMixed

fn main(terminal: Terminal) {
  const a = true
  const b = false
  if a and b or a { terminal.print("Yes.") }
}
