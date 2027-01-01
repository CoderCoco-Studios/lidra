module X "Try things."

fn price(tea: Decimal, count: Int) -> Decimal { tea * count }

test price(2, 3) == 6
