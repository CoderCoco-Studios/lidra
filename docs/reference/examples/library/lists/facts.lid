goal Facts "State what each function of List gives."

module Facts for Facts

error Negative(n: Int) "{n} is below zero."

fn root(n: Int) -> Decimal fails Negative {
  if n < 0 { fail Negative(n) }
  n.sqrt()
}

test [3, 1, 2][0] == Some(3)
test [3, 1, 2][2] == Some(2)
test [3, 1, 2][3] == None
test [3, 1, 2][-1] == None
test [[1, 2], [3]][1] == Some([3])
test {
  var list = [3, 1, 2]
  list[0] = 10
  list == [10, 1, 2]
}
test {
  var grid = [[0, 0], [0, 0]]
  grid[1][0] = 5
  grid == [[0, 0], [5, 0]]
}
test {
  const first = [1, 2]
  var second = first
  second = second.add(3)
  first == [1, 2] and second == [1, 2, 3]
}

test [3, 1, 2].count == 3
test {
  const none: List<Int> = []
  none.count == 0
}

test not [3, 1, 2].is_empty()
test {
  const none: List<Text> = []
  none.is_empty()
}

test [3, 1, 2].first() == Some(3)
test [3, 1, 2].last() == Some(2)
test {
  const none: List<Int> = []
  none.first() == None and none.last() == None
}

test [1, 2].add(3) == [1, 2, 3]
test [[1]].add([2, 3]) == [[1], [2, 3]]

test [3, 1, 2].take(2) == [3, 1]
test [3, 1, 2].take(9) == [3, 1, 2]
test [3, 1, 2].take(0).is_empty()
test [3, 1, 2].take(-1).is_empty()

test [3, 1, 2].drop(1) == [1, 2]
test [3, 1, 2].drop(9).is_empty()
test [3, 1, 2].drop(-1) == [3, 1, 2]
test [5, 6, 7, 8, 9].drop(1).take(3) == [6, 7, 8]

test [3, 1, 2].reversed() == [2, 1, 3]

test [1, 2].joined([3, 4]) == [1, 2, 3, 4]
test [1, 2].joined([]) == [1, 2]

test [1, 3].insert(at: 1, item: 2) == [1, 2, 3]
test [1, 2].insert(at: 0, item: 0) == [0, 1, 2]
test [1, 2].insert(at: 2, item: 3) == [1, 2, 3]
test [1, 2].insert(at: 3, item: 9) fails NoSuchItem(3)
test [1, 2].insert(at: -1, item: 9) fails NoSuchItem(-1)

test [3, 1, 2].remove(0) == [1, 2]
test [3, 1, 2].remove(3) fails NoSuchItem(3)

test [3, 1, 2].replace(at: 1, by: 7) == [3, 7, 2]
test [3, 1, 2].replace(at: 3, by: 7) fails NoSuchItem(3)

test [3, 1, 2].find(fn(n) { n < 3 }) == Some(1)
test [3, 1, 2].find(fn(n) { n > 5 }) == None

test [3, 1, 2, 1].place_of(1) == Some(1)
test [3, 1, 2].place_of(5) == None

test [3, 1, 2].contains(2)
test not [3, 1, 2].contains(5)
test [[1], [2]].contains([2])

test [3, 1, 2].any(fn(n) { n > 2 })
test not [3, 1, 2].any(fn(n) { n > 5 })
test {
  const none: List<Int> = []
  not none.any(fn(n) { n > 0 })
}

test [3, 1, 2].all(fn(n) { n > 0 })
test not [3, 1, 2].all(fn(n) { n > 1 })
test {
  const none: List<Int> = []
  none.all(fn(n) { n > 0 })
}

test [3, 1, 2].sum() == 6
test [1.5, 2.25].sum() == 3.75
test [90.seconds, 1.minutes].sum() == 150.seconds
test {
  const none: List<Int> = []
  none.sum() == 0
}
test {
  const pixels: List<UInt8> = [200, 200]
  pixels.sum() == 400
}
test [Float(0.5), Float(0.25)].sum().near(other: 0.75, within: 0.001)

test [3, 1, 2].largest() == Some(3)
test [3, 1, 2].smallest() == Some(1)
test ["pear", "apple"].largest() == Some("pear")
test ["pear", "apple"].smallest() == Some("apple")
test {
  const none: List<Int> = []
  none.largest() == None
}

test ["apple", "avocado", "banana", "cherry", "blueberry"].grouped_by(fn(name) {
  name.characters.first() else ""
}) == ["a": ["apple", "avocado"], "b": ["banana", "blueberry"], "c": ["cherry"]]
test [1, 2, 3, 4, 5].grouped_by(fn(n) { n.remainder(2) == 0 }) == [
  false: [1, 3, 5],
  true: [2, 4],
]

test [1, 2, 2, 3, 1].without_repeats() == [1, 2, 3]
test ["b", "a", "b"].without_repeats() == ["b", "a"]

test [1, 2, 3, 4, 5].pieces(2) == [[1, 2], [3, 4], [5]]
test [1, 2].pieces(5) == [[1, 2]]
test {
  const none: List<Int> = []
  none.pieces(2).is_empty()
}

test [1, 2].paired(["a", "b"]) == [
  Pair(left: 1, right: "a"),
  Pair(left: 2, right: "b"),
]
test [1, 2].paired(["a", "b"]).map(fn(pair) { "{pair.left}{pair.right}" }) == [
  "1a",
  "2b",
]

test [[1, 2], [], [3]].flat() == [1, 2, 3]
test [[[1]], [[2]]].flat() == [[1], [2]]

test [1, 2, 3].map(fn(n) { n * 2 }) == [2, 4, 6]
test [1, 2, 3].map(fn(n) { "{n}" }) == ["1", "2", "3"]
test [4, 9].map(root) == [2, 3]
test [4, -9, -1].map(root) fails Negative(-9)

test [1, 2, 3, 4].filter(fn(n) { n.remainder(2) == 0 }) == [2, 4]
test [1, 2, 3].filter(fn(n) { n > 5 }).is_empty()

test [1, 2, 3].map_together(fn(n) { n * 2 }) == [2, 4, 6]
test [1, 2, 3].map_together(
  fn(n) { n * 2 },
  limit: 2,
) == [2, 4, 6]
test [4, -9, -1].map_together(root) fails Negative(-9)

test [1, 2, 3].change_each_together(fn(n) { n + 1 }) == [2, 3, 4]

test ["a", "b", "c"].join(", ") == "a, b, c"
test ["a"].join(", ") == "a"
test ["a", "b"].join("") == "ab"
test {
  const none: List<Text> = []
  none.join(", ") == ""
}

test [3, 1, 2].sorted() == [1, 2, 3]
test ["a", "b", "c"].arranged([2, 0, 0]) == ["c", "a", "a"]
test {
  const none: List<Int> = []
  [1, 2].arranged(none).is_empty()
}

test [1, 2] == [1, 2]
test [1, 2] != [2, 1]
test [1, 2] != [1, 2, 3]
