module WrongEmpty "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  var names = []
  names = names.add("Ann")
  terminal.print("{names.count}")
}
