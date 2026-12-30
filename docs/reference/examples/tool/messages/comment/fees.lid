goal Fees "Work out a late fee."

module Fees for Fees

// the daily rate
fn fee(days: Int) -> Int { days * 25 }
test fee(2) == 50
