goal Basket "Add up what a basket costs."
  rule adds_up "The total is the sum of every item's cost."

module Basket for Basket

import Item, cost from Prices

fn total(items: List<Item>) -> Int
  keeps adds_up
{
  items.map(cost).sum()
}

fn main(terminal: Terminal) { terminal.print("{total([])}") }
