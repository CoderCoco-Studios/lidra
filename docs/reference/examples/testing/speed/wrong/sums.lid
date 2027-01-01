module Sums "Add numbers."

const most = 10

fn sum_to(n: Int) -> Int {
  var all = 0
  for i in 1 to n { all += i }
  all
}

speed "dividing by nothing" { sum_to(most).quotient(sum_to(0)) }

fn main(terminal: system.Terminal) { terminal.print("{sum_to(most)}") }
