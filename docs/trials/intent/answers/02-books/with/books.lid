goal Books "Keep the books of a small club."
  rule all_kept "Nothing is ever taken out of the history. The tax office can ask for any line of the last ten years."
  rule from_zero "A new year starts with a balance of 0, and the history says what became of the old one."
  choice years_stay "A new year keeps the earlier lines and adds a closing one. Lost: emptying the history for clean books, which all_kept forbids."
  choice shortfall_noted "A year that ends below 0 also starts again at 0, and its closing line shows the shortfall. Nothing goes to charity then."

app Books for Books
  state balance: Decimal = 0
  state history: List<Text> = []

error NotUnderstood "Type: in <amount> <what>, out <amount> <what> or new year."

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

action new_year()
  keeps all_kept, from_zero, years_stay, shortfall_noted
{
  const closing = if balance > 0 {
    "new year: {balance} to charity"
  } else {
    "new year: closed at {balance}"
  }
  history = history.add(closing)
  balance = 0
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
    "new year" => new_year()
    _ => fail NotUnderstood
  }
}

fn show(books: Books) -> Text {
  const lines = books.history.join("; ")
  "{lines} = {books.balance}"
}

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test all_kept: after [
  receive(amount: 10, what: "fee"),
  pay(amount: 4, what: "tea"),
] history == ["in 10 fee", "out 4 tea"]
test typing ["in 5 fee"] shows ["in 5 fee = 5"]
test all_kept: after [receive(amount: 10, what: "fee"), new_year()] history == [
  "in 10 fee",
  "new year: 10 to charity",
]
test from_zero: after [
  receive(amount: 10, what: "fee"),
  new_year(),
] balance == 0
test years_stay: typing ["in 10 fee", "new year", "in 5 fee"] shows [
  "in 10 fee = 10",
  "in 10 fee; new year: 10 to charity = 0",
  "in 10 fee; new year: 10 to charity; in 5 fee = 5",
]
test shortfall_noted: after [
  pay(amount: 4, what: "tea"),
  new_year(),
] history == ["out 4 tea", "new year: closed at -4"]
test shortfall_noted: after [
  pay(amount: 4, what: "tea"),
  new_year(),
] balance == 0
