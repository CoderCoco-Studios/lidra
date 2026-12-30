from decimal import Decimal

from prices import LidraBug, Line, NoSuchCode, Order, in_cents, keep_those, total

tea = Line(name="Tea", price=Decimal("2.50"), count=3)
milk = Line(name="Milk", price=Decimal("1000.50"), count=1)

print(total(Order(lines=[tea], code="TEN")))
print(total(Order(lines=[tea])))

try:
    total(Order(lines=[tea], code="HALF"))
except NoSuchCode as error:
    print(error.code, "|", error)

print(in_cents(amount=9), in_cents(amount=9, rate=1000))

try:
    in_cents(amount=2**62, rate=5000)
except LidraBug as bug:
    print(bug)

print(keep_those(lines=[tea, milk], pick=lambda line: line.count > 1))

try:
    total(Order(lines=[Line(name="Tea", price=2.5, count=3)]))
except TypeError as error:
    print("TypeError |", error)
