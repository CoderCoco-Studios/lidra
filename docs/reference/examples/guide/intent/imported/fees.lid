goal Fees "Tell a library what each reader owes for late books."
  rule top_fee "One book never costs more than 5."

module Fees for Fees

export fn fee(days: Int) -> Decimal
  goal "What one late book costs its reader."
  keeps top_fee
{
  (0.25 * days).within(low: 0, high: 5)
}
test top_fee: fee(90) == 5
