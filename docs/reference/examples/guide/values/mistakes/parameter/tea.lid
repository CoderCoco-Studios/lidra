module Tea "Tell people what their tea costs."

fn bump(n: Int) -> Int {
  n += 1
  n
}

fn main(terminal: system.Terminal) { terminal.print("{bump(1)}") }
