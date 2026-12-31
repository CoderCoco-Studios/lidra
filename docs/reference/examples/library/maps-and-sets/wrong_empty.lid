goal WrongEmpty "Show a mistake that the checker refuses."

module WrongEmpty for WrongEmpty

fn main(terminal: Terminal) {
  var ages = [:]
  ages["Ann"] = 30
  terminal.print("{ages.count}")
}
