tests for Prices

export test fn tea(count: Int) -> Item {
  Item.mock(name: "Tea", cents: 450, count)
}

test never_free: cost(Item.mock()) >= 1
test cost(tea(2)) == 900
test Item.mock() == Item(name: "text", cents: 1, count: 1)
