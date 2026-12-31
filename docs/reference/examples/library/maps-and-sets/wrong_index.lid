goal WrongIndex "Show a mistake that the checker refuses."

module WrongIndex for WrongIndex

fn main(terminal: Terminal) {
  const seen = Set(["Ann"])
  terminal.print(seen[0] else "nobody")
}
