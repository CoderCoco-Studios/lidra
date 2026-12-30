goal Tea "Tell people what their tea costs."

module Tea for Tea

fn largest<T: Ordered>(items: List<T>, start: T) -> T {
  var best = start
  for item in items {
    if item > best { best = item }
  }
  best
}

fn main(terminal: Terminal) {
  const best = largest(items: [true, false], start: false)
  terminal.print(if best { "y" } else { "n" })
}
