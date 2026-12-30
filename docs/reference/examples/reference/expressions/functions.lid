goal Functions "Show functions as values."

module Functions for Functions

fn twice(work: fn(Int) -> Int, start: Int) -> Int { work(work(start)) }

fn join(pick: fn(left: Text, right: Text) -> Text) -> Text { pick(left: "a", right: "b") }

fn adder(by: Int) -> fn(Int) -> Int { fn(n: Int) { n + by } }

fn first_big(numbers: List<Int>) -> Int {
  const pick = fn(n: Int) {
    if n > 100 { return n }
    0
  }
  numbers.map(pick).sum()
}

fn share(people: Int) -> Int fails DivideByZero { try 12.quotient(people) }

fn shares(groups: List<Int>) -> List<Int> fails DivideByZero { try groups.map(share) }

test twice(work: fn(n) { n * 3 }, start: 2) == 18
test join(fn(left, right) { "{right}{left}" }) == "ba"
test adder(2)(3) == 5
test first_big([5, 500]) == 500
test shares([4, 6]) == [3, 2]
test shares([4, 0]) fails DivideByZero
