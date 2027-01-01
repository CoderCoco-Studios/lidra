goal Split "Split a bill between friends."
  rule adds_up "The amounts of a bill of zero or more add up to the bill."
  choice cents_by_share "Left-over cents go one to a share, from the first name on, so ann:2 pays as ann twice would. One to a name lost: it favors who pays more shares."

module Split for Split

type Payer {
  name: Text
  shares: Int
}

error Usage "Give the bill and the names of who shares it."

fn amounts(cents: Int, counts: List<Int>) -> List<Int>
  keeps adds_up, cents_by_share
{
  var all = 0
  for count in counts { all += count }
  if all == 0 { return [] }
  const each = cents.div(all)
  var left = cents - each * all
  var owed: List<Int> = []
  for count in counts {
    const extra = left.within(low: 0, high: count)
    owed = owed.add(each * count + extra)
    left -= extra
  }
  owed
}
test adds_up: for any cents: Int {
  amounts(
    cents: cents.within(low: 0, high: 1000000),
    counts: [2, 1, 3],
  ).sum() == cents.within(low: 0, high: 1000000)
}
test cents_by_share: amounts(cents: 1000, counts: [2, 1]) == [667, 333]

fn shares(cents: Int, payers: List<Payer>) -> List<Text> {
  const owed = amounts(
    cents,
    counts: payers.map(fn(payer) { payer.shares }),
  )
  owed.paired(with: payers)
    .map(fn(pair) {
      "{pair.right.name} {(pair.left / 100).to_text(places: 2)}"
    })
}
test shares(
  cents: 900,
  payers: [Payer(name: "ann", shares: 1), Payer(name: "bo", shares: 1)],
) == ["ann 4.50", "bo 4.50"]
test shares(
  cents: 4000,
  payers: [
    Payer(name: "ann", shares: 2),
    Payer(name: "bo", shares: 1),
    Payer(name: "cy", shares: 1),
  ],
) == ["ann 20.00", "bo 10.00", "cy 10.00"]

fn payer_of(word: Text) -> Payer fails Usage {
  match word.split(":") {
    [name] => Payer(name, shares: 1)
    [name, number] => match Int(number) {
      count => {
        if count < 1 { fail Usage }
        Payer(name, shares: count)
      }
      NotANumber => fail Usage
    }
    _ => fail Usage
  }
}
test payer_of("bo") == Payer(name: "bo", shares: 1)
test payer_of("ann:2") == Payer(name: "ann", shares: 2)
test payer_of("ann:0") fails Usage
test payer_of("ann:-1") fails Usage
test payer_of("ann:1.5") fails Usage
test payer_of("ann:two") fails Usage
test payer_of("ann:") fails Usage
test payer_of("ann:2:3") fails Usage

fn cents_of(text: Text) -> Int fails Usage {
  match Decimal(text) {
    amount => match (amount * 100).whole() {
      cents => cents
      TooBig => fail Usage
    }
    NotANumber => fail Usage
  }
}

fn run(terminal: system.Terminal, settings: system.Settings) fails Usage {
  match settings.words {
    [bill, one, ..others] => {
      const cents = try cents_of(bill)
      const payers = try [one].joined(others).map(payer_of)
      for line in shares(cents, payers) { terminal.print(line) }
    }
    _ => fail Usage
  }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    Usage as problem => system.exit(1, saying: problem.message)
  }
}
