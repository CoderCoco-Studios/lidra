goal Fees "Work out a late fee."
  rule never_negative "A fee is never below zero."

module Fees for Fees

fn fee(days: Int) -> Int
  keeps never_negative
{
  if days < 0 { 0 } else { days * 25 }
}

fn double(n: Int) -> Int { n * 2 }
test never_negative: double(2) == 4
test fee(2) == 50
