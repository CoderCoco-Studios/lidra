module Names "Show how values get their names."

const price = 2.50

fn main(terminal: system.Terminal) {
  const cups = 3
  var total = price * cups
  total += 1
  terminal.print("{cups} cups and a biscuit cost {total}")
}
