module WrongMixed "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const a = true
  const b = false
  if a and b or a { terminal.print("Yes.") }
}
