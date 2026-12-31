goal Fees "Work out a late fee."

module Fees for Fees

fn fee(days: Int) -> Int {
  if days > 0 { days * 25 }
}
test fee(2) == 50
