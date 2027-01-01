module X "Try things."

fn count() -> Int {
  var seen = 0
  const bump = fn(n: Int) { n + seen }
  seen += 1
  bump(1)
}
