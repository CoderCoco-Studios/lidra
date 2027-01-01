module Shop "Sell tea."

fn price(cost: Decimal, count: Int) -> Decimal { cost * count }
test price(count: 2, cost: 2.50) == 5
