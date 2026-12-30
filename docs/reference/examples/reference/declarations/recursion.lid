goal Recursion "Show functions that call themselves wrongly."

module Recursion for Recursion

fn down(count: Int) -> Int {
  if count == 0 { 0 } else { down(count - 1) }
}

recursive fn endless(count: Int) -> Int {
  if count == 0 { 0 } else { endless(count - 1) }
}

recursive fn plain(count: Int) -> Int
  ends "At once."
{
  count
}

recursive fn forever(count: Int) -> Int
  ends "Never."
{
  forever(count + 1)
}
