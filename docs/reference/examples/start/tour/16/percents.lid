goal Percents "Keep a share between nothing and all."

module Percents for Percents

type Percent: Int "A share of a whole."
  rule in_range "A percent is from 0 to 100." { value >= 0 and value <= 100 }

fn of_ten(points: Int) -> Percent fails Percent.in_range {
  try Percent(points * 10)
}

fn main(terminal: Terminal) fails Percent.in_range {
  const half = Percent(50)
  const most = try of_ten(8)
  terminal.print("{half.value} and {most.value}")
  const wrong = try of_ten(14)
  terminal.print("{wrong.value}")
}
