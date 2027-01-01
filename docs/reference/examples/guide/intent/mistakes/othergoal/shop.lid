module Shop "Sell tea over a counter."
  rule no_free_tea "Nothing leaves the shop for less than its price."

export fn lowest() -> Int
  keeps no_free_tea
{
  1
}
test no_free_tea: lowest() == 1
