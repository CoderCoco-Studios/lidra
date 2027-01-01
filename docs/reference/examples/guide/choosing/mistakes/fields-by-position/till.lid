module Till "Take payment for tea."

type Payment = Cash | Voucher(code: Text, worth: Decimal)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "Paid in cash"
    Voucher(a, b) => "Voucher {a}, worth {b}"
  }
}

fn main(terminal: system.Terminal) { terminal.print(said(Cash)) }
