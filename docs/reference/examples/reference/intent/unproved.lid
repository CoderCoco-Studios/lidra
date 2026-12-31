goal Unproved "Show a rule that no test proves."
  rule never_negative "A fee is never below zero."
  choice whole_days "Counts whole days. Hours lost: the desk writes only dates."

module Unproved for Unproved

fn fee(days: Int) -> Int
  keeps never_negative, whole_days
{
  if days < 0 { 0 } else { days }
}
test fee(2) == 2
