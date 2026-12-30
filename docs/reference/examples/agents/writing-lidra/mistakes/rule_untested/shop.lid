goal Shop "Sell tea."
  rule never_free "Tea always costs something."

module Shop for Shop

fn price(cost: Decimal, count: Int) -> Decimal
  keeps never_free
{
  cost * count
}
