goal Till "Take payment for tea."

module Till for Till

type Payment = Cash | Voucher(code: Text, worth: Decimal)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "Paid in cash"
    Voucher(a, b) => "Voucher {a}, worth {b}"
  }
}

fn main(terminal: Terminal) { terminal.print(said(Cash)) }
