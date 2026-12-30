goal Orders in Shop "Know what each order costs."
  rule never_negative "An order never costs less than nothing."

module Orders for Orders

export type Order {
  buyer: Text
  lines: List<Line>
  payment: Payment
}

export type Line {
  name: Text
  price: Decimal
}

export type Payment = Cash | Card(last4: Text)

export const vat = 0.2

const smallest = 0

export fn total(order: Order) -> Decimal
  keeps never_negative, Shop.every_sale
{
  var sum: Decimal = 0
  for line in order.lines { sum += line.price }
  if sum < smallest { smallest } else { with_vat(sum) }
}
test never_negative: total(Order(
  buyer: "Ann",
  lines: [Line(name: "Refund", price: -5)],
  payment: Cash,
)) == 0
test Shop.every_sale: total(Order(
  buyer: "Bo",
  lines: [Line(name: "Tea", price: 10)],
  payment: Cash,
)) == 12

fn with_vat(sum: Decimal) -> Decimal { sum * (1 + vat) }
