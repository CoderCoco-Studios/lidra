goal Books "Keep the books of a small club."
  rule clean_start "A new year begins with an empty history and a balance of 0."
  choice old_lines_dropped "A new year drops the old history. Keeping it lost: the treasurer wants clean books."

app Books for Books
  state balance: Decimal = 0
  state history: List<Text> = []

error NotUnderstood "Type: in <amount> <what> or out <amount> <what>."

action receive(amount: Decimal, what: Text) {
  balance += amount
  history = history.add("in {amount} {what}")
}

action pay(amount: Decimal, what: Text) {
  balance -= amount
  history = history.add("out {amount} {what}")
}

action new_year()
  keeps clean_start, old_lines_dropped
{
  balance = 0
  history = []
}
test clean_start: after [
  receive(amount: 10, what: "fee"),
  new_year(),
] balance == 0 and history == []
test clean_start: after [
  pay(amount: 4, what: "tea"),
  new_year(),
] balance == 0 and history == []
test old_lines_dropped: after [
  receive(amount: 10, what: "fee"),
  new_year(),
] history == []
test clean_start: typing ["in 10 fee", "new year", "in 5 fee"] shows [
  "in 10 fee = 10",
  " = 0",
  "in 5 fee = 5",
]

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
    "new year" => new_year()
    _ => fail NotUnderstood
  }
}

fn show(books: Books) -> Text {
  const lines = books.history.join("; ")
  "{lines} = {books.balance}"
}

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test after [
  receive(amount: 10, what: "fee"),
  pay(amount: 4, what: "tea"),
] history == ["in 10 fee", "out 4 tea"]
test typing ["in 5 fee"] shows ["in 5 fee = 5"]
