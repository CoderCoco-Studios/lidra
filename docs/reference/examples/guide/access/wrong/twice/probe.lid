goal Probe "Greet."

module Probe for Probe

fn main(terminal: Terminal, other: Terminal) {
  terminal.print("a")
  other.print("b")
}
