module Bill "Split a dinner bill so that nobody argues."
  rule adds_up "The shares add up to the bill, to the cent."
  rule fair "No two people pay more than one cent apart."

error NobodyPays "A bill needs at least one person."

fn split(cents: Int, people: Int) -> List<Int> fails NobodyPays
  keeps adds_up, fair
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
test adds_up: split(cents: 1000, people: 3).sum() == 1000
test fair: split(cents: 1000, people: 3) == [334, 333, 333]
test split(cents: 1000, people: 0) fails NobodyPays
test adds_up: for any cents in 0 to 100000, people in 1 to 40 {
  split(cents, people).sum() == cents
}

fn shown(cents: Int) -> Text {
  const whole = cents.quotient(100)
  const part = cents.remainder(100)
  if part < 10 { "{whole}.0{part}" } else { "{whole}.{part}" }
}
test shown(334) == "3.34"
test shown(1005) == "10.05"

fn run(terminal: system.Terminal) fails NobodyPays {
  for share in try split(cents: 1000, people: 3) {
    terminal.print(shown(share))
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NobodyPays as problem => system.exit(1, saying: problem.message)
  }
}
