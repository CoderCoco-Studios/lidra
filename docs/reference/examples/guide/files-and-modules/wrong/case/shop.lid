goal Shop "Sell tea, and give every customer a receipt."
  rule every_sale "Every sale is charged with tax."

module Shop for Shop

import Order, Line, Card, vat from Orders
import receipt from Receipts

fn main(terminal: Terminal) {
  const tea = Line(name: "Tea", price: 2.50)
  const order = Order(buyer: "Ann", lines: [tea, tea], payment: Card("4242"))
  terminal.print(receipt(order))
  terminal.print("Tax is {vat * 100} percent.")
}

test every_sale: vat > 0
