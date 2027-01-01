module Tea "Tell people what their tea costs."

fn main(terminal: system.Terminal) {
  var total = 0
  total += 1
  const more = fn(n: Int) { n + total }
  terminal.print("{more(1)}")
}
