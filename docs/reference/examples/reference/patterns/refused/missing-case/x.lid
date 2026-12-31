goal X "Try things."

module X for X

type Payment = Cash | Card(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Card(last4) if last4 == "0000" => "a test card"
  }
}
