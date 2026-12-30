goal WrongFunction "Show a mistake that the checker refuses."

module WrongFunction for WrongFunction

fn main(terminal: Terminal) {
  const double = fn(n: Int) { n * 2 }
  const jobs = [double: "double"]
  terminal.print("{jobs.count}")
}
