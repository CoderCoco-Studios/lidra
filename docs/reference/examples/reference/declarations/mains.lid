module Mains "Show a main that is refused."

fn main(count: Int, terminal: system.Terminal, other: system.Terminal) -> Int {
  terminal.print("{count}")
  other.print("done")
  0
}

fn again(terminal: system.Terminal) { main(1, terminal, other: terminal) }
