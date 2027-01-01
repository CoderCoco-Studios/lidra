module Shop "Take orders for tea."

type Payment = Cash | Card(last4: Text)

fn main(terminal: system.Terminal) {
  var paid = Card("1234")
  paid.last4 = "9999"
  terminal.print(if paid is Cash { "cash" } else { "card" })
}
