goal Promises "Show a function that asks a promise of its type."

module Promises for Promises

fn count_of<T: Equal>(items: List<T>, wanted: T) -> Int {
  var count = 0
  for item in items {
    if item == wanted { count += 1 }
  }
  count
}
test count_of(items: [1, 2, 1], wanted: 1) == 2
test count_of(items: ["a", "b"], wanted: "c") == 0

fn top<T: Ordered>(items: List<T>) -> Option<T> {
  var best = items.first() else return None
  for item in items {
    if item > best { best = item }
  }
  Some(best)
}
test top([3, 9, 4]) == Some(9)
test top(["pear", "apple"]) == Some("pear")

fn main(terminal: Terminal) {
  terminal.print("{count_of(items: [1, 2, 1], wanted: 1)}")
  terminal.print(top(["pear", "apple"]) else "nothing")
}
