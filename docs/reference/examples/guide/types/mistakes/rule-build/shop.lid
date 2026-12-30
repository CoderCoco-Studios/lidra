goal Shop "Take orders for tea."

module Shop for Shop

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

fn main(terminal: Terminal) {
  const share = Percent(150)
  terminal.print("{share.value}")
}
