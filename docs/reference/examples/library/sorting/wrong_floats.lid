goal WrongFloats "Show a mistake that the checker refuses."

module WrongFloats for WrongFloats

fn main(terminal: Terminal) {
  const sizes = [Float(2.5), Float(1)].sorted()
  terminal.print("{sizes.count}")
}
