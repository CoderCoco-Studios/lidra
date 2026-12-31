goal Loans "Tell a library what each reader owes."

module Loans for Loans

fn last_order(orders: List<Text>) -> Text {
  orders.last() else bug "Checkout never sends an empty list."
}

fn main(terminal: Terminal) {
  terminal.print(last_order(["tea"]))
  terminal.print(last_order([]))
  terminal.print("never printed")
}
