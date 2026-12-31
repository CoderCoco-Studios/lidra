goal Till "Take payment for tea."

module Till for Till

type Payment = Cash | Card(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "Paid in cash"
    Card(last4) if last4 == "0000" => "A test card"
  }
}

fn main(terminal: Terminal) { terminal.print(said(Cash)) }
