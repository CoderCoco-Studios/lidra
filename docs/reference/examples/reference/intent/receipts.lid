goal Receipts in Shop "Print what was paid."
  rule adds_up "Lines add up to the total."

module Receipts for Receipts

import base from Shop

fn total(count: Int) -> Decimal
  keeps Shop.fair, adds_up
{
  base() * count
}
test Shop.fair: total(2) == 4
test adds_up: total(3) == 6
