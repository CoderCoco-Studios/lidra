module Tea "Tell people what their tea costs."

fn price() -> Int { 2 }

fn main(terminal: system.Terminal) {
  const price = 3
  terminal.print("{price}")
}
