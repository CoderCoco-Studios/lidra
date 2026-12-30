goal X "Try things."

module X for X

fn sums(cells: List<Int>) -> Int {
  var total = 0
  for cell in cells {
    together {
      const one = if cell > 3 { break } else { cell }
      const two = cell
    }
    total += one + two
  }
  total
}
