module Greet "Greet whoever is named on the command line."

fn main(terminal: system.Terminal) -> Int {
  terminal.print("Hello")
  0
}
