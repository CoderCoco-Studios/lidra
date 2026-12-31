goal Tea "Tell people what their tea costs."

module Tea for Tea

fn largest<T: Ordered>(items: List<T>, start: T) -> T {
  var best = start
  for item in items {
    if item > best { best = item }
  }
  best
}

fn pair<T>(item: T) -> List<T> { [item, item] }

fn main(terminal: Terminal) {
  const teas = pair("tea")
  terminal.print("{largest(items: [3, 9, 4], start: 0)}")
  terminal.print(largest(items: ["pear", "apple"], start: ""))
  terminal.print(teas.join(" and "))
}
