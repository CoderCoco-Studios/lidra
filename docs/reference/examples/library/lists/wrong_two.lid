module WrongTwo "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  for place, n in 1 to 3 { terminal.print("{place} {n}") }
}
