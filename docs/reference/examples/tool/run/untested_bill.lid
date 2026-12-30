goal UntestedBill "Split a restaurant bill fairly."
  rule adds_up "The shares always add up to the whole bill."
  rule no_one_free "Nobody pays nothing while another pays more than a cent."

module UntestedBill for UntestedBill

error NoPeople "A bill is split between one person or more."

fn split(cents: Int, people: Int) -> List<Int> fails NoPeople
  keeps adds_up
{
  if people < 1 { fail NoPeople }
  const share = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 0 until people {
    shares = shares.add(if person < extra { share + 1 } else { share })
  }
  shares
}
test adds_up: (try split(cents: 1000, people: 3)).sum() == 1000
test split(cents: 10, people: 0) fails NoPeople

fn main(terminal: Terminal) fails NoPeople {
  const shares = try split(cents: 1000, people: 3)
  terminal.print(shares.map(fn(share) { "{share}" }).join(", "))
}
