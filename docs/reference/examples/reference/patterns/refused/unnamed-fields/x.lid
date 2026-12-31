goal X "Try things."

module X for X

type Payment = Cash | Gift(code: Text, left: Decimal)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Gift("X", 0) => "empty"
    Gift(code: _) => "gift"
  }
}
