goal Fees "Work out a late fee."

module Fees for Fees

fn first_fee(fees: List<Int>) -> Int { fees.first() + 1 }
test first_fee([1]) == 2
