module Fees "Work out a late fee."

fn fee(days: Int) -> Int { days * 25 }
fn fee(days: Int) -> Int { days * 30 }
test fee(2) == 50
