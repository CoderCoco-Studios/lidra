module Fees "Work out a late fee."

fn first_fee(fees: List<Int>) -> Int { fees.first() + 1 }
test first_fee([1]) == 2
