goal Orders in Shop "Know what was bought and for how much."
  choice tax_last "Tax is worked out on the whole order. Per line lost: the rounding differs by cents."

module Orders for Orders

const tax = 0.20

export type OrderId: Text "Identifies one order."
export type Item = Tea | Cup(size: Size)
export type Size = Small | Large

export type Line {
  item: Item
  price: Decimal
  quantity: Int
}

export type Order {
  id: OrderId
  lines: List<Line>
  rule not_empty "An order has at least one line." { lines.count > 0 }
}

export fn total(order: Order) -> Decimal
  keeps tax_last
{
  var sum = 0.0
  for line in order.lines { sum += line.price * line.quantity }
  (sum * (1 + tax)).round(2)
}
test tax_last: total(order_of([0.03, 0.03, 0.03])) == 0.11

fn order_of(prices: List<Decimal>) -> Order fails Order.not_empty {
  const lines = prices.map(fn(price) { Line(item: Tea, price, quantity: 1) })
  try Order(id: OrderId("test"), lines)
}
test order_of([]) fails Order.not_empty
