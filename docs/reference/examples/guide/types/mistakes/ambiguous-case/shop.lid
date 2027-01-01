module Shop "Take orders for tea."

type Payment = Cash | Card(last4: Text)
type Drawer = Cash | Coupons

fn main(terminal: system.Terminal) {
  const paid = Cash
  terminal.print(if paid is Card(_) { "card" } else { "cash" })
}
