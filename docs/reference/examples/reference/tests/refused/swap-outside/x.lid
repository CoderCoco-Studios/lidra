module X "Try things."

fn price() -> Int { 4 }

test {
  swap price with fn() { 5 } "The price changes."
  price() == 5
}

