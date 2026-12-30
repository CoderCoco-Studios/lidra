goal WrongTruthy "Show a mistake that the checker refuses."

module WrongTruthy for WrongTruthy

fn main(terminal: Terminal) {
  const names = ["Mira"]
  if names.count { terminal.print("Some names.") }
}
