goal Shapes "Show every kind of pattern."

module Shapes for Shapes

type Payment = Cash | Card(last4: Text) | Gift(code: Text, left: Decimal)

error Declined(code: Int) "The bank said no: {code}."
error Offline "The bank cannot be reached."

fn size(count: Int) -> Text {
  match count {
    0 => "none"
    1 to 9 => "few"
    -5 until 0 => "owed"
    10 | 11 => "about ten"
    other if other > 1000 => "too many"
    _ => "many"
  }
}

fn command(line: Text) -> Text {
  match line {
    "quit" | "exit" => "bye"
    "add {title}" => "adding {title}"
    "move {item} to {place}" => "{item} goes to {place}"
    "{key}={_}" => "setting {key}"
    _ => "unknown"
  }
}

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Card(last4: "0000") => "a test card"
    Card(last4) => "card {last4}"
    Gift(left: 0) => "an empty gift card"
    Gift(code, left: 0 to 5 as little) => "gift card {code} with only {little}"
    Gift(code: _) as gift => describe(gift)
  }
}

fn describe(payment: Payment) -> Text { if payment is Gift(left) { "a gift card with {left}" } else { "not a gift" } }

fn shape(numbers: List<Int>) -> Text {
  match numbers {
    [] => "empty"
    [only] => "just {only}"
    [first, second] => "{first} and {second}"
    [first, ..rest] => "{first} and {rest.count} more"
  }
}

fn switch(on: Bool, level: Option<Int>) -> Text {
  match level {
    None => "unset"
    Some(0) => "off"
    Some(n) if on => "on at {n}"
    Some(_) => "waiting"
  }
}

fn charge(amount: Int) -> Int fails Declined, Offline {
  if amount > 100 { fail Declined(51) }
  if amount < 0 { fail Offline }
  amount
}

fn outcome(amount: Int) -> Text {
  match charge(amount) {
    paid => "paid {paid}"
    Declined(code: 51) => "not enough money"
    Declined(code) => "declined with {code}"
    Offline as problem => problem.message
  }
}

fn retry(amount: Int) -> Int fails Declined, Offline {
  match charge(amount) {
    paid => paid
    Declined | Offline as problem => fail problem
  }
}

test size(-3) == "owed"
test size(9) == "few"
test size(11) == "about ten"
test command("add milk") == "adding milk"
test command("move tea to top shelf") == "tea goes to top shelf"
test command("color=red=blue") == "setting color"
test said(Card("0000")) == "a test card"
test said(Gift(code: "X1", left: 2.5)) == "gift card X1 with only 2.5"
test said(Gift(code: "X1", left: 20)) == "a gift card with 20"
test shape([4, 5, 6]) == "4 and 2 more"
test switch(on: true, level: Some(3)) == "on at 3"
test outcome(500) == "not enough money"
test outcome(-1) == "The bank cannot be reached."
test retry(-1) fails Offline
