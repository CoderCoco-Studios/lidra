goal Fees "Work out a late fee."

module Fees for Fees

fn fee(days: Int) -> Int {
  var rate = 25
  const unused = 3
  days * rate
}
test fee(2) == 50
