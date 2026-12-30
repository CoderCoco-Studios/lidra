goal WrongKey "Show a mistake that the checker refuses."

module WrongKey for WrongKey

fn main(terminal: Terminal) {
  var sizes: Map<Float, Text> = [:]
  sizes[Float(1.5)] = "small"
  terminal.print("{sizes.count}")
}
