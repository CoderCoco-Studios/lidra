goal Shop "Sell tea."

module Shop for Shop

fn price(cost: Decimal, count: Int) -> Decimal { cost * count }
test price(2.50, 2) == 5
