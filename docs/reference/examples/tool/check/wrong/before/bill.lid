module Bill "Split a restaurant bill fairly."
  rule adds_up "The shares always add up to the whole bill."
  rule no_one_free "Nobody pays nothing while another pays more than a cent."

error NoPeople "A bill is split between one person or more."

fn split(cents: Int, people: Int) -> List<Int> fails NoPeople
    keeps adds_up
{
  if people < 1 { fail NoPeople }
  const share = cents.quotient(people) else 0
  const extra = cents.remainder(people) else 0
  var shares: List<Int> = []
  for person in 0 until people {
        shares = shares.add(if person < extra { share + 1 } else { share })
  }
  shares
}
test adds_up: (try split(cents: 1000, people: 3)).sum() == 1000
test split(cents: 10, people: 0) fails NoPeople

fn run(terminal: system.Terminal) fails NoPeople {
  terminal.print("{try split(cents: 1000, people: 3)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NoPeople as problem => system.exit(1, saying: problem.message)
  }
}
