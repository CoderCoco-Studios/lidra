module WrongEmpty "Show a mistake that the checker refuses."

fn main(terminal: Terminal) {
  var ages = [:]
  ages["Ann"] = 30
  terminal.print("{ages.count}")
}
