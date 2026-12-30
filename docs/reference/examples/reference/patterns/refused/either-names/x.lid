goal X "Try things."

module X for X

type Payment = Cash | Card(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cash | Card(last4) => "paid"
  }
}
