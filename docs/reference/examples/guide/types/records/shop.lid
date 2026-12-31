goal Shop "Take orders for tea."

module Shop for Shop

type Payment = Cash | Card(last4: Text) | Voucher(code: Text, worth: Decimal)

type Order {
  buyer: Text
  note: Option<Text>
  payment: Payment
}

fn describe(order: Order) -> Text {
  const how = match order.payment {
    Cash => "cash"
    Card(last4) => "card ending {last4}"
    Voucher(code, worth) => "voucher {code} worth {worth}"
  }
  "{order.buyer} pays by {how}"
}

fn main(terminal: Terminal) {
  const first = Order(buyer: "Ann", note: None, payment: Cash)
  const second = Order(
    buyer: "Bo",
    note: Some("No sugar"),
    payment: Card("4242"),
  )
  const third = Order(
    buyer: "Cy",
    note: None,
    payment: Voucher(code: "TEA5", worth: 5),
  )
  terminal.print(describe(first))
  terminal.print(describe(second))
  terminal.print(describe(third))
  terminal.print(if first == second { "same" } else { "different" })
  terminal.print(second.note else "no note")
}
