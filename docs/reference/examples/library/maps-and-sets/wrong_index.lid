module WrongIndex "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const seen = Set(["Ann"])
  terminal.print(seen[0] else "nobody")
}
