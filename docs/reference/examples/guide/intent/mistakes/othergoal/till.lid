module Till "Count the money."
  rule whole "Whole cents only."

import lowest from Shop

fn price() -> Int
  keeps whole, Shop.no_free_tea
{
  250 * lowest()
}
test whole: price() == 250
