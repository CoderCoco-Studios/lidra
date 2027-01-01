module X "Try things."

fn level(found: Option<Bool>) -> Int {
  match found {
    Some(true) => 1
    None => 2
  }
}
