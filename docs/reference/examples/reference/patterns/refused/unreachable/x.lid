goal X "Try things."

module X for X

type Payment = Cash | Card(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    _ => "other"
    Card(_) => "card"
  }
}
