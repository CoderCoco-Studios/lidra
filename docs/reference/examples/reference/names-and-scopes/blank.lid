goal Blank "Show the name that stands for nothing."

module Blank for Blank

fn first(pair: List<Int>) -> Int {
  match pair {
    [one, _] => one
    _ => 0
  }
}
test first([4, 5]) == 4

fn ignore(_: Int) -> Int { _ }
