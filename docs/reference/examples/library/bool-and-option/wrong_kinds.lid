goal WrongKinds "Show a mistake that the checker refuses."

module WrongKinds for WrongKinds

fn main(terminal: Terminal) {
  const typed = "5"
  if typed == 5 { terminal.print("Five.") }
}
