module Tea "Tell people what their tea costs."

fn adder(by: Int) -> fn(Int) -> Int {
  fn(n) { n + by }
}

fn main(terminal: system.Terminal) {
  const add_two = adder(2)
  terminal.print("{add_two(5)}")
}
