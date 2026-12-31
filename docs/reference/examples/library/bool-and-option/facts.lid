goal Facts "State how Bool, Option and comparison behave."

module Facts for Facts

type Point {
  x: Int
  y: Int
}

type Size = Small | Large
type Level: Int
type Shape = Circle(radius: Decimal) | Square(side: Decimal)

test true and not false
test false or true
test not (true and false)
test (1 < 2) == true
test true != false
test not 1 == 2

test Some(1) == Some(1)
test Some(1) != Some(2)
test Some(1) != None
test [1, 2, 3][0] == Some(1)
test [1, 2, 3][3] == None
test ["tea": 5]["jam"] == None
test ([1, 2, 3][3] else 0) == 0
test ([1, 2, 3][0] else 0) == 1
test ([1, 2, 3][7] else [1, 2, 3][1] else 0) == 2
test Some(5) is Some(_)
test not (Some(5) is None)
test {
  const nested: Option<Option<Int>> = Some(None)
  nested != None and nested == Some(None)
}

test 1 == 1.0
test "tea" == "tea"
test [1, 2] == [1, 2]
test [1, 2] != [2, 1]
test ["a": 1, "b": 2] == ["b": 2, "a": 1]
test Set([1, 2]) == Set([2, 1])
test Point(x: 1, y: 2) == Point(x: 1, y: 2)
test Point(x: 1, y: 2) != Point(x: 2, y: 1)
test Small == Small
test Small != Large
test Circle(radius: 1) != Square(side: 1)
test Circle(radius: 1.0) == Circle(radius: 1)
test Level(1) < Level(2)
test Level(2) == Level(2)

test 2 < 2.5
test "apple" < "apples"
test "Zebra" < "apple"
test Date(year: 2027, month: 1, day: 5) < Date(year: 2027, month: 2, day: 1)
test 90.seconds > 1.minutes
test least(a: 3, b: 5) == 3
test most(a: "pear", b: "apple") == "pear"
