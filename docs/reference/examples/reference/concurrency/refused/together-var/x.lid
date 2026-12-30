goal X "Try things."

module X for X

fn sums(cells: List<Int>) -> Int {
  var total = 0
  together {
    total = cells.sum()
    const top = cells.largest() else 0
  }
  total + top
}
