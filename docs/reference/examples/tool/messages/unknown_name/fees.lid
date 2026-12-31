goal Fees "Work out a late fee."

module Fees for Fees

const per_day = 25

fn fee(days: Int) -> Int { days * per_dey }
test fee(2) == 50
