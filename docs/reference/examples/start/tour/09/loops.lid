goal Loops "Show the two loops."

module Loops for Loops

fn main(terminal: Terminal) {
  var sum = 0
  for number in 1 to 5 { sum += number }
  terminal.print("1 to 5 adds up to {sum}")

  for place, name in ["Ann", "Bo"] { terminal.print("{place + 1}. {name}") }

  var left = 100
  var days = 0
  while left > 10 {
    left = left.quotient(2)
    days += 1
  }
  terminal.print("{left} left after {days} days")
}
