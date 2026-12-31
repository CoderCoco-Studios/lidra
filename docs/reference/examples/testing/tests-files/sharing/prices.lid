goal Prices "Say what things cost, in whole cents."
  rule never_free "Nothing costs less than one cent."

module Prices for Prices

export type Item {
  name: Text
  cents: Int
  count: Int
  rule never_free "An item costs at least one cent." { cents >= 1 }
  rule some "An item is bought at least once." { count >= 1 }
}

export fn cost(item: Item) -> Int
  keeps never_free
{
  item.cents * item.count
}
