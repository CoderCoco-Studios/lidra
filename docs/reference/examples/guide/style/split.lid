goal Split "Show when a call is split."

module Split for Split

fn apply(items: List<Int>, work: fn(Int) -> Int, times: Int) -> List<Int> {
  var done = items
  for _ in 0 until times { done = done.map(work) }
  done
}
test apply(
  items: [1, 2],
  work: fn(n) { n * 2 },
  times: 2,
) == [4, 8]
test Set([
  1,
  2,
  3,
  4,
  5,
  6,
  7,
  8,
  9,
  10,
  11,
  12,
  13,
  14,
  15,
  16,
  17,
  18,
  19,
  20,
  21,
  22,
  23,
]).count == 23
test [1, 2].map(fn(n) {
  const twice = n * 2
  twice + 1
}) == [3, 5]
