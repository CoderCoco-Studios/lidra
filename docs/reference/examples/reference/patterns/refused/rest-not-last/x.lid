goal X "Try things."

module X for X

fn last(numbers: List<Int>) -> Int {
  match numbers {
    [..rest, last] => last
    _ => 0
  }
}
