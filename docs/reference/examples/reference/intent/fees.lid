goal Fees "Tell a library what each reader owes."
  rule top_fee "One book never costs more than 5."
  choice whole_days "Counts whole days. Hours lost: the desk writes down only dates."

module Fees for Fees

const each = 0.25
  choice quarter "The desk has only quarters."

export fn fee(days: Int) -> Decimal
  goal "What one late book costs its reader."
  rule never_negative "A fee is never below zero."
  keeps top_fee, whole_days
{
  (each * days).within(low: 0, high: 5)
}
test top_fee: fee(90) == 5
test never_negative: fee(-3) == 0
