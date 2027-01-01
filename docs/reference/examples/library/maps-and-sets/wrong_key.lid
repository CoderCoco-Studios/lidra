module WrongKey "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  var sizes: Map<Float, Text> = [:]
  sizes[Float(1.5)] = "small"
  terminal.print("{sizes.count}")
}
