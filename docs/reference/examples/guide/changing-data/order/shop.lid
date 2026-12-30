goal Shop "Take orders for tea."

module Shop for Shop

type Payment = Cash | Card(last4: Text)

type Line {
  item: Text
  count: Int
}

type Order {
  buyer: Text
  note: Option<Text>
  payment: Payment
  lines: List<Line>
}

fn summary(order: Order) -> Text {
  const note = order.note else "no note"
  "{order.buyer}: {order.lines.count} lines, {note}"
}

fn main(terminal: Terminal) {
  var order = Order(
    buyer: "Ann",
    note: None,
    payment: Cash,
    lines: [Line(item: "tea", count: 1)],
  )
  const before = order
  order.note = Some("Leave at the door")
  order.lines[0].count = 2
  order.lines = order.lines.add(Line(item: "cake", count: 1))
  const other = order.copy(buyer: "Bo", payment: Card("4242"))
  terminal.print(summary(order))
  terminal.print(summary(before))
  terminal.print(summary(other))
}
