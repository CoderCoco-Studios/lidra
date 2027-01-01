module X "Try things."

fn bump(shared n: Int) { n += 1 }

fn twice() -> Int {
  var total = 0
  together {
    bump(shared total)
    bump(shared total)
  }
  total
}
