goal Shop "Sell things online, and be able to prove every sale."
  rule told_when_unsent "A receipt that could not be sent is reported, not dropped."

module Shop for Shop

import Item, Line, Order, OrderId from Orders
import Courier, DeliveryFailed, by_email from Delivery
import receipt from Receipts

const sample = Order(
  id: OrderId("A-100"),
  lines: [Line(item: Tea, price: 4.50, quantity: 2)],
)

fn deliver(courier: Courier, order: Order) -> Text
  keeps told_when_unsent
{
  match courier.send(receipt(order)) {
    DeliveryFailed as problem => return problem.message
  }
  "Sent the receipt for order {order.id.value}."
}
test told_when_unsent {
  const courier = Courier(fn(_) { fail DeliveryFailed("no network") })
  deliver(courier, order: sample) == "The receipt could not be sent: no network"
}

fn main(terminal: Terminal, net: Network) {
  const courier = by_email(net.only("mail.example.com"))
  terminal.print(deliver(courier, order: sample))
}
