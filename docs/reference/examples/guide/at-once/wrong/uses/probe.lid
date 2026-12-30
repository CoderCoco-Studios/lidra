goal Probe "Sum."

module Probe for Probe

export fn mean(cells: List<Int>) -> Decimal {
  together {
    const sum = cells.sum()
    const share = sum / cells.count
  }
  share
}
