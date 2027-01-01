module Fees "Work out a late fee."

const per_day = 25

fn fee(days: Int) -> Int { days * per_dey }
test fee(2) == 50
