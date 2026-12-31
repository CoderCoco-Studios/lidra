goal Sums "Add numbers."

module Sums for Sums

const most = 10

fn sum_to(n: Int) -> Int {
  var all = 0
  for i in 1 to n { all += i }
  all
}

speed "dividing by nothing" { sum_to(most).quotient(sum_to(0)) }

fn main(terminal: Terminal) { terminal.print("{sum_to(most)}") }
