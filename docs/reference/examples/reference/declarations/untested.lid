goal Untested "Show untested where it is refused."
  rule never_negative "A price is never below zero."

module Untested for Untested

fn price(count: Int) -> Int
  keeps never_negative
  untested "It is too simple to test."
{
  if count < 0 { 0 } else { count }
}
test never_negative: price(-1) == 0
