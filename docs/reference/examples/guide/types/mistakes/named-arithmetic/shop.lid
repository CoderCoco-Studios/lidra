goal Shop "Take orders for tea."

module Shop for Shop

type Cents: Int "Money, in whole cents."

fn main(terminal: Terminal) {
  const sum = Cents(250) + Cents(100)
  terminal.print("{sum.value}")
}
