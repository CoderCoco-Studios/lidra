goal Fees "Tell a library what a late book costs."
  rule top_fee "One book never costs more than 5."
  choice whole_days "Counts whole days. Hours lost: the desk writes only dates."

module Fees for Fees

fn fee(days: Int) -> Decimal
  keeps top_fee, whole_days
{
  (0.25 * days).within(low: 0, high: 5)
}
test fee(2) == 0.50
test top_fee: fee(90) == 5
test whole_days: fee(1) == 0.25

fn main(terminal: Terminal) { terminal.print("{fee(3)}") }
