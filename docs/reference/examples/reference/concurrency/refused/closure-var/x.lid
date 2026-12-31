goal X "Try things."

module X for X

fn sums(cells: List<Int>) -> Int {
  var total = 0
  cells.each_together(fn(cell) { total += cell })
  total
}
