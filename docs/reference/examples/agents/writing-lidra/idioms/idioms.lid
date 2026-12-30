goal Idioms "Show the forms that a newcomer gets wrong first."

module Idioms for Idioms

type Size = Small | Large(extra: Int)

error Sold "That seat is sold."
error Closed(day: Text) "The shop is closed on {day}."

fn price(cost: Decimal, count: Int) -> Decimal { cost * count }
test price(cost: 2.50, count: 2) == 5

fn doubled(count: Int) -> Int { count * 2 }
test doubled(4) == 8

fn first_or(names: List<Text>, other: Text) -> Text { names[0] else other }
test first_or(names: [], other: "nobody") == "nobody"

fn longest(names: List<Text>) -> Int {
  if names[0] is Some(first) and first.characters.count > 3 {
    return first.characters.count
  }
  0
}
test longest(["Anna"]) == 4

fn with_ann(names: List<Text>) -> List<Text> { names.add("Ann") }
test with_ann(["Bo"]) == ["Bo", "Ann"]

fn total(all: List<Int>) -> Int {
  var sum = 0
  for n in all { sum += n }
  sum
}
test total([1, 2, 3]) == 6

fn halves(count: Int) -> Int { count.quotient(2) }
test halves(7) == 3

fn share(count: Int) -> Decimal { count / 2 }
test share(7) == 3.5

fn up_to(last: Int) -> Int {
  var sum = 0
  for n in 1 to last { sum += n }
  sum
}
test up_to(4) == 10

fn tally(words: List<Text>) -> Map<Text, Int> {
  var seen: Map<Text, Int> = [:]
  for word in words { seen[word] = (seen[word] else 0) + 1 }
  seen
}
test tally(["a", "b", "a"]) == ["a": 2, "b": 1]

fn sell(seat: Int, day: Text) -> Int fails Sold, Closed {
  if day == "Sunday" { fail Closed(day) }
  if seat == 1 { fail Sold }
  seat * 10
}
test sell(seat: 2, day: "Monday") == 20
test sell(seat: 1, day: "Monday") fails Sold
test sell(seat: 2, day: "Sunday") fails Closed("Sunday")

fn sell_two(day: Text) -> Int fails Sold, Closed {
  try sell(seat: 2, day) + sell(seat: 3, day)
}
test sell_two("Monday") == 50

fn cost_or_zero(seat: Int, day: Text) -> Int {
  match sell(seat, day) {
    cost => cost
    Sold => 0
    Closed(_) => 0
  }
}
test cost_or_zero(seat: 1, day: "Monday") == 0

fn told(seat: Int, day: Text) -> Text {
  match sell(seat, day) {
    cost => "It costs {cost}."
    Sold as problem => problem.message
    Closed as problem => problem.message
  }
}
test told(seat: 2, day: "Sunday") == "The shop is closed on Sunday."

fn surcharge(size: Size) -> Int {
  match size {
    Small => 0
    Large(extra) => extra
  }
}
test surcharge(Large(3)) == 3

fn command(line: Text) -> Text {
  match line {
    "add {title}" => "adding {title}"
    "move {from} to {place}" => "{from} goes to {place}"
    _ => "unknown"
  }
}
test command("move tea to shelf") == "tea goes to shelf"

fn fits(a: Bool, b: Bool, c: Bool) -> Bool { (a and b) or c }
test fits(a: true, b: false, c: true)

fn bigger(a: Int, b: Int) -> Int {
  if a > b { a } else { b }
}
test bigger(a: 2, b: 5) == 5

fn body(count: Int) -> Text { "\{\"tea\": {count}\}" }
test body(1) == "\{\"tea\": 1\}"

fn add_line(shared basket: List<Text>, line: Text) { basket = basket.add(line) }
test {
  var basket = ["tea"]
  add_line(shared basket, line: "milk")
  basket == ["tea", "milk"]
}

recursive fn depth(size: Size) -> Int
  ends "Each call is given a smaller extra."
{
  match size {
    Small => 0
    Large(extra) => if extra <= 0 { 0 } else { 1 + depth(Large(extra - 1)) }
  }
}
test depth(Large(2)) == 2

fn stamp(clock: Clock) -> Date { clock.today() }
test stamp(Clock.mock()) == Date(year: 2000, month: 1, day: 1)

test for any n: Int { bigger(a: n, b: n) == n }
