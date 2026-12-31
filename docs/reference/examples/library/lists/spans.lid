goal Spans "Show what a range holds."

module Spans for Spans

fn listed(from: Int, last: Int) -> List<Int> {
  var all: List<Int> = []
  for n in from to last { all = all.add(n) }
  all
}
test listed(from: 1, last: 3) == [1, 2, 3]
test listed(from: 3, last: 3) == [3]
test listed(from: 5, last: 1).is_empty()
test listed(from: -1, last: 1) == [-1, 0, 1]

fn before(from: Int, end: Int) -> List<Int> {
  var all: List<Int> = []
  for n in from until end { all = all.add(n) }
  all
}
test before(from: 0, end: 3) == [0, 1, 2]
test before(from: 3, end: 3).is_empty()

fn main(terminal: Terminal) {
  const span = 2 to 4
  var product = 1
  for n in span { product *= n }
  terminal.print("{product}")
}
