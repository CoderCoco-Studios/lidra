goal Fees "Work out a late fee."
  rule never_negative "A fee is never below zero."

module Fees for Fees

fn fee(days: Int) -> Int
  keeps never_negative
{
  days * 25
}
test never_negativ: fee(2) == 50
