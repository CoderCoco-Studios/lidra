goal Fees "Tell a library what each reader owes for late books."

module Fees for Fees

fn fee(days: Int) -> Decimal
  goal "What one late book costs its reader."
  rule top_fee "One book never costs more than 5."
{
  (0.25 * days).within(low: 0, high: 5)
}
test top_fee: fee(90) == 5

fn two(days: Int) -> Decimal
  keeps top_fee
{
  fee(days) * 2
}
