module Loans "Tell a library what each reader owes."

fn last_order(orders: List<Text>) -> Text {
  orders.last() else bug "Checkout never sends an empty list."
}

fn main(terminal: system.Terminal) {
  terminal.print(last_order(["tea"]))
  terminal.print(last_order([]))
  terminal.print("never printed")
}
