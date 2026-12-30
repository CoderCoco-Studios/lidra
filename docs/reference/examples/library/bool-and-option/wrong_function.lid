goal WrongFunction "Show a mistake that the checker refuses."

module WrongFunction for WrongFunction

fn main(terminal: Terminal) {
  const double = fn(n: Int) { n * 2 }
  if double == double { terminal.print("Same.") }
}
