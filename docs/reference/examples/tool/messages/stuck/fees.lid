goal Fees "Work out a late fee."

module Fees for Fees

fn fee(days: Int) -> Int {
  var left = days
  while left > 0 { left += 1 }
  left
}
test fee(2) == 0
