goal Split "Split a bill between friends."
  rule adds_up "The shares add up to the bill to the cent. Whoever collects the money pays any difference, and there were quarrels about it."
  rule by_parts "A name pays for the number of shares after its colon, and for one share without a colon."
  choice spare_cents "Cents left after rounding down go one each to the first names. Giving them to whoever pays the most shares lost: an even split stays as it was."

module Split for Split

type Payer {
  name: Text
  parts: Int
}

error Usage "Give the bill and the names of who shares it."

fn payer(word: Text) -> Payer fails Usage
  keeps by_parts
{
  match word.split(":") {
    [name] => Payer(name, parts: 1)
    [name, number] => match Int(number) {
      parts => {
        if name.is_empty() or parts < 1 { fail Usage }
        Payer(name, parts)
      }
      NotANumber => fail Usage
    }
    _ => fail Usage
  }
}
test by_parts: payer("ann:2") == Payer(name: "ann", parts: 2)
test by_parts: payer("bo") == Payer(name: "bo", parts: 1)
test payer("ann:0") fails Usage
test payer("ann:-1") fails Usage
test payer("ann:1.5") fails Usage
test payer("ann:two") fails Usage
test payer("ann:") fails Usage
test payer("ann:2:3") fails Usage
test payer(":2") fails Usage

fn shares(cents: Int, payers: List<Payer>) -> List<Text>
  keeps adds_up, by_parts, spare_cents
{
  var total = 0
  for one in payers { total += one.parts }
  if total == 0 { return [] }
  var left = cents
  for one in payers { left -= (cents * one.parts).div(total) }
  var lines: List<Text> = []
  for at, one in payers {
    const whole = (cents * one.parts).div(total)
    const share = if at < left { whole + 1 } else { whole }
    lines = lines.add("{one.name} {(share / 100).to_text(places: 2)}")
  }
  lines
}
test adds_up: shares(
  cents: 900,
  payers: [Payer(name: "ann", parts: 1), Payer(name: "bo", parts: 1)],
) == ["ann 4.50", "bo 4.50"]
test by_parts: shares(
  cents: 4000,
  payers: [
    Payer(name: "ann", parts: 2),
    Payer(name: "bo", parts: 1),
    Payer(name: "cy", parts: 1),
  ],
) == ["ann 20.00", "bo 10.00", "cy 10.00"]
test adds_up: shares(
  cents: 1000,
  payers: [
    Payer(name: "ann", parts: 1),
    Payer(name: "bo", parts: 1),
    Payer(name: "cy", parts: 1),
  ],
) == ["ann 3.34", "bo 3.33", "cy 3.33"]
test spare_cents: shares(
  cents: 1000,
  payers: [Payer(name: "ann", parts: 1), Payer(name: "bo", parts: 2)],
) == ["ann 3.34", "bo 6.66"]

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
      const payers = try [one].joined(others).map(payer)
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
