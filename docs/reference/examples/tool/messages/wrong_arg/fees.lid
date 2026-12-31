goal Fees "Work out a late fee."

module Fees for Fees

fn fee(days: Int) -> Int { days * 25 }
test fee("two") == 50
