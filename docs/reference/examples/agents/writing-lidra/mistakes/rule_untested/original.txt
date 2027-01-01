module Shop "Sell tea."
  rule never_free "Tea always costs something."

fn price(cost: Decimal, count: Int) -> Decimal
  keeps never_free
{
  cost * count
}
