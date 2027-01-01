module X "Try things."

type Payment = Cash | Card(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cash | Card(last4) => "paid"
  }
}
