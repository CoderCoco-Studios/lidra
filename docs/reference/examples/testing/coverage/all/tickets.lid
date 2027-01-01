module Tickets "Sell seats for one evening, and never more than there are."
  rule never_oversold "No more tickets are sold than there are seats."
  rule cheaper_young "A child pays half, rounded down to a whole cent."
  choice groups "Ten or more seats in one sale get a tenth off. A coupon lost: nobody kept them."

type Buyer = Adult | Child

error SoldOut(left: Int) "Only {left} seats are left."

const seats = 40
const full_price = 1250

fn price(buyer: Buyer) -> Int
  keeps cheaper_young
{
  match buyer {
    Adult => full_price
    Child => full_price.quotient(2)
  }
}
test cheaper_young: price(Child) == 625

fn total(buyers: List<Buyer>) -> Int
  keeps groups
{
  const sum = buyers.map(price).sum()
  if buyers.count >= 10 { sum - sum.quotient(10) } else { sum }
}
test groups: total([Adult, Child]) == 1875
test groups {
  const nine = [Adult, Adult, Adult, Adult, Adult, Adult, Adult, Adult, Adult]
  total(nine) == 11250
  total(nine.add(Adult)) == 11250
}

fn sell(sold: Int, wanted: Int) -> Int fails SoldOut
  keeps never_oversold
{
  if sold + wanted > seats { fail SoldOut(seats - sold) }
  sold + wanted
}
test never_oversold: sell(sold: 38, wanted: 5) fails SoldOut(2)
test never_oversold: sell(sold: 38, wanted: 2) == 40

fn shown(cents: Int) -> Text {
  const part = cents.remainder(100)
  if part < 10 {
    "{cents.quotient(100)}.0{part}"
  } else {
    "{cents.quotient(100)}.{part}"
  }
}

fn refund(cents: Int, days_before: Int) -> Int {
  if days_before >= 7 { return cents }
  const kept = cents.quotient(4)
  cents - kept
}

test refund(cents: 1000, days_before: 10) == 1000
test refund(cents: 1000, days_before: 1) == 750

fn beep(terminal: system.Terminal)
  untested "Only a person can hear the bell."
{
  terminal.print("\u{7}")
}

fn run(terminal: system.Terminal) fails SoldOut {
  const sold = try sell(sold: 0, wanted: 2)
  terminal.print("{sold} sold for {shown(total([Adult, Child]))}")
  beep(terminal)
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    SoldOut as problem => system.exit(1, saying: problem.message)
  }
}
