goal Probe "Probe."

module Probe for Probe

fn add(shared list: List<Int>, item: Int) { list = list.add(item) }

fn swap(shared left: Int, shared right: Int) {
  const kept = left
  left = right
  right = kept
}

export fn one() -> List<Int> {
  const mine = [1]
  var a = 1
  var b = 2
  swap(left: shared a, right: shared b)
  add(list: shared mine, item: a + b)
  mine
}
