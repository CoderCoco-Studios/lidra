goal Facts "State what each function of Map and Set gives."

module Facts for Facts

type Point {
  x: Int
  y: Int
}

fn listed(set: Set<Text>) -> List<Text> {
  var all: List<Text> = []
  for item in set { all = all.add(item) }
  all
}

test ["tea": 5, "milk": 2]["tea"] == Some(5)
test ["tea": 5, "milk": 2]["jam"] == None
test (["tea": 5]["jam"] else 0) == 0
test ["tea": 5, "tea": 9] == ["tea": 9]
test {
  var stock = ["tea": 5, "milk": 2]
  stock["jam"] = 1
  stock["tea"] = 9
  stock.keys() == ["tea", "milk", "jam"] and stock["tea"] == Some(9)
}
test {
  var stock = ["tea": 5, "milk": 2]
  stock = stock.remove("tea")
  stock["tea"] = 1
  stock.keys() == ["milk", "tea"]
}
test {
  var shelves = ["top": ["tea": 5]]
  shelves["top"]["milk"] = 2
  shelves == ["top": ["tea": 5, "milk": 2]]
}
test {
  var places: Map<Point, Text> = [:]
  places[Point(x: 1, y: 2)] = "home"
  places[Point(x: 1, y: 2)] == Some("home")
}
test {
  const first = ["tea": 5]
  var second = first
  second["milk"] = 2
  first.count == 1 and second.count == 2
}

test ["tea": 5, "milk": 2].count == 2
test {
  const none: Map<Text, Int> = [:]
  none.count == 0 and none.is_empty()
}
test not ["tea": 5].is_empty()

test ["tea": 5].contains("tea")
test not ["tea": 5].contains("jam")
test not ["tea": 5].contains("Tea")

test ["tea": 5, "milk": 2].remove("tea") == ["milk": 2]
test ["tea": 5].remove("jam") == ["tea": 5]

test ["tea": 5, "milk": 2].keys() == ["tea", "milk"]
test ["tea": 5, "milk": 2].values() == [5, 2]
test ["tea": 5, "milk": 2].entries() == [
  Entry(key: "tea", value: 5),
  Entry(key: "milk", value: 2),
]
test ["tea": 5, "milk": 2].entries()
  .map(fn(entry) { "{entry.key}={entry.value}" }) == ["tea=5", "milk=2"]

test ["tea": 5, "milk": 2].joined(["milk": 7, "eggs": 12]) == [
  "tea": 5,
  "milk": 7,
  "eggs": 12,
]
test ["tea": 5, "milk": 2].joined(["milk": 7, "eggs": 12]).keys() == [
  "tea",
  "milk",
  "eggs",
]

test ["a": 1, "b": 2] == ["b": 2, "a": 1]
test ["a": 1, "b": 2] != ["a": 1]
test ["a": 1, "b": 2].keys() != ["b": 2, "a": 1].keys()

test Set(["x", "y", "x"]).count == 2
test listed(Set(["x", "y", "z", "x"])) == ["x", "y", "z"]
test {
  const none: Set<Text> = Set([])
  none.is_empty() and none.count == 0
}
test not Set([1]).is_empty()

test Set(["x", "y"]).contains("x")
test not Set(["x", "y"]).contains("z")

test Set(["x", "y"]).add("z") == Set(["x", "y", "z"])
test Set(["x", "y"]).add("x") == Set(["x", "y"])
test listed(Set(["x", "y"]).add("z").add("x")) == ["x", "y", "z"]

test Set(["x", "y"]).remove("x") == Set(["y"])
test Set(["x", "y"]).remove("z") == Set(["x", "y"])

test Set(["x", "y", "z"]).both(Set(["z", "y", "w"])) == Set(["y", "z"])
test listed(Set(["x", "y", "z"]).both(Set(["z", "y", "w"]))) == ["y", "z"]
test Set(["x"]).both(Set(["y"])).is_empty()

test Set(["x", "y"]).either(Set(["y", "w"])) == Set(["x", "y", "w"])
test listed(Set(["x", "y"]).either(Set(["y", "w"]))) == ["x", "y", "w"]

test Set(["x", "y", "z"]).without(Set(["y", "w"])) == Set(["x", "z"])
test Set(["x"]).without(Set(["x"])).is_empty()

test Set([1, 2]) == Set([2, 1])
test Set([1, 2]) != Set([1])
