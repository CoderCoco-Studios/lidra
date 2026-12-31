goal Shop "Take orders for tea."

module Shop for Shop

type Payment = Cash | Card(last4: Text)

fn main(terminal: Terminal) {
  var paid = Card("1234")
  paid.last4 = "9999"
  terminal.print(if paid is Cash { "cash" } else { "card" })
}
