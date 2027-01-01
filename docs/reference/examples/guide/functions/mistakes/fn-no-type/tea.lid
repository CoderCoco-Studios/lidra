module Tea "Tell people what their tea costs."

fn main(terminal: system.Terminal) {
  const twice = fn(n) { n * 2 }
  terminal.print("{twice(1)}")
}
