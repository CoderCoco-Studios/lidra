goal Greet "Greet whoever is named on the command line."

module Greet for Greet

fn main(terminal: Terminal) -> Int {
  terminal.print("Hello")
  0
}
