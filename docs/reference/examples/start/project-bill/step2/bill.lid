module Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  rule whole_cents "An amount is in whole cents and is not negative."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

error NobodyPays "A bill needs at least one person."
error BadAmount(typed: Text) "\"{typed}\" is not an amount of money, such as 12.50."

fn split(cents: Int, people: Int) -> List<Int> fails NobodyPays
  keeps adds_up, first_pay_more
{
  if people < 1 { fail NobodyPays }
  const each = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 1 to people {
    shares = shares.add(if person <= extra { each + 1 } else { each })
  }
  shares
}
test adds_up: split(cents: 1000, people: 3) == [334, 333, 333]
test first_pay_more: split(cents: 5, people: 2) == [3, 2]
test split(cents: 1000, people: 0) fails NobodyPays

fn read_cents(typed: Text) -> Int fails BadAmount
  keeps whole_cents
{
  const amount = match Decimal(typed) {
    number => number * 100
    NotANumber => fail BadAmount(typed)
  }
  if amount < 0 or amount != amount.floor() { fail BadAmount(typed) }
  match amount.whole() {
    whole => whole
    TooBig => fail BadAmount(typed)
  }
}
test read_cents("12.50") == 1250
test read_cents("7") == 700
test whole_cents: read_cents("0.125") fails BadAmount("0.125")
test whole_cents: read_cents("-3") fails BadAmount("-3")
test read_cents("lots") fails BadAmount("lots")

fn money(cents: Int) -> Text { (cents / 100).to_text(places: 2) }
test money(1250) == "12.50"
test money(5) == "0.05"

fn run(terminal: system.Terminal) fails NobodyPays, BadAmount {
  const total = try read_cents("45.80")
  for share in try split(cents: total, people: 3) {
    terminal.print(money(share))
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NobodyPays | BadAmount as problem => system.exit(1, saying: problem.message)
  }
}
