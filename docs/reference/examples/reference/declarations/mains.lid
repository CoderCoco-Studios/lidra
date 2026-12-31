goal Mains "Show a main that is refused."

module Mains for Mains

fn main(count: Int, terminal: Terminal, other: Terminal) -> Int {
  terminal.print("{count}")
  other.print("done")
  0
}

fn again(terminal: Terminal) { main(1, terminal, other: terminal) }
