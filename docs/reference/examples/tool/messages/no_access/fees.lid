module Fees "Work out a late fee."

fn fee(days: Int) -> Int {
  terminal.print("working")
  days * 25
}
test fee(2) == 50
