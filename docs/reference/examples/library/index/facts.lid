goal Facts "Show how a test line states what an expression gives."

module Facts for Facts

test "a,b".split(",") == ["a", "b"]
test [3, 1, 2].sorted() == [1, 2, 3]
test "key=value".after("=") == Some("value")
test Int("forty") fails NotANumber("forty")
test not "tea".is_empty()
test {
  var stock = ["tea": 5]
  stock["milk"] = 2
  stock.keys() == ["tea", "milk"]
}
