module Fees "Work out a late fee."

fn fee(days: Int) -> Int { days * 25 }
test fee("two") == 50
