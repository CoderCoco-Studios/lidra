module Tea "Tell people what their tea costs."

fn main(terminal: system.Terminal) {
  const value = 3
  const from = 4
  const shared = 5
  terminal.print("{value} {from} {shared}")
}
