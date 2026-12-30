goal Probe "Probe."

module Probe for Probe

fn add(shared list: List<Int>, item: Int) { list = list.add(item) }

fn swap(shared left: Int, shared right: Int) {
  const kept = left
  left = right
  right = kept
}

export fn one(at: Int) -> List<Int> {
  var mine = [1, 2]
  var n = 1
  swap(left: shared n, right: shared n)
  swap(left: shared mine[0], right: shared mine[at])
  add(list: shared mine, item: mine.count + n)
  mine
}
