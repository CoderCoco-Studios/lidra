goal Till "Take payment for tea."

module Till for Till

type Payment = Cash | Card(last4: Text)

fn said(payment: Payment) -> Text {
  match payment {
    Cahs => "Paid in cash"
    Card(last4) => "Card ending {last4}"
  }
}

fn main(terminal: Terminal) { terminal.print(said(Cash)) }
