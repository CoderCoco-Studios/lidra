goal X "Try things."

module X for X

error Declined "The bank said no."

fn charge(amount: Int) -> Int fails Declined {
  if amount > 100 { fail Declined } else { amount }
}

fn outcome(amount: Int) -> Int {
  match charge(amount) {
    paid => paid
  }
}
