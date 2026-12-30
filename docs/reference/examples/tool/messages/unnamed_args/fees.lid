goal Fees "Work out a late fee."

module Fees for Fees

fn fee(days: Int, rate: Int) -> Int { days * rate }
test fee(2, 25) == 50
