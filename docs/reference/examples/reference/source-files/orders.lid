goal Orders "Keep what a customer ordered."

module Orders for Orders

export type Payment = Cash | Card(last4: Text)

export type Order {
  buyer: Text
  payment: Payment
}

export const vat = 0.2

export fn total(order: Order) -> Decimal {
  if order.buyer == "" { 0 } else { 1 + vat }
}
test total(Order(buyer: "Ann", payment: Cash)) == 1.2

fn rounded(amount: Decimal) -> Decimal { amount + 0 }
test rounded(1.4) == 1.4
