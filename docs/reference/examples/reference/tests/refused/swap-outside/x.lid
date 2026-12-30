goal X "Try things."

module X for X

fn price() -> Int { 4 }

test {
  swap price with fn() { 5 } "The price changes."
  price() == 5
}

