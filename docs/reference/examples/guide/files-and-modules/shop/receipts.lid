goal Receipts in Shop "Every customer can prove what they paid."
  rule adds_up "A receipt always shows the total that was charged."

module Receipts for Receipts

import Order, Payment, total as order_total from Orders

export fn receipt(order: Order) -> Text
  keeps adds_up
{
  const paid = match order.payment {
    Cash => "cash"
    Card(last4) => "card ending {last4}"
  }
  "{order.buyer} paid {order_total(order)} by {paid}."
}
test adds_up {
  const order = Order(buyer: "Ann", lines: [], payment: Card("4242"))
  receipt(order) == "Ann paid 0 by card ending 4242."
}
