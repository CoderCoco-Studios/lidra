tests for Tea

test fn two_teas() -> Decimal { price(2, count: 2) }

test {
  const paid = two_teas()
  paid == 4
}
