module Tea "Tell people what their tea costs."

export fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }
test price(2) == 2
