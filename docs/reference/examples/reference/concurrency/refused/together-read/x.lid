goal X "Try things."

module X for X

fn twice() -> Int {
  var total = 5
  together {
    const one = total + 1
    const two = total + 2
  }
  total = one + two
  total
}

test twice() == 13
