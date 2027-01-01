module Fees "Work out a late fee."

fn fee(days: Int) -> Int {
  const sum = 0
  sum = days * 25
  sum
}
test fee(2) == 50
