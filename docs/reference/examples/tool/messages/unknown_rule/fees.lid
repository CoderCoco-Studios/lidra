module Fees "Work out a late fee."
  rule never_negative "A fee is never below zero."

fn fee(days: Int) -> Int
  keeps never_negativ
{
  days * 25
}
test never_negative: fee(2) == 50
