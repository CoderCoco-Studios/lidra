module X "Try things."

fn letters(name: Text) -> Int {
  var count = 0
  for _ in name { count += 1 }
  count
}
