goal Account "Keep the balance of one bank account."
  rule never_overdrawn "The balance never goes below zero."

app Account for Account
  state owner: Text = "Ann"
  state balance: Decimal = 0

error NotEnough(balance: Decimal) "Only {balance} is there."

action deposit(amount: Decimal) { balance += amount }

action withdraw(amount: Decimal) fails NotEnough
  keeps never_overdrawn
{
  if amount > balance { fail NotEnough(balance) }
  balance -= amount
}

fn summary(account: Account) -> Text {
  "{account.owner}: {account.balance.to_text(places: 2)}"
}

test after [deposit(10), withdraw(4)] balance == 6
test never_overdrawn: typing ["9"] shows ["Only 5.5 is there."]

fn read(line: Text) -> Action fails NotANumber { withdraw(try Decimal(line)) }

fn main(terminal: Terminal) {
  terminal.run(read, show: summary, start: Account(balance: 5.50))
}
