module Fees "Work out a late fee."

fn fee(days: Int) -> Int {
  var rate = 25
  const unused = 3
  days * rate
}
test fee(2) == 50
