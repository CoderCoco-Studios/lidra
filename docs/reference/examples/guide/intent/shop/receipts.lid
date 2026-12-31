goal Receipts in Shop "Print what the customer paid."
  rule shows_total "A receipt always shows the total."

module Receipts for Receipts

export fn receipt(cents: Int) -> Text
  keeps shows_total, Shop.cents
{
  "Total: {cents} cents"
}
test shows_total: receipt(250) == "Total: 250 cents"
test Shop.cents: receipt(1) == "Total: 1 cents"
