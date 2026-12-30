goal Grow "Build a long list, and keep a copy of how it began."
  rule before_stays "A value that another name holds never changes."

module Grow for Grow

fn grown(start: List<Int>, more: Int) -> List<Int> {
  var list = start
  for n in 1 to more { list = list.add(n) }
  list
}
test before_stays {
  const before = [0]
  const after = grown(start: before, more: 3)
  before == [0] and after == [0, 1, 2, 3]
}

fn main(terminal: Terminal) {
  const big = grown(start: [], more: 1000000)
  terminal.print("{big.count} items, the last is {big.last() else 0}")
}
