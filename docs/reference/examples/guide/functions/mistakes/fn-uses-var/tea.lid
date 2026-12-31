goal Tea "Tell people what their tea costs."

module Tea for Tea

fn main(terminal: Terminal) {
  var total = 0
  total += 1
  const more = fn(n: Int) { n + total }
  terminal.print("{more(1)}")
}
