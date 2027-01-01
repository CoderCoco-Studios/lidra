module Split "Split a bill between friends."
  rule adds_up "The shares add up to the bill to the cent. Whoever collects the money pays any difference, and there were quarrels about it."

error Usage "Give the bill and the names of who shares it."

fn shares(cents: Int, names: List<Text>) -> List<Text>
  keeps adds_up
{
  const people = names.count
  if people == 0 { return [] }
  const each = cents.div(people)
  const left = cents - each * people
  var lines: List<Text> = []
  for at, name in names {
    const share = if at < left { each + 1 } else { each }
    lines = lines.add("{name} {(share / 100).to_text(places: 2)}")
  }
  lines
}
test adds_up: shares(cents: 900, names: ["ann", "bo"]) == [
  "ann 4.50",
  "bo 4.50",
]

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
      for line in shares(cents, names: [one].joined(others)) {
        terminal.print(line)
      }
    }
    _ => fail Usage
  }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    Usage as problem => system.exit(1, saying: problem.message)
  }
}
