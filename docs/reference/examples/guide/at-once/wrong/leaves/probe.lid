module Probe "Sum."

export fn first(cells: List<Int>) -> Int {
  together {
    const sum = cells.sum()
    const top = cells.largest() else return 0
  }
  sum + top
}
