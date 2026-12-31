goal Choosing "Show if, match and is as expressions."

module Choosing for Choosing

type Payment = Cash | Card(last4: Text)

fn size(count: Int) -> Text { if count > 9 { "big" } else if count > 0 { "small" } else { "none" } }

fn said(payment: Payment) -> Text {
  match payment {
    Cash => "Paid in cash"
    Card(last4) if last4 == "0000" => "A test card"
    Card(last4) => "Card ending in {last4}"
  }
}

fn second(names: List<Text>) -> Text {
  if names[1] is Some(name) and name != "" { name } else { "nobody" }
}

fn total(prices: List<Int>) -> Int {
  var rest = prices
  var sum = 0
  while rest is [next, ..others] {
    sum += next
    rest = others
  }
  sum
}

test size(12) == "big"
test said(Card("0000")) == "A test card"
test second(["Ann", "Bo"]) == "Bo"
test total([1, 2, 3]) == 6
test Card("1234") is Card(_)
test 7 is 1 to 9
