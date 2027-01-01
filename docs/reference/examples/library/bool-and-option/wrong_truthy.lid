module WrongTruthy "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const names = ["Mira"]
  if names.count { terminal.print("Some names.") }
}
