module X "Try things."

fn last(numbers: List<Int>) -> Int {
  match numbers {
    [..rest, last] => last
    _ => 0
  }
}
