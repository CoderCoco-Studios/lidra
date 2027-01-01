module Till "Take payment for tea."

type Payment = Cash | Card(last4: Text) | Voucher(code: Text, worth: Decimal)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "Paid in cash"
    Card(last4) => "Card ending {last4}"
  }
}

fn main(terminal: system.Terminal) { terminal.print(said(Cash)) }
