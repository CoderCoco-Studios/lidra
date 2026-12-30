goal Slow "Show a const that takes too long to work out."

module Slow for Slow

fn count_to(limit: Int) -> Int {
  var count = 0
  while count < limit { count += 1 }
  count
}

const big = count_to(20_000_000)
