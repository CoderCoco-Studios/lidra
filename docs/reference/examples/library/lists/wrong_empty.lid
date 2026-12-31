goal WrongEmpty "Show a mistake that the checker refuses."

module WrongEmpty for WrongEmpty

fn main(terminal: Terminal) {
  var names = []
  names = names.add("Ann")
  terminal.print("{names.count}")
}
