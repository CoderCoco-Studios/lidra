goal Probe "Probe."

module Probe for Probe

fn add(shared list: List<Int>, item: Int) { list = list.add(item) }

fn swap(shared left: Int, shared right: Int) {
  const kept = left
  left = right
  right = kept
}

type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

export fn one() -> Int {
  var mine = [1, 2]
  add(list: shared mine, item: 3)
  var trip = Trip(from_day: 1, to_day: 2)
  swap(left: shared trip.from_day, right: shared trip.to_day)
  trip.to_day + mine.count
}
