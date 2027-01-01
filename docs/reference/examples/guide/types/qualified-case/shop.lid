module Shop "Take orders for tea."

type Payment = Cash | Card(last4: Text)
type Drawer = Cash | Coupons

fn main(terminal: system.Terminal) {
  const paid: Payment = Cash
  const other = Drawer.Cash
  terminal.print(if paid is Cash { "cash" } else { "card" })
  terminal.print(if other is Coupons { "coupons" } else { "cash" })
}
