goal Receipts in Shop "Every customer can prove what they paid."
  rule adds_up "A receipt always shows the total that was charged."

module Receipts for Receipts

import Item, Line, Order, OrderId, Size, total from Orders
import slugify from js "slugify" for Receipts
  access none
  rule plain_address "A page address has only small letters, digits and dashes."

export fn receipt(order: Order) -> Text
  keeps adds_up
{
  const lines = order.lines.map(line_text).join("\n")
  """
  Order {order.id.value}
  {lines}
  Total {money(total(order))}
  """
}
test adds_up: for any order: Order {
  receipt(order).contains("Total {money(total(order))}")
}

fn money(amount: Decimal) -> Text { amount.to_text(places: 2) }

fn line_text(line: Line) -> Text {
  const name = match line.item {
    Tea => "Tea"
    Cup(Small) => "Small cup"
    Cup(Large) => "Large cup"
  }
  "{line.quantity} x {name}, {money(line.price)}"
}

export fn address(id: OrderId) -> Text fails JSError
  keeps plain_address
{
  try slugify("order {id.value}", lower: true, strict: true)
}
test plain_address: address(OrderId("A 100!")) == "order-a-100"
