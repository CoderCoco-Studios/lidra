module WrongSum "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const total = ["a", "b"].sum()
  terminal.print(total)
}
