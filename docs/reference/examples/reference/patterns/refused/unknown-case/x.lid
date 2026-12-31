goal X "Try things."

module X for X

type Payment = Cash | Card(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Card(_) => "card"
    Coupon => "coupon"
  }
}
