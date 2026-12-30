goal Shop "Sell tea over a counter."
  rule no_free_tea "Nothing leaves the shop for less than its price."

goal Till "Count the money."
  rule whole "Whole cents only."

module Shop for Till

fn price() -> Int
  keeps whole, Shop.no_free_tea
{
  250
}
