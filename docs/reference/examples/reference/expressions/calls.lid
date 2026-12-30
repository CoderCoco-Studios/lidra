goal Calls "Show how calls name their values."

module Calls for Calls

type Line {
  tea: Text
  count: Int
}

fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }

fn label(count: Int) -> Text { if count == 1 { "item" } else { "items" } }

fn apply(work: fn(Int) -> Int, to_each: List<Int>) -> List<Int> { to_each.map(work) }

fn double(n: Int) -> Int { n * 2 }

fn raise(shared total: Int, by: Int) { total += by }

fn lines() -> Int {
  const tea = "green"
  const count = 2
  const line = Line(tea, count)
  var total = 0
  raise(shared total, by: line.count)
  raise(total: shared total, by: 1)
  total
}

test price(2) == 2
test price(tea: 2.5, count: 2) == 5
test label(1) == "item"
test apply(work: double, to_each: [1, 2]) == [2, 4]
test apply(work: fn(n) { n + 1 }, to_each: [1, 2]) == [2, 3]
test lines() == 3
test "tea".uppercase().characters.count == 3
