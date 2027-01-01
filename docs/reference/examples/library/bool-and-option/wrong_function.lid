module WrongFunction "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const double = fn(n: Int) { n * 2 }
  if double == double { terminal.print("Same.") }
}
