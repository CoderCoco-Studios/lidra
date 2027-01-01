module Shop "Sell tea."

fn price(cost: Decimal, count: Int) -> Decimal { cost * count }
test price(2.50, 2) == 5
