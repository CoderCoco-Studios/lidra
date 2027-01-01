module WrongKinds "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const typed = "5"
  if typed == 5 { terminal.print("Five.") }
}
