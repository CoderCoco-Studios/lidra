module Fees "Work out a late fee."

fn first_fee(fees: List<Int>) -> Int { fees.first() }
test first_fee([1]) == 1
