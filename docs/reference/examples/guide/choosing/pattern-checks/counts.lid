goal Counts "Add up what a tea shop sold."

module Counts for Counts

type Payment = Cash | Voucher(code: Text, worth: Decimal)

fn main(terminal: Terminal) {
  const limit = 3
  const n = 3
  const paid = Voucher(code: "TEA5", worth: 5)
  match n {
    m if m == limit => terminal.print("at the limit")
    _ => terminal.print("not")
  }
  match paid {
    Voucher(code: label) => terminal.print(label)
    Cash => terminal.print("cash")
  }
  terminal.print("a=b".after("=") else "none")
  terminal.print("a=b".before("=") else "none")
}
