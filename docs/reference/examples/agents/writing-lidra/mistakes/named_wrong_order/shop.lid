goal Shop "Sell tea."

module Shop for Shop

fn price(cost: Decimal, count: Int) -> Decimal { cost * count }
test price(count: 2, cost: 2.50) == 5
