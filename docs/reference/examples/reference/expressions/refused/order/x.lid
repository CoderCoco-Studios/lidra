module X "Try things."

fn price(tea: Decimal, count: Int) -> Decimal { tea * count }

test price(count: 3, tea: 2) == 6
