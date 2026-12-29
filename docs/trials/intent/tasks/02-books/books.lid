goal Books "Keep the books of a small club."
  rule all_kept "Nothing is ever taken out of the history. The tax office can ask for any line of the last ten years."

app Books for Books
  state balance: Decimal = 0
  state history: List<Text> = []

error NotUnderstood "Type: in <amount> <what> or out <amount> <what>."

action receive(amount: Decimal, what: Text)
  keeps all_kept
{
  balance += amount
  history = history.add("in {amount} {what}")
}

action pay(amount: Decimal, what: Text)
  keeps all_kept
{
  balance -= amount
  history = history.add("out {amount} {what}")
}

fn amount_of(text: Text) -> Decimal fails NotUnderstood {
  match Decimal(text) {
    amount => amount
    NotANumber => fail NotUnderstood
  }
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "in {amount} {what}" => receive(amount: try amount_of(amount), what)
    "out {amount} {what}" => pay(amount: try amount_of(amount), what)
    _ => fail NotUnderstood
  }
}

fn show(books: Books) -> Text {
  const lines = books.history.join("; ")
  "{lines} = {books.balance}"
}

fn main(terminal: Terminal) { terminal.run(read, show) }

test all_kept: after [
  receive(amount: 10, what: "fee"),
  pay(amount: 4, what: "tea"),
] history == ["in 10 fee", "out 4 tea"]
test typing ["in 5 fee"] shows ["in 5 fee = 5"]
