goal Probe "Probe."

module Probe for Probe

fn add(shared list: List<Int>, item: Int) { list = list.add(item) }

fn swap(shared left: Int, shared right: Int) {
  const kept = left
  left = right
  right = kept
}

export fn one() -> List<Int> {
  var mine = [1]
  add(list: mine, item: 2)
  swap(left: shared mine[0], right: shared mine[1])
  mine
}
