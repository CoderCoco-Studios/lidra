goal Shop "Take orders for tea."

module Shop for Shop

type Payment = Cash | Card(last4: Text)
type Drawer = Cash | Coupons

fn main(terminal: Terminal) {
  const paid = Cash
  terminal.print(if paid is Card(_) { "card" } else { "cash" })
}
