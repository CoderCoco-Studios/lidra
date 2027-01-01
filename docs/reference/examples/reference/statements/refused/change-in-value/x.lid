module X "Try things."

fn next(n: Int) -> Int {
  var more = n
  const old = (more = 4)
  more + old
}
