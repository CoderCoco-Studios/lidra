goal Till "Take payment for tea."

module Till for Till

type Payment = Cash | Card(last4: Text) | Gift(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Card(last4) | Gift(last4) => last4
  }
}

fn main(terminal: Terminal) { terminal.print(said(Cash)) }
