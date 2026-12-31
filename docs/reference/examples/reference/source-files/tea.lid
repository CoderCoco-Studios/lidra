goal Tea "Tell people what their tea costs."

module Tea for Tea

export fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }
test price(2) == 2
