module WrongFloats "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const sizes = [Float(2.5), Float(1)].sorted()
  terminal.print("{sizes.count}")
}
