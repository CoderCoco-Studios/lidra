goal Fees "Work out a late fee."
  rule never_negative "A fee is never below zero."

module Fees for Fees

fn fee(days: Int) -> Int
  keeps never_negativ
{
  days * 25
}
test never_negative: fee(2) == 50
