goal Till "Take payment for tea."

module Till for Till

type Payment = Cash | Card(last4: Text)

type Sale = Paid(how: Payment, cents: Int) | Refund(cents: Int)

fn describe(sale: Sale) -> Text {
  match sale {
    Paid(how: Card(last4), cents) => "{cents} by card {last4}"
    Paid(how: Cash, cents: 0 to 99 as small) => "{small} in coins"
    Paid(cents, how: _) => "{cents} in cash"
    Refund(cents) as whole => {
      const back = -cents
      if whole == Refund(0) { "nothing back" } else { "{back}" }
    }
  }
}

fn main(terminal: Terminal) {
  var cash = 0
  var cards = 0
  const sales = [
    Paid(how: Card("4242"), cents: 250),
    Paid(how: Cash, cents: 80),
    Paid(how: Cash, cents: 500),
    Refund(120),
  ]
  for sale in sales {
    terminal.print(describe(sale))
    match sale {
      Paid(how: Cash, cents) => cash += cents
      Paid(how: Card(_), cents) => cards += cents
      Refund(_) => {}
    }
  }
  terminal.print("{cash} {cards}")
  const note: Option<Text> = Some("no sugar")
  match note {
    Some(text) => terminal.print(text)
    None => terminal.print("no note")
  }
  match cash > cards {
    true => terminal.print("mostly cash")
    false => terminal.print("mostly cards")
  }
}
