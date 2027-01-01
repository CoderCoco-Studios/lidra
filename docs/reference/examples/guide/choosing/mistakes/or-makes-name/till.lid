module Till "Take payment for tea."

type Payment = Cash | Card(last4: Text) | Gift(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Card(last4) | Gift(last4) => last4
  }
}

fn main(terminal: system.Terminal) { terminal.print(said(Cash)) }
