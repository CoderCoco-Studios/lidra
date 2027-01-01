module X "Try things."

fn shape(numbers: List<Int>) -> Int {
  match numbers {
    [] => 0
    [only] => only
  }
}
