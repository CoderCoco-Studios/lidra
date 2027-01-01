module WrongLost "Show a mistake that the checker refuses."

fn main(terminal: Terminal) {
  var seen = Set(["Ann"])
  seen.add("Bo")
  seen = seen.add("Mira")
  terminal.print("{seen.count}")
}
