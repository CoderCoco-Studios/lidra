goal X "Try things."

module X for X

fn sums(cells: List<Int>) -> Int {
  together {
    cells.sum()
    const top = cells.largest() else 0
  }
  top
}
