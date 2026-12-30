goal Shop "Take orders for tea."

module Shop for Shop

type Payment = Cash | Card(last4: Text)
type Drawer = Cash | Coupons

fn main(terminal: Terminal) {
  const paid: Payment = Cash
  const other = Drawer.Cash
  terminal.print(if paid is Cash { "cash" } else { "card" })
  terminal.print(if other is Coupons { "coupons" } else { "cash" })
}
