goal Tally "Show the statements of a block."

module Tally for Tally

type Basket {
  owner: Text
  prices: List<Decimal>
}

fn total(prices: List<Decimal>) -> Decimal {
  var sum = 0.0
  for price in prices { sum += price }
  sum
}

fn numbered(names: List<Text>) -> List<Text> {
  var lines: List<Text> = []
  for place, name in names { lines = lines.add("{place + 1}. {name}") }
  lines
}

fn stock(counts: Map<Text, Int>) -> Int {
  var all = 0
  for _, count in counts { all += count }
  all
}

fn evens(up_to: Int) -> List<Int> {
  var found: List<Int> = []
  for n in 1 to up_to {
    if n.remainder(2) != 0 { continue }
    if found.count == 3 { break }
    found = found.add(n)
  }
  found
}

fn halvings(start: Int) -> Int {
  var left = start
  var turns = 0
  while left > 1 {
    left = left.quotient(2)
    turns += 1
  }
  turns
}

fn renamed(basket: Basket) -> Basket {
  var mine = basket
  mine.owner = "Bo"
  mine.prices[0] = 9
  mine
}

fn counted(words: List<Text>) -> Map<Text, Int> {
  var seen: Map<Text, Int> = [:]
  for word in words { seen[word] = (seen[word] else 0) + 1 }
  seen
}

fn first_long(words: List<Text>) -> Option<Text> {
  for word in words {
    if word.characters.count > 3 { return Some(word) }
  }
  None
}

test total([1.5, 2]) == 3.5
test numbered(["Ann", "Bo"]) == ["1. Ann", "2. Bo"]
test stock(["tea": 3, "milk": 2]) == 5
test evens(100) == [2, 4, 6]
test halvings(16) == 4
test renamed(Basket(owner: "Ann", prices: [1, 2])) == Basket(owner: "Bo", prices: [9, 2])
test counted(["a", "b", "a"]) == ["a": 2, "b": 1]
test first_long(["tea", "milk"]) == Some("milk")
