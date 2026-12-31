goal Typed "Read numbers that someone typed."

module Typed for Typed

fn total(typed: List<Text>) -> Decimal fails NotANumber {
  var sum = 0.0
  for text in typed { sum += try Decimal(text) }
  sum
}
test total(["1.50", " 2 ", "-0.5"]) == 3
test total(["1.50", "two"]) fails NotANumber("two")

fn main(terminal: Terminal) {
  for typed in [["1.50", " 2 ", "-0.5"], ["1.50", "two"]] {
    const line = match total(typed) {
      sum => "The total is {sum.to_text(places: 2)}."
      NotANumber as problem => problem.message
    }
    terminal.print(line)
  }
}
