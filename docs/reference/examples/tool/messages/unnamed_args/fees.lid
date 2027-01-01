module Fees "Work out a late fee."

fn fee(days: Int, rate: Int) -> Int { days * rate }
test fee(2, 25) == 50
