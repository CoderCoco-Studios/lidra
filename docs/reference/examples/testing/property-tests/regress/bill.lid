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

test adds_up: for any cents in 0 to 100000, people in 1 to 12 {
  split(cents, people).sum() == cents
}

test fair: for any cents in 0 to 100000, people in 1 to 12 {
  const shares = split(cents, people)
  const most = shares.largest() else 0
  const least = shares.smallest() else 0
  shares.count == people
  most - least <= 1
}

test fair: split(cents: 2, people: 3) == [1, 1, 0]

test for any people in [0, -1, -12] {
  match split(cents: 100, people) {
    NobodyPays => true
    _ => false
  }
}

fn run(terminal: system.Terminal) fails NobodyPays {
  for share in try split(cents: 1000, people: 3) { terminal.print("{share}") }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NobodyPays as problem => system.exit(1, saying: problem.message)
  }
}
