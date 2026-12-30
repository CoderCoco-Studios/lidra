goal Till "Take payment for tea."

module Till for Till

type Payment = Cash | Card(last4: Text) | Voucher(code: Text, worth: Decimal)

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "Paid in cash"
    Card(last4) if last4 == "0000" => "A test card"
    Card(last4) => "Card ending {last4}"
    Voucher(worth: 0, code: _) => "An empty voucher"
    Voucher(code, worth) => "Voucher {code}, worth {worth}"
  }
}

fn main(terminal: Terminal) {
  terminal.print(said(Cash))
  terminal.print(said(Card("0000")))
  terminal.print(said(Card("4242")))
  terminal.print(said(Voucher(code: "TEA5", worth: 0)))
  terminal.print(said(Voucher(code: "TEA5", worth: 5)))
}
