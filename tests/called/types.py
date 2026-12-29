# What a type checker makes of the packages.
import datetime
from decimal import Decimal
from typing import assert_type

import orders
import prices
import wide

line = prices.Line(name="Tea", price=Decimal("2.5"), count=1)
assert_type(prices.total(prices.Order(lines=[line])), Decimal)
assert_type(prices.twice(n=1), int)
assert_type(prices.oldest(first=line), prices.Line | None)
assert_type(prices.keep_those(lines=[line], pick=lambda it: it.count > 1), list[prices.Line])
assert_type(prices.MOST_LINES, int)
try:
    orders.load(name="a", files=orders.Files.all.inside("shop"))
except orders.Missing as why:
    assert_type(why.name, str)


def area(shape: wide.Shape) -> float:
    match shape:
        case wide.Circle(size=size):
            return size
        case wide.Nowhere() | wide.Path() | wide.Both():
            return 0


def days(all: wide.All) -> dict[datetime.date, int]:
    return all.days


prices.twice(1)  # type: ignore[call-arg]
prices.total("order")  # type: ignore[arg-type]
orders.dice(orders.Clock.all)  # type: ignore[arg-type]
line.count = 5  # type: ignore[misc]
