goal Piggy "Keep count of pocket money."
  rule no_debt "Taking out more than there is changes nothing."

app Piggy for Piggy
  state saved: Decimal = 0

error NotEnough(saved: Decimal) "There is only {saved}."

action put(amount: Decimal) { saved += amount }

action take(amount: Decimal) fails NotEnough
  keeps no_debt
{
  if amount > saved { fail NotEnough(saved) }
  saved -= amount
}

test after [put(5), take(2)] saved == 3

fn spend(piggy: Piggy, amount: Decimal) -> Text {
  match piggy.after(take(amount)) {
    left => "Saved: {left.saved}"
    NotEnough as problem => problem.message
  }
}
test no_debt: spend(piggy: Piggy(saved: 5), amount: 9) == "There is only 5."

fn main(terminal: Terminal) {
  const piggy = Piggy(saved: 5)
  terminal.print(spend(piggy, amount: 2))
  terminal.print(spend(piggy, amount: 9))
  terminal.print("Saved: {piggy.saved}")
}
