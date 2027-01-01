module Tea "Tell people what their tea costs."

fn largest<T>(items: List<T>, start: T) -> T {
  var best = start
  for item in items {
    if item > best { best = item }
  }
  best
}

fn main(terminal: system.Terminal) {
  terminal.print("{largest(items: [3, 9, 4], start: 0)}")
}
