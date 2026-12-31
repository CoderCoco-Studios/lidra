goal Piggy "Keep count of pocket money."
  rule no_debt "Taking out more than there is changes nothing."

app Piggy for Piggy
  state saved: Decimal = 0
  state moves: Int = 0

error NotEnough(saved: Decimal) "There is only {saved}."
error NotUnderstood "Type: put <amount>, take <amount> or break."

action put(amount: Decimal) {
  saved += amount
  moves += 1
}

action take(amount: Decimal) fails NotEnough
  keeps no_debt
{
  moves += 1
  if amount > saved { fail NotEnough(saved) }
  saved -= amount
}

action smash() {
  saved = 0
  moves += 1
  if moves > 0 { bug "A piggy bank is never smashed." }
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "put {amount}" => put(try number(amount))
    "take {amount}" => take(try number(amount))
    "break" => smash()
    _ => fail NotUnderstood
  }
}

fn number(text: Text) -> Decimal fails NotUnderstood {
  match Decimal(text) {
    amount => amount
    NotANumber => fail NotUnderstood
  }
}

fn show(piggy: Piggy) -> Text { "Saved: {piggy.saved} in {piggy.moves} moves" }

fn main(terminal: Terminal) { terminal.run(read, show) }

test after [put(5), take(2)] saved == 3
test no_debt: typing ["put 5", "take 9"] shows [
  "Saved: 5 in 1 moves",
  "There is only 5.",
]
