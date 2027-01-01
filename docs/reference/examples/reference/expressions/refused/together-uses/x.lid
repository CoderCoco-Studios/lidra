module X "Try things."

fn sums(cells: List<Int>) -> Int {
  together {
    const sum = cells.sum()
    const more = sum + 1
  }
  sum + more
}
