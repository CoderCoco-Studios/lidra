goal Loans "Tell a library what each reader owes."

module Loans for Loans

error Negative(days: Int) "{days} is less than nothing."

fn fee(days: Int) -> Decimal fails Negative {
  const rate = if days < 0 { fail Negative(days) } else { 0.25 }
  rate * days
}

fn main(terminal: Terminal) {
  match fee(-2) {
    amount => terminal.print("{amount}")
    Negative(days) => terminal.print("negative: {days}")
  }
}
