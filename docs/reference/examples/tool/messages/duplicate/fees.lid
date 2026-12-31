goal Fees "Work out a late fee."

module Fees for Fees

fn fee(days: Int) -> Int { days * 25 }
fn fee(days: Int) -> Int { days * 30 }
test fee(2) == 50
