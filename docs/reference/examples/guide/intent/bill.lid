module Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

fn shares(cents: Int, people: Int) -> List<Int> fails DivideByZero
  keeps adds_up, first_pay_more
{
  const each = try cents.quotient(people)
  const left = try cents.remainder(people)
  var out: List<Int> = []
  for at in 0 until people {
    out = out.add(if at < left { each + 1 } else { each })
  }
  out
}
test adds_up: shares(cents: 1000, people: 3).sum() == 1000
test first_pay_more: shares(cents: 1000, people: 3) == [334, 333, 333]
test for any cents in 0 to 100000, people in 1 to 50 {
  shares(cents, people).sum() == cents
}

fn run(terminal: system.Terminal) fails DivideByZero {
  for share in try shares(cents: 1000, people: 3) { terminal.print("{share}") }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    DivideByZero as problem => system.exit(1, saying: problem.message)
  }
}
