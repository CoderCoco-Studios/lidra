goal Tea "Tell people what their tea costs."

module Tea for Tea

fn bump(n: Int) -> Int {
  n += 1
  n
}

fn main(terminal: Terminal) { terminal.print("{bump(1)}") }
