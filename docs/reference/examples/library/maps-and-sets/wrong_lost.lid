goal WrongLost "Show a mistake that the checker refuses."

module WrongLost for WrongLost

fn main(terminal: Terminal) {
  var seen = Set(["Ann"])
  seen.add("Bo")
  seen = seen.add("Mira")
  terminal.print("{seen.count}")
}
