module X "Try things."

fn count() -> Int {
  const twice = fn(n: Int) -> Int { n * 2 }
  twice(2)
}
