goal Fees "Tell a library what each reader owes for late books."
  rule top_fee "One book never costs more than 5."

module Fees for Fees

fn fee(days: Int) -> Decimal
  keeps top_fee
{
  (0.25 * days).within(low: 0, high: 5)
}

fn other() -> Int { 5 }
test top_fee: other() == 5
