goal Receipts "Print what a customer paid."

module Receipts for Receipts

import Order, Payment, total as order_total, vat from Orders
import stamp from file "stamp.svg"

fn line(order: Order) -> Text {
  match order.payment {
    Cash => "{order.buyer} paid {order_total(order)} in cash, VAT {vat}"
    Card(last4) => "{order.buyer} paid by card {last4}"
  }
}
test line(Order(buyer: "Ann", payment: Cash)) == "Ann paid 1.2 in cash, VAT 0.2"

fn main(terminal: Terminal) {
  const paid: Payment = Card("4242")
  terminal.print(line(Order(buyer: "Bo", payment: paid)))
  terminal.print("The stamp is {stamp.bytes.count} bytes.")
}
