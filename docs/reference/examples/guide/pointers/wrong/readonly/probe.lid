goal Probe "Probe."

module Probe for Probe

fn add(shared list: List<Int>, item: Int) { list = list.add(item) }

fn swap(shared left: Int, shared right: Int) {
  const kept = left
  left = right
  right = kept
}

fn size(list: List<Int>) -> Int { list.count }

export fn one() -> Int {
  var mine = [1, 2]
  var a = 1
  var b = 2
  swap(left: shared a, right: shared b)
  add(list: shared mine, item: a + b)
  size(shared mine)
}
