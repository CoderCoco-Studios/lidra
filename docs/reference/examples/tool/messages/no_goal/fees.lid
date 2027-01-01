module Fees

fn fee(days: Int) -> Int { days * 25 }
test fee(2) == 50
