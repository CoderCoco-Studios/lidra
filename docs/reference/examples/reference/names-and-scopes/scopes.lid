goal Scopes "Show where each name can be used."

module Scopes for Scopes

const limit = 3

type Reading = Missing | Value(amount: Int)

fn sum(readings: List<Reading>) -> Int {
  var total = 0
  for reading in readings {
    if reading is Value(amount) {
      const capped = if amount > limit { limit } else { amount }
      total += capped
    }
  }
  for reading in readings {
    if reading is Missing { total -= 1 }
  }
  total
}

fn main(terminal: Terminal) {
  const double = fn(amount: Int) { amount * 2 }
  terminal.print("{double(sum([Value(2), Missing, Value(9)]))}")
}
