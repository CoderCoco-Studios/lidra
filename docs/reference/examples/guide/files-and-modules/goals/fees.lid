goal Library "Lend books, and get them back."
  rule fair "Nobody pays for the library's own mistakes."

goal Fees in Library "Tell a library what each reader owes."
  rule top_fee "One book never costs more than 5."

module Fees for Fees

export fn fee(days: Int, lost_by_us: Bool) -> Decimal
  keeps top_fee, Library.fair
{
  if lost_by_us { return 0 }
  (0.25 * days).within(low: 0, high: 5)
}
test top_fee: fee(days: 90, lost_by_us: false) == 5
test Library.fair: fee(days: 90, lost_by_us: true) == 0
