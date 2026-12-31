goal Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

module Bill for Bill

error NoPeople "Nobody is at the table."

fn split(cents: Int, people: Int) -> List<Int> fails NoPeople
  keeps adds_up, first_pay_more
{
  if people <= 0 { fail NoPeople }
  const each = cents.quotient(people)
  const left = cents.remainder(people)
  var shares: List<Int> = []
  for place in 0 until people { shares = shares.add(if place < left { each + 1 } else { each }) }
  shares
}

test split(cents: 1000, people: 4) == [250, 250, 250, 250]
test first_pay_more: split(cents: 1000, people: 3) == [334, 333, 333]
test split(cents: 1000, people: 0) fails NoPeople
test adds_up: for any cents in 0 to 100_000, people in 1 to 12 {
  const shares = split(cents, people)
  shares.sum() == cents
}
test {
  const shares = split(cents: 5, people: 2)
  shares.count == 2
  shares.first() == Some(3)
}
test adds_up skipped "The service it needs is down this week." { split(cents: 1, people: 1) == [1] }

speed "a long table" { split(cents: 1_000_000, people: 500) }
