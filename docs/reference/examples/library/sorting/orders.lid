goal Orders "List orders by customer, and each customer's largest order first."

module Orders for Orders

type Order {
  customer: Text
  total: Decimal
  placed: Date
}

fn line(order: Order) -> Text {
  const customer = order.customer.padded_end(to: 5, with: " ")
  const total = order.total.to_text(places: 2).padded(to: 6, with: " ")
  "{customer} {total}  {order.placed.to_text()}"
}

fn main(terminal: Terminal) {
  const orders = [
    Order(
      customer: "Mira",
      total: 30,
      placed: Date(year: 2027, month: 3, day: 1),
    ),
    Order(
      customer: "Ann",
      total: 12.5,
      placed: Date(year: 2027, month: 1, day: 9),
    ),
    Order(
      customer: "Mira",
      total: 45,
      placed: Date(year: 2027, month: 2, day: 2),
    ),
    Order(
      customer: "Ann",
      total: 80,
      placed: Date(year: 2027, month: 1, day: 5),
    ),
    Order(
      customer: "Bo",
      total: 12.5,
      placed: Date(year: 2027, month: 4, day: 4),
    ),
  ]
  terminal.print("By customer, largest first:")
  const by_customer = orders.sorted_by_each([
    rising(fn(order) { order.customer }),
    falling(fn(order) { order.total }),
  ])
  for order in by_customer { terminal.print(line(order)) }
  terminal.print("By date:")
  for order in orders.sorted_by(fn(order) { order.placed }) {
    terminal.print(line(order))
  }
  terminal.print("The two largest:")
  for order in orders.sorted_by(
    fn(order) { order.total },
    largest_first: true,
  )
    .take(2) { terminal.print(line(order)) }
}
